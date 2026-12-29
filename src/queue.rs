use super::*;
use drive::Drive;
use std::{
    fs::File,
    io::{Seek, SeekFrom},
    os::fd::FromRawFd,
    time::Instant,
};
const BLOCK: usize = 1024 * 1024;
const STOP: &str = "Paused";
const SKIP: &str = "Duplicate skipped";
const CHANGE: &str = "File changed • select again";
const READY:&str="completed=0 AND state NOT IN ('Paused','Source paused','Cancelled','Duplicate skipped','Failed','File permission required','File changed • select again','Google Drive storage is full','Drive request declined','Drive item changed','File exceeds limit')";
pub fn date(raw: &str) -> R<String> {
    let d = chrono::NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| "Date unavailable")?;
    Ok(d.format("Marzuki Cloud/%Y/%B/%d %B").to_string())
}
fn category(path: &str, name: &str, mime: &str, mapping: &str, fallback: &str) -> Option<String> {
    let path = path.to_lowercase();
    let name = name.to_lowercase();
    let ext = name.rsplit('.').next()?;
    if name.is_empty()
        || name.starts_with(['.', '~'])
        || name.ends_with('~')
        || matches!(
            ext,
            "tmp"
                | "part"
                | "crdownload"
                | "download"
                | "partial"
                | "pending"
                | "temp"
                | "frag"
                | "nomedia"
        )
        || path
            .split('/')
            .any(|p| p.starts_with('.') || matches!(p, "cache" | "thumbnails"))
    {
        return None;
    }
    let video = mime.starts_with("video/")
        || matches!(ext, "mp4" | "webm" | "mov" | "mkv" | "3gp" | "avi" | "m4v");
    let image = mime.starts_with("image/")
        || matches!(
            ext,
            "jpg" | "jpeg" | "webp" | "avif" | "heic" | "png" | "dng" | "gif" | "heif"
        );
    Some(
        if CATS.contains(&mapping) {
            mapping
        } else if path.contains("whatsapp") || name.starts_with("whatsapp ") {
            "WhatsApp"
        } else if !video && (path.contains("screenshot") || name.starts_with("screenshot")) {
            "Screenshots"
        } else if image
            && (path.contains("dcim") || path.contains("camera") || name.starts_with("img_"))
        {
            "Camera"
        } else if video {
            "Videos"
        } else if path.contains("download") {
            "Downloads"
        } else if mime.starts_with("text/")
            || matches!(
                ext,
                "pdf"
                    | "doc"
                    | "docx"
                    | "xls"
                    | "xlsx"
                    | "ppt"
                    | "pptx"
                    | "csv"
                    | "dwg"
                    | "dxf"
                    | "txt"
            )
        {
            "Documents"
        } else {
            fallback
        }
        .into(),
    )
}
pub fn pending(db: &Db) -> R<i64> {
    Ok(db.query_row(
        &format!("SELECT count(*) FROM jobs WHERE {READY}"),
        [],
        |r| r.get::<_, i64>(0),
    )?)
}
pub fn sources(db: &Db) -> R<V> {
    let mut q = db.prepare("SELECT uri,mode FROM sources WHERE enabled=1")?;
    let a = q
        .query_map([], |r| {
            Ok(json!({"uri":r.get::<_,String>(0)?,"mode":r.get::<_,String>(1)?}))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(
        json!({"sources":a,"auto":flag(db,"auto")?&&flag(db,"ready")?,"background":flag(db,"background")?,"paused":flag(db,"paused")?,"complete":flag(db,"complete")?,"failure":flag(db,"failure")?,"warning":flag(db,"warning")?,"reconnect":flag(db,"reconnect")?,"summary":flag(db,"summary")?,"pending":pending(db)?}),
    )
}
// Only ask providers for capture dates on new or modified media. Recheck this
// predicate in the discovery transaction so overlapping reconciliations are safe.
pub fn changes(db: &Db, v: &V) -> R<V> {
    let src = s(&v["source"]);
    let mode: String = db.query_row(
        "SELECT mode FROM sources WHERE uri=? AND enabled=1",
        [src],
        |r| r.get(0),
    )?;
    let mut query = db.prepare(
        "SELECT EXISTS(SELECT 1 FROM seen WHERE src=? AND uri=? AND size=? AND mtime=?)",
    )?;
    let mut fresh = Vec::new();
    if let Some(items) = v["items"].as_array() {
        for (i, it) in items.iter().enumerate() {
            if !query.query_row(
                params![src, s(&it["uri"]), n(&it["size"]), n(&it["mtime"])],
                |q| q.get::<_, bool>(0),
            )? {
                fresh.push(i)
            }
        }
    }
    Ok(json!({"indices":fresh,"capture":mode!="baseline"}))
}
pub fn discover(db: &Db, v: &V) -> R<V> {
    let src = s(&v["source"]);
    let manual = src == "manual";
    let preview = v["preview"] == true;
    let tx = db.unchecked_transaction()?;
    let (mode, map) = if manual || preview {
        (String::new(), String::new())
    } else {
        tx.query_row(
            "SELECT mode,mapping FROM sources WHERE uri=? AND enabled=1",
            [src],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .ok_or(STOP)?
    };
    let mut count = 0;
    let mut total = 0i64;
    let fallback = get(&tx, "fallback")?;
    if let Some(items) = v["items"].as_array() {
        for item in items {
            let uri = s(&item["uri"]);
            let name = s(&item["name"]);
            let size = n(&item["size"]);
            let mtime = n(&item["mtime"]);
            let mime = s(&item["mime"]);
            if size <= 0 || !uri.starts_with("content://") {
                continue;
            }
            let Some(cat) = category(s(&item["path"]), name, mime, &map, &fallback) else {
                continue;
            };
            if preview {
                count += 1;
                total = total.saturating_add(size);
                continue;
            }
            if !manual {
                let changed=tx.execute("INSERT INTO seen VALUES(?,?,?,?) ON CONFLICT(src,uri) DO UPDATE SET size=excluded.size,mtime=excluded.mtime WHERE size!=excluded.size OR mtime!=excluded.mtime",params![src,uri,size,mtime])?;
                if mode == "baseline" || changed == 0 {
                    continue;
                }
            }
            if !manual
                && (flag(&tx, &format!("off{cat}"))?
                    || ((mime.starts_with("video/") || cat == "Videos") && flag(&tx, "novideo")?))
            {
                continue;
            }
            let day = date(s(&item["date"]))?;
            if !manual&&tx.query_row("SELECT EXISTS(SELECT 1 FROM jobs WHERE uri=? AND size=? AND mtime=? AND state!='Cancelled')",params![uri,size,mtime],|r|r.get::<_,bool>(0))?{continue}
            tx.execute("INSERT INTO jobs(src,uri,name,mime,size,mtime,day,category,due) VALUES(?,?,?,?,?,?,?,?,?)",params![src,uri,name,mime,size,mtime,day,cat,now()+5])?;
            count += 1;
            total = total.saturating_add(size);
        }
    }
    if !preview && !manual && v["end"] == true {
        tx.execute("UPDATE sources SET mode='new',issue='' WHERE uri=?", [src])?;
    }
    tx.commit()?;
    Ok(json!({"count":count,"bytes":total}))
}
struct Job {
    id: i64,
    uri: String,
    size: i64,
    mtime: i64,
    name: String,
    mime: String,
    day: String,
    category: String,
    digest: String,
    remote: String,
    session: String,
    force: bool,
    src: String,
}
fn job(db: &Db, id: i64) -> R<Job> {
    Ok(db.query_row("SELECT id,uri,size,mtime,name,mime,day,category,digest,remote,session,force,src FROM jobs WHERE id=?",[id],|r|Ok(Job{id:r.get(0)?,uri:r.get(1)?,size:r.get(2)?,mtime:r.get(3)?,name:r.get(4)?,mime:r.get(5)?,day:r.get(6)?,category:r.get(7)?,digest:r.get(8)?,remote:r.get(9)?,session:r.get(10)?,force:r.get(11)?,src:r.get(12)?}))?)
}
fn state(db: &Db, id: i64, msg: &str) -> R<()> {
    if db.execute("UPDATE jobs SET state=? WHERE id=? AND completed=0 AND state NOT IN ('Paused','Cancelled')",params![msg,id])?==0{return Err(STOP.into())}
    Ok(())
}
fn check(db: &Db, p: &mut dyn Platform, j: &Job) -> R<()> {
    if flag(db, "paused")? {
        return Err("Queued".into());
    }
    if db.query_row(
        "SELECT state IN ('Paused','Cancelled') FROM jobs WHERE id=?",
        [j.id],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(STOP.into());
    }
    if j.src != "manual"
        && (!flag(db, "auto")?
            || !db.query_row(
                "SELECT EXISTS(SELECT uri FROM sources WHERE uri=? AND enabled=1)",
                [&j.src],
                |r| r.get::<_, bool>(0),
            )?
            || flag(db, &format!("off{}", j.category))?
            || (flag(db, "novideo")? && (j.mime.starts_with("video/") || j.category == "Videos")))
    {
        return Err("Source paused".into());
    }
    let c = p.call(json!({"op":"conditions"}))?;
    if c["running"] != true {
        return Err("Queued".into());
    }
    if c["online"] != true {
        return Err("Waiting for network".into());
    }
    if flag(db, "wifi")? && c["wifi"] != true {
        return Err("Waiting for Wi-Fi".into());
    }
    if flag(db, "charging")? && c["charging"] != true {
        return Err("Waiting for charging".into());
    }
    if (flag(db, "saver")? && c["saver"] == true)
        || n(&c["battery"]) < num(db, "battery")?
        || c["hot"] == true
    {
        return Err("Waiting for battery".into());
    }
    if flag(db, "quiet")? && !(7..22).contains(&n(&c["hour"])) {
        return Err("Quiet hours".into());
    }
    let max = num(db, "limit")?;
    if max > 0 && j.size > max * 1024 * 1024 {
        return Err("File exceeds limit".into());
    }
    Ok(())
}
fn hash(mut f: impl Read, mut tick: impl FnMut() -> R<()>) -> R<(i64, String)> {
    let mut buf = vec![0; BLOCK];
    let mut h = Sha256::new();
    let mut len = 0;
    let mut next = 0;
    loop {
        let read = f.read(&mut buf)?;
        if read == 0 {
            break;
        }
        h.update(&buf[..read]);
        len += read as i64;
        if len >= next {
            tick()?;
            next = len + 16 * BLOCK as i64
        }
    }
    Ok((len, format!("{:x}", h.finalize())))
}
fn verify(db: &Db, j: &Job, parent: &str, v: &V) -> R<()> {
    if v["id"] != j.remote
        || v["parents"][0] != parent
        || v["trashed"] != false
        || n(&v["size"]) != j.size
        || v["appProperties"]["marzukiHash"] != j.digest
        || s(&v["sha256Checksum"]).to_lowercase() != j.digest
    {
        return Err("Drive item changed".into());
    }
    db.execute("UPDATE jobs SET state='Completed',completed=?,sent=size,session='',link=?,parent=?,speed=0 WHERE id=?",params![now(),drive::link(v,false)?,parent,j.id])?;
    Ok(())
}
fn stat(p: &mut dyn Platform, j: &Job) -> R<()> {
    let meta = p.call(json!({"op":"stat","uri":j.uri}))?;
    if n(&meta["size"]) != j.size || n(&meta["mtime"]) != j.mtime {
        return Err(CHANGE.into());
    }
    Ok(())
}
fn transfer(
    db: &Db,
    d: &Drive,
    p: &mut dyn Platform,
    mut j: Job,
    days: &mut std::collections::HashMap<String, std::collections::HashMap<String, String>>,
) -> R<()> {
    check(db, p, &j)?;
    if !j.remote.is_empty() {
        if let Some(v) = d.meta(&j.remote)? {
            let parent: String =
                db.query_row("SELECT parent FROM jobs WHERE id=?", [j.id], |r| r.get(0))?;
            if !parent.is_empty() {
                return verify(db, &j, &parent, &v);
            }
        }
    }
    stat(p, &j)?;
    let fd = p
        .call(json!({"op":"open","uri":j.uri}))?
        .as_i64()
        .filter(|x| *x >= 0 && *x <= i32::MAX as i64)
        .ok_or(PERM)?;
    // SAF transfers exclusive descriptor ownership with detachFd(). File closes it on every exit.
    let mut file = unsafe { File::from_raw_fd(fd as i32) };
    state(db, j.id, "Hashing")?;
    let (size, digest) = hash(&mut file, || check(db, p, &j))?;
    stat(p, &j)?;
    if size != j.size || (!j.digest.is_empty() && digest != j.digest) {
        return Err(CHANGE.into());
    }
    db.execute("UPDATE jobs SET digest=? WHERE id=?", params![digest, j.id])?;
    j.digest = digest;
    if !j.force && j.remote.is_empty() && db.query_row("SELECT EXISTS(SELECT 1 FROM jobs WHERE digest=? AND remote!='' AND completed=0 AND id!=? AND state NOT IN ('Cancelled','Duplicate skipped'))",params![j.digest,j.id],|r|r.get::<_,bool>(0))? {
        return Err(Fault(NETWORK,60));
    }
    if !j.force
        && j.remote.is_empty()
        && db.query_row(
            "SELECT EXISTS(SELECT id FROM jobs WHERE digest=? AND completed>0)",
            [&j.digest],
            |r| r.get::<_, bool>(0),
        )?
    {
        state(db, j.id, SKIP)?;
        return Ok(());
    }
    state(db, j.id, "Preparing folders")?;
    if !days.contains_key(&j.day) {
        days.insert(j.day.clone(), d.day(db, &j.day)?);
    }
    let parent = days
        .get(&j.day)
        .and_then(|m| m.get(&j.category))
        .ok_or(NETWORK)?;
    if j.remote.is_empty() {
        j.remote = d.reserve(db, j.id)?
    }
    db.execute("UPDATE jobs SET parent=? WHERE id=?", params![parent, j.id])?;
    let mut url = String::new();
    let mut pos = 0;
    if !j.session.is_empty() {
        if let Ok(v) = p.call(json!({"op":"decrypt","value":j.session})) {
            url = s(&v).into()
        }
        if !url.is_empty() {
            match d.chunk(&url, 0, j.size, &[]) {
                Ok(Some(n)) => pos = n,
                Ok(None) => return verify(db, &j, parent, &d.meta(&j.remote)?.ok_or(NETWORK)?),
                Err(Fault("Drive item unavailable", _)) => url.clear(),
                Err(e) => return Err(e),
            }
        }
    }
    if url.is_empty() {
        check(db, p, &j)?;
        let mime = if j.mime.contains('/') && !j.mime.contains(['\r', '\n']) {
            &j.mime
        } else {
            "application/octet-stream"
        };
        let body = json!({"name":j.name,"id":j.remote,"parents":[parent],"mimeType":mime,"appProperties":{"marzukiHash":j.digest}});
        url = d.start(body, j.size)?;
        let encrypted = p.call(json!({"op":"encrypt","value":url}))?;
        db.execute(
            "UPDATE jobs SET session=? WHERE id=?",
            params![s(&encrypted), j.id],
        )?;
    }
    let mut buf = vec![0; BLOCK];
    let start = Instant::now();
    let offset = pos;
    while pos < j.size {
        check(db, p, &j)?;
        state(db, j.id, "Uploading")?;
        let len = buf.len().min((j.size - pos) as usize);
        file.seek(SeekFrom::Start(pos as u64))?;
        file.read_exact(&mut buf[..len])?;
        if pos + len as i64 == j.size {
            stat(p, &j)?
        }
        pos = match d.chunk(&url, pos, j.size, &buf[..len])? {
            Some(n) => n,
            None => j.size,
        };
        let speed = ((pos - offset) as f64 / start.elapsed().as_secs_f64().max(0.01)) as i64;
        db.execute(
            "UPDATE jobs SET sent=?,speed=?,attempts=0 WHERE id=?",
            params![pos, speed, j.id],
        )?;
    }
    state(db, j.id, "Verifying")?;
    verify(db, &j, parent, &d.meta(&j.remote)?.ok_or(NETWORK)?)
}
pub fn sync(db: &Db, id: &str, token: &str, p: &mut dyn Platform) -> R<V> {
    if flag(db, "paused")? {
        return Ok(json!({}));
    }
    let d = Drive::new(token)?;
    d.verified(db, id)?;
    let mut days = std::collections::HashMap::new();
    let mut count = 0;
    let mut fail = 0;
    let start = Instant::now();
    for _ in 0..64 {
        if start.elapsed().as_secs() > 360 {
            break;
        }
        let Some((jid, attempts)) = db
            .query_row(
                &format!(
                    "SELECT id,attempts FROM jobs WHERE {READY} AND due<=? ORDER BY id LIMIT 1"
                ),
                [now()],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
            )
            .optional()?
        else {
            break;
        };
        match transfer(db, &d, p, job(db, jid)?, &mut days) {
            Ok(()) => {
                if db.query_row("SELECT completed>0 FROM jobs WHERE id=?", [jid], |r| {
                    r.get::<_, bool>(0)
                })? {
                    count += 1
                }
            }
            Err(Fault(msg, delay)) => {
                let retry = matches!(msg, BUSY | NETWORK | "Drive item unavailable");
                let blocked = msg.starts_with("Waiting for ")
                    || matches!(
                        msg,
                        "Source paused" | "Quiet hours" | "Queued" | AUTH | STOP
                    );
                let next = if retry && attempts < 8 {
                    let jitter = (now() + jid) % 17;
                    now() + delay.clamp(0, 604800).max((30 << attempts) + jitter)
                } else {
                    0
                };
                let label = if retry && next == 0
                    || (!blocked
                        && !retry
                        && !matches!(
                            msg,
                            PERM | FULL
                                | CHANGE
                                | "File exceeds limit"
                                | "Drive request declined"
                                | "Drive item changed"
                        )) {
                    "Failed"
                } else {
                    msg
                };
                db.execute("UPDATE jobs SET state=?,attempts=attempts+?,due=?,speed=0 WHERE id=? AND state NOT IN ('Cancelled','Paused')",params![label,i64::from(retry),next,jid])?;
                if msg == AUTH {
                    put(db, "auth", "1")?;
                    return Err(AUTH.into());
                }
                if !blocked && next == 0 {
                    fail += 1
                }
                if msg == FULL
                    || msg == BUSY
                    || msg == NETWORK
                    || blocked && msg != STOP && msg != "Source paused"
                {
                    break;
                }
            }
        }
    }
    if count > 0 {
        let _ = d.verified(db, id);
    }
    let quota: V = serde_json::from_str(&get(db, "profile")?)?;
    let q = &quota["storageQuota"];
    let limit = n(&q["limit"]);
    Ok(
        json!({"uploaded":count,"failed":fail,"warning":limit>0&&n(&q["usage"]) as f64/limit as f64>0.9,"pending":sources(db)?["pending"]}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    fn db() -> Db {
        let db = Db::open_in_memory().unwrap();
        db.execute_batch(include_str!("schema.sql")).unwrap();
        db
    }
    fn items(k: i64) -> V {
        json!({"uri":format!("content://camera/{k}"),"name":"施工 ñ.jpg","mime":"image/jpeg","size":4321,"mtime":100,"date":"2026-12-29","path":"DCIM/Camera"})
    }
    #[test]
    fn calendar() {
        for (input, path) in [
            ("2026-12-31", "2026/December/31 December"),
            ("2027-01-01", "2027/January/01 January"),
            ("2028-02-29", "2028/February/29 February"),
            ("2028-03-01", "2028/March/01 March"),
        ] {
            assert_eq!(date(input).unwrap(), format!("Marzuki Cloud/{path}"));
            assert!(chrono::NaiveDate::parse_from_str(
                &date(input).unwrap(),
                "Marzuki Cloud/%Y/%B/%d %B"
            )
            .is_ok());
        }
        assert!(date("2027-02-29").is_err())
    }
    #[test]
    fn categories() {
        for (path, name, mapping, result) in [
            ("WhatsApp", "Site.pdf", "Camera", "Camera"),
            ("WhatsApp", "IMG_A.png", "", "WhatsApp"),
            ("Screenshots", "خطة.png", "", "Screenshots"),
            ("DCIM", "x.heic", "", "Camera"),
            ("DCIM", "IMG_0.MP4", "", "Videos"),
            ("Download", "backup.zip", "", "Downloads"),
            ("notes", "施工.DWG", "", "Documents"),
            ("notes", "site.dxf", "", "Documents"),
            ("notes", "Sheet.xlsx", "", "Documents"),
        ] {
            assert_eq!(
                category(path, name, "", mapping, "Camera").as_deref(),
                Some(result)
            )
        }
        for name in [
            "x.tmp",
            "video.crdownload",
            "~$book.xlsx",
            ".nomedia",
            "partial.part",
        ] {
            assert_eq!(category("Downloads", name, "", "", "Documents"), None)
        }
    }
    #[test]
    fn new_only_preview_and_revision() {
        let db = db();
        let src = "content://tree";
        ui::action(&db, &json!({"op":"source","uri":src})).unwrap();
        let mut v = json!({"source":src,"items":[items(0)],"end":true,"preview":true});
        assert_eq!(discover(&db, &v).unwrap()["bytes"], 4321);
        v["preview"] = false.into();
        assert_eq!(discover(&db, &v).unwrap()["count"], 0);
        assert_eq!(discover(&db, &v).unwrap()["count"], 0);
        assert_eq!(changes(&db, &v).unwrap()["indices"], json!([]));
        v["items"][0]["mtime"] = 101.into();
        assert_eq!(changes(&db, &v).unwrap()["indices"], json!([0]));
        assert_eq!(discover(&db, &v).unwrap()["count"], 1);
        assert_eq!(
            job(&db, 1).unwrap().day,
            "Marzuki Cloud/2026/December/29 December"
        );
        v["items"][0]["size"] = 0.into();
        assert_eq!(discover(&db, &v).unwrap()["count"], 0);
    }
    #[test]
    fn thousand_photos() {
        let db = db();
        let src = "content://tree";
        ui::action(&db, &json!({"op":"source","uri":src,"existing":true})).unwrap();
        let start = Instant::now();
        let packet =
            json!({"source":src,"items":(0..1000).map(items).collect::<Vec<_>>(),"end":true});
        assert_eq!(discover(&db, &packet).unwrap()["count"], 1000);
        assert_eq!(discover(&db, &packet).unwrap()["count"], 0);
        assert_eq!(sources(&db).unwrap()["pending"], 1000);
        let page = ui::render(&db, &json!({"page":"activity"})).unwrap();
        assert!(page["rows"].as_array().unwrap().len() < 70);
        eprintln!(
            "1000 insertions, replay and first page {:?}",
            start.elapsed()
        );
    }
    #[test]
    fn stream() {
        let mut ticks = 0;
        let start = Instant::now();
        let (bytes, h) = hash(std::io::repeat(0x2a).take(128 * 1024 * 1024), || {
            ticks += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(bytes, 128 * 1024 * 1024);
        assert!(ticks >= 8);
        assert_eq!(h.len(), 64);
        eprintln!("128 MiB stream {:?}", start.elapsed());
        assert!(hash(std::io::repeat(1), || Err(STOP.into())).is_err())
    }
    #[test]
    fn server_verification() {
        let db = db();
        discover(&db, &json!({"source":"manual","items":[items(2)]})).unwrap();
        db.execute("UPDATE jobs SET remote='id',digest='abc'", [])
            .unwrap();
        let j = job(&db, 1).unwrap();
        let mut remote = json!({"id":"id","parents":["d"],"size":"4321","appProperties":{"marzukiHash":"abc"},"trashed":false,"sha256Checksum":"wrong"});
        assert!(verify(&db, &j, "d", &remote).is_err());
        remote["sha256Checksum"] = "abc".into();
        assert!(verify(&db, &j, "other", &remote).is_err());
        verify(&db, &j, "d", &remote).unwrap();
        ui::action(&db, &json!({"op":"clear"})).unwrap();
        assert_eq!(
            ui::action(&db, &json!({"op":"copy:id"})).unwrap()["url"],
            "https://drive.google.com/file/d/id/view"
        );
        ui::action(&db, &json!({"op":"again:1"})).unwrap();
        assert!(job(&db, 2).unwrap().force)
    }
    #[test]
    fn isolation_and_restart() {
        let dir = std::env::temp_dir().join(format!("marzuki-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.to_str().unwrap();
        {
            let db = open(path, "a").unwrap();
            discover(&db, &json!({"source":"manual","items":[items(1)]})).unwrap();
            ui::action(&db, &json!({"op":"pause:1"})).unwrap();
            assert!(state(&db, 1, "Uploading").is_err());
        }
        {
            let a = open(path, "a").unwrap();
            let b = open(path, "b").unwrap();
            ui::action(&a, &json!({"op":"resume:1"})).unwrap();
            assert_eq!(sources(&a).unwrap()["pending"], 1);
            assert_eq!(sources(&b).unwrap()["pending"], 0);
            ui::action(&a, &json!({"op":"cancel:1"})).unwrap();
            assert_eq!(sources(&a).unwrap()["pending"], 0);
        }
        std::fs::remove_dir_all(dir).unwrap()
    }
    struct Device(V);
    impl Platform for Device {
        fn call(&mut self, _: V) -> R<V> {
            Ok(self.0.clone())
        }
    }
    #[test]
    fn constraints() {
        let db = db();
        discover(&db, &json!({"source":"manual","items":[items(1)]})).unwrap();
        let j = job(&db, 1).unwrap();
        let mut device = Device(json!({"running":true,"battery":80}));
        assert_eq!(
            check(&db, &mut device, &j).unwrap_err().0,
            "Waiting for network"
        );
        device.0["online"] = true.into();
        assert_eq!(
            check(&db, &mut device, &j).unwrap_err().0,
            "Waiting for Wi-Fi"
        );
        device.0["wifi"] = true.into();
        assert!(check(&db, &mut device, &j).is_ok());
        device.0["saver"] = true.into();
        assert!(check(&db, &mut device, &j).is_err());
        device.0["saver"] = false.into();
        put(&db, "charging", "1").unwrap();
        assert_eq!(
            check(&db, &mut device, &j).unwrap_err().0,
            "Waiting for charging"
        );
        device.0["running"] = false.into();
        assert!(check(&db, &mut device, &j).is_err());
    }
}
#[cfg(test)]
mod recovery {
    use super::*;
    use std::os::fd::IntoRawFd;
    struct Source(std::path::PathBuf);
    impl Platform for Source {
        fn call(&mut self, r: V) -> R<V> {
            Ok(match s(&r["op"]) {
                "stat" => json!({"size":BLOCK+123,"mtime":42}),
                "open" => json!(File::open(&self.0)?.into_raw_fd()),
                "decrypt" | "encrypt" => r["value"].clone(),
                _ => json!({"online":true,"wifi":true,"battery":88,"running":true}),
            })
        }
    }
    #[test]
    fn interrupted_transfer_and_duplicate() {
        let file = std::env::temp_dir().join(format!("marzuki-stream-test-{}", std::process::id()));
        let mut source = Source(file.clone());
        let bytes = vec![29u8; BLOCK + 123];
        let sum = format!("{:x}", Sha256::digest(&bytes));
        {
            use std::io::Write;
            File::create_new(&file).unwrap().write_all(&bytes).unwrap();
        }
        let db = Db::open_in_memory().unwrap();
        db.execute_batch(include_str!("schema.sql")).unwrap();
        let item = json!({"uri":"content://test/video","name":"サイト.mp4","size":bytes.len(),"mime":"video/mp4","mtime":42,"date":"2026-12-29"});
        discover(&db, &json!({"source":"manual","items":[item,item]})).unwrap();
        let (base, handle) = drive::tests::server(8, move |head, body, i| {
            let host = head.lines().find_map(|l| l.strip_prefix("Host: ")).unwrap();
            let ok = |data: V| (200, String::new(), data.to_string());
            match i {
                0 => ok(json!({"ids":["remote"]})),
                1 => {
                    let metadata: V = serde_json::from_slice(body).unwrap();
                    assert_eq!(metadata["name"], "サイト.mp4");
                    assert_eq!(metadata["parents"][0], "folder");
                    (
                        200,
                        format!("Location: http://{host}/upload/session\r\n"),
                        String::new(),
                    )
                }
                2 => {
                    assert_eq!(body, &bytes[..BLOCK]);
                    (308, "Range: bytes=0-1048575\r\n".into(), String::new())
                }
                3 => (503, "Retry-After: 5\r\n".into(), "{}".into()),
                4 => (404, String::new(), "{}".into()),
                5 => {
                    assert!(body.is_empty());
                    (308, "Range: bytes=0-1048575\r\n".into(), String::new())
                }
                6 => {
                    assert_eq!(body, &bytes[BLOCK..]);
                    ok(json!({"id":"remote"}))
                }
                _ => ok(
                    json!({"id":"remote","trashed":false,"sha256Checksum":sum,"size":bytes.len(),"parents":["folder"],"appProperties":{"marzukiHash":sum}}),
                ),
            }
        });
        let d = Drive::local(&base);
        let mut days = std::collections::HashMap::new();
        days.insert(
            date("2026-12-29").unwrap(),
            std::collections::HashMap::from([("Videos".into(), "folder".into())]),
        );
        assert_eq!(
            transfer(&db, &d, &mut source, job(&db, 1).unwrap(), &mut days)
                .unwrap_err()
                .0,
            BUSY
        );
        assert_eq!(
            db.query_row("SELECT sent FROM jobs WHERE id=1", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            BLOCK as i64
        );
        transfer(&db, &d, &mut source, job(&db, 1).unwrap(), &mut days).unwrap();
        transfer(&db, &d, &mut source, job(&db, 2).unwrap(), &mut days).unwrap();
        assert_eq!(
            db.query_row("SELECT state FROM jobs WHERE id=2", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            SKIP
        );
        assert_eq!(std::fs::metadata(&file).unwrap().len(), BLOCK as u64 + 123);
        std::fs::remove_file(file).unwrap();
        handle.join().unwrap()
    }
}
