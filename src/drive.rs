use super::*;
use std::collections::HashMap;
const API: &str = "https://www.googleapis.com";
const META: &str =
    "id,name,parents,mimeType,trashed,webViewLink,createdTime,appProperties,size,sha256Checksum";
const FOLDER: &str = "application/vnd.google-apps.folder";
const CONFLICT: &str = "Drive item changed";
pub struct Drive<'a> {
    agent: ureq::Agent,
    token: &'a str,
    base: &'a str,
}
pub struct Reply {
    pub status: u16,
    pub data: V,
    location: String,
    range: String,
}
fn status_error(code: u16, info: &str, delay: i64) -> Fault {
    match code {
        401 => AUTH.into(),
        403 if info.contains("storageQuotaExceeded") => FULL.into(),
        403 if info.contains("rateLimitExceeded") || info.contains("userRateLimitExceeded") => {
            Fault(BUSY, delay)
        }
        404 | 410 => "Drive item unavailable".into(),
        409 => CONFLICT.into(),
        408 | 429 | 500..=599 => Fault(BUSY, delay),
        _ => "Drive request declined".into(),
    }
}
impl<'a> Drive<'a> {
    pub fn new(token: &'a str) -> R<Self> {
        if token.is_empty() {
            return Err(AUTH.into());
        }
        Ok(Self {
            token,
            base: API,
            agent: ureq::AgentBuilder::new()
                .redirects(0)
                .timeout(Duration::from_secs(55))
                .timeout_connect(Duration::from_secs(12))
                .build(),
        })
    }
    fn request(&self, method: &str, path: &str) -> ureq::Request {
        self.agent
            .request(method, &format!("{}{}", self.base, path))
            .set("Authorization", &format!("Bearer {}", self.token))
    }
    fn send(&self, r: ureq::Request, body: Option<&[u8]>) -> R<Reply> {
        let res = match if let Some(b) = body {
            r.send_bytes(b)
        } else {
            r.call()
        } {
            Ok(v) | Err(ureq::Error::Status(_, v)) => v,
            Err(_) => return Err(NETWORK.into()),
        };
        let status = res.status();
        let delay = res
            .header("Retry-After")
            .and_then(|s| {
                s.parse::<i64>().ok().or_else(|| {
                    chrono::DateTime::parse_from_rfc2822(s)
                        .ok()
                        .map(|d| d.timestamp() - now())
                })
            })
            .unwrap_or(0)
            .max(0);
        let location = res.header("Location").unwrap_or("").to_owned();
        let range = res.header("Range").unwrap_or("").to_owned();
        let mut raw = String::new();
        res.into_reader()
            .take(1024 * 1024)
            .read_to_string(&mut raw)
            .map_err(|_| NETWORK)?;
        if status != 308 && !(200..300).contains(&status) {
            return Err(status_error(status, &raw, delay));
        }
        let data = if raw.is_empty() {
            V::Null
        } else {
            serde_json::from_str(&raw).map_err(|_| NETWORK)?
        };
        Ok(Reply {
            status,
            data,
            location,
            range,
        })
    }
    fn get(&self, path: &str) -> R<V> {
        Ok(self.send(self.request("GET", path), None)?.data)
    }
    pub fn about(&self) -> R<V> {
        self.get("/drive/v3/about?fields=user(displayName,emailAddress,permissionId),storageQuota(limit,usage)")
    }
    pub fn verified(&self, db: &Db, id: &str) -> R<()> {
        let v = self.about()?;
        if s(&v["user"]["permissionId"]) != id {
            return Err(AUTH.into());
        }
        put(db, "profile", &v.to_string())?;
        put(db, "auth", "0")
    }
    fn generate(&self) -> R<String> {
        let v = self.get("/drive/v3/files/generateIds?count=1&space=drive")?;
        let id = s(&v["ids"][0]);
        if !valid(id) {
            return Err(NETWORK.into());
        }
        Ok(id.to_owned())
    }
    pub fn meta(&self, id: &str) -> R<Option<V>> {
        if !valid(id) {
            return Err(CONFLICT.into());
        }
        match self.get(&format!("/drive/v3/files/{id}?fields={META}")) {
            Ok(v) => Ok(Some(v)),
            Err(Fault("Drive item unavailable", _)) => Ok(None),
            Err(e) => Err(e),
        }
    }
    pub fn folder(&self, db: &Db, path: &str, parent: &str) -> R<String> {
        let name = path.rsplit('/').next().ok_or(CONFLICT)?;
        let tag = key(path);
        let cached: Option<(String, String)> = db
            .query_row("SELECT id,parent FROM folder WHERE path=?", [path], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        let mut found = None;
        if let Some((id, old)) = &cached {
            if old == parent && parent != "root" {
                if let Some(v) = self.meta(id)? {
                    if Self::matches(&v, name, parent, &tag) {
                        found = Some(v)
                    }
                }
            }
        }
        if found.is_none() {
            let q=format!("'{parent}' in parents and trashed=false and mimeType='{FOLDER}' and appProperties has {{ key='marzukiPath' and value='{tag}' }}");
            let list = self
                .send(
                    self.request("GET", "/drive/v3/files")
                        .query("q", &q)
                        .query("fields", &format!("files({META})")),
                    None,
                )?
                .data;
            found = list["files"]
                .as_array()
                .and_then(|a| a.iter().find(|v| Self::matches(v, name, parent, &tag)))
                .cloned();
        }
        let file = if let Some(v) = found {
            v
        } else {
            let pending = format!("pending/{path}/{parent}");
            let mut id = get(db, &pending)?;
            if id.is_empty() {
                id = self.generate()?;
                put(db, &pending, &id)?
            }
            let body = json!({"id":id,"name":name,"parents":[parent],"mimeType":FOLDER,"appProperties":{"marzukiPath":tag}});
            let r = self
                .request("POST", "/drive/v3/files")
                .query("fields", META)
                .set("Content-Type", "application/json");
            let v = match self.send(r, Some(body.to_string().as_bytes())) {
                Ok(reply) => reply.data,
                Err(Fault(CONFLICT, _)) => self.meta(&id)?.ok_or(NETWORK)?,
                Err(e) => return Err(e),
            };
            if !Self::matches(&v, name, parent, &tag) {
                put(db, &pending, "")?;
                return Err(CONFLICT.into());
            }
            v
        };
        let id = s(&file["id"]);
        if !valid(id) {
            return Err(NETWORK.into());
        }
        let link = link(&file, true)?;
        let tx = db.unchecked_transaction()?;
        tx.execute("INSERT INTO folder(path,id,parent,link,created) VALUES(?,?,?,?,?) ON CONFLICT(path) DO UPDATE SET id=excluded.id,parent=excluded.parent,link=excluded.link,created=excluded.created",params![path,id,parent,link,s(&file["createdTime"])])?;
        put(&tx, &format!("pending/{path}/{parent}"), "")?;
        tx.commit()?;
        Ok(id.into())
    }
    fn matches(v: &V, name: &str, parent: &str, tag: &str) -> bool {
        v["trashed"] == false
            && v["name"] == name
            && v["mimeType"] == FOLDER
            && v["appProperties"]["marzukiPath"] == tag
            && (parent == "root" || v["parents"][0] == parent)
    }
    pub fn day(&self, db: &Db, day: &str) -> R<HashMap<String, String>> {
        let mut parent = "root".to_string();
        let mut path = String::new();
        for part in day.split('/') {
            if !path.is_empty() {
                path.push('/')
            }
            path.push_str(part);
            parent = self.folder(db, &path, &parent)?;
        }
        let mut ids = HashMap::new();
        for cat in CATS {
            ids.insert(
                cat.into(),
                self.folder(db, &format!("{day}/{cat}"), &parent)?,
            );
        }
        Ok(ids)
    }
    pub fn reserve(&self, db: &Db, job: i64) -> R<String> {
        let id = self.generate()?;
        db.execute("UPDATE jobs SET remote=? WHERE id=?", params![id, job])?;
        Ok(id)
    }
    pub fn start(&self, body: V, size: i64) -> R<String> {
        let r = self
            .request("POST", "/upload/drive/v3/files")
            .query("uploadType", "resumable")
            .query("fields", META)
            .set("Content-Type", "application/json; charset=UTF-8")
            .set("X-Upload-Content-Length", &size.to_string())
            .set("X-Upload-Content-Type", s(&body["mimeType"]));
        let url = self.send(r, Some(body.to_string().as_bytes()))?.location;
        self.safe(&url)?;
        Ok(url)
    }
    fn safe(&self, url: &str) -> R<()> {
        if !url.starts_with(&format!("{}/upload/", self.base)) {
            return Err("Invalid Drive session".into());
        }
        Ok(())
    }
    pub fn chunk(&self, url: &str, pos: i64, size: i64, data: &[u8]) -> R<Option<i64>> {
        self.safe(url)?;
        let field = if data.is_empty() {
            format!("bytes */{size}")
        } else {
            format!("bytes {pos}-{}/{size}", pos + data.len() as i64 - 1)
        };
        let r = self
            .agent
            .put(url)
            .set("Authorization", &format!("Bearer {}", self.token))
            .set("Content-Type", "application/octet-stream")
            .set("Content-Range", &field);
        let res = self.send(r, Some(data))?;
        if res.status == 308 {
            let next = if res.range.is_empty() {
                0
            } else {
                res.range
                    .strip_prefix("bytes=0-")
                    .and_then(|s| s.parse::<i64>().ok())
                    .and_then(|x| x.checked_add(1))
                    .ok_or(NETWORK)?
            };
            if next < 0
                || next > size
                || (!data.is_empty() && (next <= pos || next > pos + data.len() as i64))
            {
                return Err(NETWORK.into());
            }
            Ok(Some(next))
        } else if matches!(res.status, 200 | 201) {
            Ok(None)
        } else {
            Err(NETWORK.into())
        }
    }
}
pub fn link(v: &V, folder: bool) -> R<String> {
    let id = s(&v["id"]);
    if !valid(id) {
        return Err(NETWORK.into());
    }
    let web = s(&v["webViewLink"]);
    if web.starts_with("https://drive.google.com/") || web.starts_with("https://docs.google.com/") {
        return Ok(web.to_owned());
    }
    Ok(if folder {
        format!("https://drive.google.com/drive/folders/{id}")
    } else {
        format!("https://drive.google.com/file/d/{id}/view")
    })
}
pub fn access(db: &Db, account: &str, token: &str, r: &V) -> R<V> {
    let d = Drive::new(token)?;
    d.verified(db, account)?;
    let id = s(&r["id"]);
    if !valid(id)||!db.query_row("SELECT EXISTS(SELECT id FROM folder WHERE id=?1 UNION ALL SELECT remote FROM jobs WHERE remote=?1 AND completed>0)",[id],|row|row.get::<_,bool>(0))?{return Err(CONFLICT.into())}
    let path = format!("/drive/v3/files/{id}/permissions");
    let list = || {
        d.get(&format!(
            "{path}?fields=nextPageToken,permissions(id,type,role,allowFileDiscovery)&pageSize=100"
        ))
    };
    let mut v = list()?;
    let public = |v: &V| {
        v["permissions"]
            .as_array()
            .and_then(|a| a.iter().find(|x| x["type"] == "anyone"))
            .cloned()
    };
    match s(&r["change"]) {
        "grant" if public(&v).is_none() => {
            let owner = d.get(&format!("/drive/v3/files/{id}?fields=ownedByMe,trashed"))?;
            if owner["ownedByMe"] != true || owner["trashed"] != false {
                return Err(CONFLICT.into());
            }
            d.send(
                d.request("POST", &path)
                    .set("Content-Type", "application/json"),
                Some(br#"{"type":"anyone","role":"reader","allowFileDiscovery":false}"#),
            )?;
            v = list()?;
        }
        "revoke" => {
            if let Some(x) = public(&v) {
                let pid = s(&x["id"]);
                if valid(pid) && x["role"] == "reader" {
                    d.send(d.request("DELETE", &format!("{path}/{pid}")), None)?;
                    v = list()?;
                }
            }
        }
        _ => (),
    }
    let level = if public(&v).is_some() {
        "Anyone with access via link"
    } else if v["permissions"]
        .as_array()
        .is_some_and(|a| a.len() == 1 && a[0]["role"] == "owner")
    {
        "Private"
    } else {
        "Restricted or shared with people"
    };
    Ok(
        json!({"level":level,"public":public(&v).is_some(),"reader":public(&v).is_some_and(|x|x["role"]=="reader")}),
    )
}
#[cfg(test)]
impl<'a> Drive<'a> {
    pub fn local(base: &'a str) -> Self {
        let mut d = Self::new("test").unwrap();
        d.base = base;
        d
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
    };
    pub(crate) fn server(
        count: usize,
        mut respond: impl FnMut(&str, &[u8], usize) -> (u16, String, String) + Send + 'static,
    ) -> (String, thread::JoinHandle<()>) {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", socket.local_addr().unwrap());
        let handle = thread::spawn(move || {
            for i in 0..count {
                let (mut stream, _) = socket.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut read = BufReader::new(&stream);
                let mut head = String::new();
                loop {
                    let mut line = String::new();
                    if read.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                    head.push_str(&line)
                }
                let len = head
                    .to_lowercase()
                    .lines()
                    .find_map(|x| {
                        x.strip_prefix("content-length: ")
                            .and_then(|s| s.parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                let mut payload = vec![0; len];
                read.read_exact(&mut payload).unwrap();
                let (code, headers, body) = respond(&head, &payload, i);
                write!(stream,"HTTP/1.1 {code} Test\r\nConnection: close\r\n{headers}Content-Length: {}\r\n\r\n{body}",body.len()).unwrap();
            }
        });
        (base, handle)
    }
    #[test]
    fn folder_tree() {
        let db = Db::open_in_memory().unwrap();
        db.execute_batch(include_str!("schema.sql")).unwrap();
        let (base, t) = server(30, |head, body, i| {
            assert!(head.contains("Bearer test"));
            let v = match i % 3 {
                0 => {
                    assert!(head.starts_with("GET /drive/v3/files?"));
                    json!({"files":[]})
                }
                1 => json!({"ids":[format!("id{}",i/3)]}),
                _ => {
                    let mut file: V = serde_json::from_slice(body).unwrap();
                    file["trashed"] = false.into();
                    file["createdTime"] = "2026-12-29T00:00:00Z".into();
                    file
                }
            };
            (200, String::new(), v.to_string())
        });
        let mut d = Drive::new("test").unwrap();
        d.base = &base;
        let tree = d
            .day(&db, "Marzuki Cloud/2026/December/29 December")
            .unwrap();
        assert_eq!(tree.len(), 6);
        for c in CATS {
            assert!(tree.contains_key(c))
        }
        assert_eq!(
            db.query_row("SELECT count(*) FROM folder WHERE parent='id3'", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap(),
            6
        );
        t.join().unwrap();
    }
    #[test]
    fn range_and_retry() {
        let (base, t) = server(5, |headers, bytes, i| match i {
            0 => {
                assert!(headers.contains("bytes */524288"));
                (308, "Range: bytes=0-262143\r\n".into(), String::new())
            }
            1 => {
                assert!(headers.contains("bytes 262144-524287/524288"));
                assert_eq!(bytes.len(), 262144);
                (200, String::new(), "{}".into())
            }
            2 => (429, "Retry-After: 90\r\n".into(), "{}".into()),
            3 => (404, String::new(), "{}".into()),
            _ => (503, String::new(), "{}".into()),
        });
        let mut d = Drive::new("test").unwrap();
        d.base = &base;
        let url = format!("{base}/upload/session");
        assert_eq!(d.chunk(&url, 0, 524288, &[]).unwrap(), Some(262144));
        assert_eq!(
            d.chunk(&url, 262144, 524288, &vec![7; 262144]).unwrap(),
            None
        );
        assert_eq!(d.chunk(&url, 0, 524288, &[]).unwrap_err().1, 90);
        assert_eq!(
            d.chunk(&url, 0, 524288, &[]).unwrap_err().0,
            "Drive item unavailable"
        );
        assert_eq!(d.chunk(&url, 0, 524288, &[]).unwrap_err().0, BUSY);
        t.join().unwrap();
    }
    #[test]
    fn account_guard() {
        let (base, t) = server(1, |_, _, _| {
            (
                200,
                String::new(),
                json!({"user":{"permissionId":"b"}}).to_string(),
            )
        });
        let db = Db::open_in_memory().unwrap();
        let mut d = Drive::new("test").unwrap();
        d.base = &base;
        assert_eq!(d.verified(&db, "a").unwrap_err().0, AUTH);
        t.join().unwrap();
    }
    #[test]
    fn privacy() {
        let d = Drive::new("test").unwrap();
        for url in [
            "https://www.googleapis.com.example.invalid/upload/session",
            "http://www.googleapis.com/upload/session",
            "https://example.invalid/",
        ] {
            assert!(d.safe(url).is_err())
        }
        assert_eq!(status_error(403, "storageQuotaExceeded", 0).0, FULL);
        assert_eq!(status_error(401, "", 0).0, AUTH);
        assert_eq!(status_error(403, "rateLimitExceeded", 10).1, 10);
        assert_eq!(
            link(
                &json!({"id":"a","webViewLink":"https://example.invalid/"}),
                true
            )
            .unwrap(),
            "https://drive.google.com/drive/folders/a"
        );
    }
}
