//! Android entry point. No JNI reference or bearer token outlives a call.
mod drive;
mod material;
mod queue;
mod ui;
use jni::{
    objects::{JObject, JString},
    sys::jstring,
    JNIEnv,
};
use rusqlite::{params, Connection as Db, OptionalExtension};
use serde_json::{json, Value as V};
use sha2::{Digest, Sha256};
use std::{io::Read, time::Duration};
const CATS: [&str; 6] = [
    "Camera",
    "Screenshots",
    "Documents",
    "Videos",
    "WhatsApp",
    "Downloads",
];
const AUTH: &str = "Reconnect Google Drive";
const PERM: &str = "File permission required";
const FULL: &str = "Google Drive storage is full";
const NETWORK: &str = "Upload interrupted";
const LOCAL: &str = "Check available phone storage";
const BUSY: &str = "Waiting for Drive";
type R<T> = Result<T, Fault>;
#[derive(Debug)]
struct Fault(&'static str, i64);
impl From<&'static str> for Fault {
    fn from(x: &'static str) -> Self {
        Self(x, 0)
    }
}
impl From<rusqlite::Error> for Fault {
    fn from(_: rusqlite::Error) -> Self {
        LOCAL.into()
    }
}
impl From<std::io::Error> for Fault {
    fn from(_: std::io::Error) -> Self {
        PERM.into()
    }
}
impl From<serde_json::Error> for Fault {
    fn from(_: serde_json::Error) -> Self {
        "Unexpected response".into()
    }
}
fn s(v: &V) -> &str {
    v.as_str().unwrap_or_default()
}
fn n(v: &V) -> i64 {
    v.as_i64().or_else(|| s(v).parse().ok()).unwrap_or_default()
}
fn now() -> i64 {
    chrono::Utc::now().timestamp()
}
fn key(x: &str) -> String {
    format!("{:x}", Sha256::digest(x))
}
fn valid(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
}
fn open(dir: &str, id: &str) -> R<Db> {
    let db = Db::open(format!("{dir}/{}.sqlite", key(id)))?;
    db.busy_timeout(Duration::from_secs(4))?;
    db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;")?;
    if db.query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))? == 0 {
        db.execute_batch(include_str!("schema.sql"))?;
    }
    Ok(db)
}
fn get(db: &Db, k: &str) -> R<String> {
    Ok(db
        .query_row("SELECT val FROM kv WHERE k=?", [k], |r| r.get(0))
        .optional()?
        .unwrap_or_default())
}
fn put(db: &Db, k: &str, v: &str) -> R<()> {
    db.execute("INSERT OR REPLACE INTO kv VALUES(?,?)", [k, v])?;
    Ok(())
}
fn flag(db: &Db, k: &str) -> R<bool> {
    Ok(get(db, k)? == "1")
}
fn num(db: &Db, k: &str) -> R<i64> {
    Ok(get(db, k)?.parse().unwrap_or_default())
}
trait Platform {
    fn call(&mut self, v: V) -> R<V>;
}
struct Bridge<'a, 'b> {
    env: &'a mut JNIEnv<'b>,
    obj: JObject<'b>,
}
impl Platform for Bridge<'_, '_> {
    fn call(&mut self, v: V) -> R<V> {
        let e = &mut self.env;
        let result = e.with_local_frame(6, |e| -> jni::errors::Result<String> {
            let arg = e.new_string(v.to_string())?;
            let out = JString::from(
                e.call_method(
                    &self.obj,
                    "platform",
                    "(Ljava/lang/String;)Ljava/lang/String;",
                    &[(&arg).into()],
                )?
                .l()?,
            );
            let res = e.get_string(&out)?.into();
            Ok(res)
        });
        let out: V = serde_json::from_str(&result.map_err(|_| {
            let _ = e.exception_clear();
            PERM
        })?)?;
        if out.is_null() {
            return Err(PERM.into());
        }
        Ok(out)
    }
}
fn run(req: V, p: &mut dyn Platform) -> R<V> {
    let op = s(&req["op"]);
    let dir = s(&req["dir"]);
    let id = s(&req["account"]);
    let token = s(&req["token"]);
    if op == "login" {
        let d = drive::Drive::new(token)?;
        let user = d.about()?;
        let aid = s(&user["user"]["permissionId"]);
        if !valid(aid) || s(&user["user"]["emailAddress"]).is_empty() {
            return Err(AUTH.into());
        }
        let db = open(dir, aid)?;
        put(&db, "profile", &user.to_string())?;
        d.folder(&db, "Marzuki Cloud", "root")?;
        put(&db, "auth", "0")?;
        return Ok(
            json!({"account":aid,"email":user["user"]["emailAddress"],"onboard":!flag(&db,"ready")?}),
        );
    }
    if !valid(id) {
        return ui::welcome(&req);
    }
    let db = open(dir, id)?;
    match op {
        "render" => ui::render(&db, &req),
        "changes" => queue::changes(&db, &req),
        "discover" => queue::discover(&db, &req),
        "sources" => queue::sources(&db),
        "sync" => queue::sync(&db, id, token, p),
        "auth" => {
            put(&db, "auth", "1")?;
            Ok(json!({}))
        }
        "access" => drive::access(&db, id, token, &req),
        _ => ui::action(&db, &req),
    }
}
#[no_mangle]
pub extern "system" fn Java_win_marzuki_cloud_Bridge_invoke<'a>(
    mut env: JNIEnv<'a>,
    obj: JObject<'a>,
    input: JString<'a>,
) -> jstring {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<V> {
        let raw: String = env.get_string(&input).map_err(|_| LOCAL)?.into();
        run(
            serde_json::from_str(&raw)?,
            &mut Bridge { env: &mut env, obj },
        )
    }));
    let mut out = r
        .unwrap_or_else(|_| Err("Operation interrupted".into()))
        .unwrap_or_else(|e| json!({"error":e.0,"retry":e.1}));
    if out["rows"].is_array() {
        material::apply(&mut out);
    }
    env.new_string(out.to_string())
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
