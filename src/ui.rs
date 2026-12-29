//! Screen composition, transitions, data queries and commands. Strings after the first colon are opaque.
use super::*;
use chrono::{DateTime, FixedOffset};
fn row(
    kind: &str,
    icon: &str,
    title: impl AsRef<str>,
    sub: impl AsRef<str>,
    cmd: impl AsRef<str>,
) -> V {
    json!({"kind":kind,"icon":icon,"title":title.as_ref(),"sub":sub.as_ref(),"cmd":cmd.as_ref()})
}
fn item(icon: &str, title: impl AsRef<str>, sub: impl AsRef<str>, cmd: impl AsRef<str>) -> V {
    row("row", icon, title, sub, cmd)
}
fn section(t: &str) -> V {
    row("section", "", t, "", "")
}
fn note(t: &str) -> V {
    row("note", "", t, "", "")
}
fn primary(icon: &str, t: &str, c: &str) -> V {
    row("primary", icon, t, "", c)
}
fn pair(a: V, b: V) -> V {
    json!({"kind":"pair","a":a,"b":b})
}
fn small(i: &str, t: &str, c: &str) -> V {
    row("small", i, t, "", c)
}
fn size(v: i64) -> String {
    for (div, u) in [
        (1_i64 << 40, "TB"),
        (1 << 30, "GB"),
        (1 << 20, "MB"),
        (1 << 10, "KB"),
    ] {
        if v >= div {
            return format!("{:.1} {u}", v as f64 / div as f64);
        }
    }
    format!("{v} B")
}
fn toggle(db: &Db, k: &str, title: &str, rev: bool) -> R<V> {
    let mut v = item("", title, "", format!("toggle:{k}"));
    v["on"] = json!(flag(db, k)? ^ rev);
    Ok(v)
}
fn preference(db: &Db, k: &str, title: &str) -> R<V> {
    let mut value = get(db, k)?;
    if value.is_empty() && k == "glass" {
        value = "Balanced".into()
    }
    if value.is_empty() && k == "tempo" {
        value = "Standard".into()
    }
    Ok(item(
        "",
        title,
        match k {
            "limit" if value.is_empty() || value == "0" => "No limit".into(),
            "limit" => format!("{value} MB"),
            "battery" => format!("{value}%"),
            _ => value,
        },
        format!("cycle:{k}"),
    ))
}
fn date_time(t: i64, r: &V) -> String {
    DateTime::from_timestamp(t, 0)
        .zip(FixedOffset::east_opt(n(&r["offset"]) as i32))
        .map(|(d, z)| d.with_timezone(&z).format("%d %b %Y · %H:%M").to_string())
        .unwrap_or_default()
}
pub fn welcome(req: &V) -> R<V> {
    let setup = req["page"] == "setup";
    let rows = if setup {
        vec![section("Connect your Android app"),note("Enable Google Drive API in your Google Cloud project. Register an Android OAuth client for win.marzuki.cloud with this app’s signing SHA-1."),item("copy","Copy signing SHA-1",s(&req["sha"]),"fingerprint"),note("Add your Google account as a test user if the project is in testing. Allow time for changes to take effect."),primary("cloud","Connect Google Drive","login")]
    } else {
        vec![row("hero","cloud","Marzuki Cloud","Your day, organized.",""),row("intro","folder","From site to Drive","Back up selected photos, drawings and reports in daily folders. Keep the originals on your phone.",""),note("You choose what to upload. Only files and folders managed by this app are requested from Drive."),primary("cloud","Connect Google Drive","login"),small("info","Google Cloud setup","go:setup")]
    };
    Ok(
        json!({"title":if setup{"Google setup"}else{""},"rows":rows,"wall":"Misty Mountains","back":setup,"tab":-1,"motion":260,"haptic":true}),
    )
}
fn folder_id(db: &Db, path: &str) -> R<Option<String>> {
    Ok(db
        .query_row("SELECT id FROM folder WHERE path=?", [path], |r| r.get(0))
        .optional()?)
}
fn profile(db: &Db) -> R<V> {
    Ok(serde_json::from_str(&get(db, "profile")?)?)
}
fn home(db: &Db, day: &str, rows: &mut Vec<V>) -> R<()> {
    let p = profile(db)?;
    let q = &p["storageQuota"];
    let used = n(&q["usage"]);
    let cap = n(&q["limit"]);
    let mut ring = row(
        "ring",
        "",
        if q["usage"].is_null() {
            "Unavailable".into()
        } else {
            size(used)
        },
        if cap > 0 {
            format!("of {}\n{} free", size(cap), size((cap - used).max(0)))
        } else {
            "Google storage\nLimit unavailable".into()
        },
        "go:account",
    );
    ring["fraction"] = json!(if cap > 0 {
        (used as f64 / cap as f64).clamp(0., 1.)
    } else {
        -1.
    });
    rows.push(ring);
    let (count, bytes): (i64, i64) = db.query_row(
        "SELECT count(*),coalesce(sum(size),0) FROM jobs WHERE completed>0 AND day=?",
        [day],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let status:String=db.query_row("SELECT state FROM jobs WHERE completed=0 AND state NOT IN ('Cancelled','Duplicate skipped') ORDER BY state='Uploading' DESC,id LIMIT 1",[],|r|r.get(0)).optional()?.unwrap_or(if flag(db,"auto")?{"Auto upload on"}else{"Manual uploads"}.into());
    let label = if flag(db, "paused")? {
        "Paused"
    } else {
        &status
    };
    let mut card = row(
        "today",
        "calendar",
        "Today",
        format!(
            "{} {}  ·  {label}",
            day.rsplit('/').next().unwrap_or_default(),
            day.split('/').nth(1).unwrap_or_default()
        ),
        if count > 0 {
            format!("go:folder:{day}")
        } else {
            "pick".to_owned()
        },
    );
    card["metric"] = json!(if count == 0 {
        "Upload your first file".to_owned()
    } else {
        format!(
            "{count} {}  ·  {}",
            if count == 1 { "file" } else { "files" },
            size(bytes)
        )
    });
    let mut q=db.prepare("SELECT uri FROM jobs WHERE day=? AND completed>0 AND (mime LIKE 'image/%' OR mime LIKE 'video/%') ORDER BY completed DESC LIMIT 3")?;
    card["thumbs"] = json!(q
        .query_map([day], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?);
    rows.push(card);
    if let Some(id) = folder_id(db, day)? {
        rows.push(primary(
            "link",
            "Copy Today’s Folder Link",
            &format!("copy:{id}"),
        ))
    } else {
        rows.push(primary("upload", "Upload Files", "pick"));
        rows.push(note(
            "The link appears when a file dated today is backed up.",
        ))
    }
    rows.push(pair(
        small("refresh-cw", "Sync now", "sync"),
        if folder_id(db, day)?.is_some() {
            small("upload", "Upload files", "pick")
        } else {
            small("folder", "Browse files", "go:files")
        },
    ));
    if let Some(id) = folder_id(db, "Marzuki Cloud")? {
        rows.push(pair(
            small("external-link", "Open Drive", &format!("open:{id}")),
            small("activity", "View activity", "go:activity"),
        ))
    }
    Ok(())
}
fn file_row(r: &rusqlite::Row, req: &V, activity: bool) -> rusqlite::Result<V> {
    let name: String = r.get(0)?;
    let status: String = r.get(1)?;
    let total: i64 = r.get(2)?;
    let sent: i64 = r.get(3)?;
    let id: i64 = r.get(4)?;
    let uri: String = r.get(5)?;
    let done: i64 = r.get(6)?;
    let remote: String = r.get(7)?;
    let speed: i64 = r.get(8)?;
    let mut sub = if done > 0 {
        format!("{}  ·  {}", size(total), date_time(done, req))
    } else {
        format!("{status}  ·  {}", size(total))
    };
    if status == "Uploading" && total > 0 {
        sub = format!(
            "{}%  ·  {} / {}",
            (sent as f64 * 100. / total as f64) as i64,
            size(sent),
            size(total)
        );
        if speed > 0 {
            sub.push_str(&format!("  ·  {}/s", size(speed)));
            if total > sent {
                sub.push_str(&format!("  ·  ~{} s", (total - sent) / speed + 1))
            }
        }
    }
    let mut v = row(
        "file",
        "file",
        name,
        sub,
        if done > 0 {
            format!("go:link:{remote}")
        } else {
            format!("go:job:{id}")
        },
    );
    v["uri"] = json!(uri);
    v["remote"] = json!(remote);
    if activity && status == "Uploading" {
        v["progress"] = json!(sent as f64 / total.max(1) as f64)
    }
    if done > 0 {
        v["selected"] = json!(req["selected"]
            .as_array()
            .is_some_and(|a| a.iter().any(|x| *x == remote)));
        v["extra"] = json!(format!("copy:{remote}"))
    }
    Ok(v)
}
const FIELDS: &str = "name,state,size,sent,id,uri,completed,remote,speed";
fn listing(db: &Db, req: &V, rows: &mut Vec<V>, path: &str, activity: bool) -> R<()> {
    let grid = flag(db, "grid")? && !activity;
    let mut order = if flag(db, "alpha")? {
        "name COLLATE NOCASE"
    } else {
        "completed DESC,id DESC"
    };
    let mut filter = "completed>0 AND day||'/'||category=?1";
    let mut term = path.to_string();
    if activity {
        filter = "hidden=0 AND state NOT IN ('Cancelled','Duplicate skipped') AND ?1=''";
        order="CASE WHEN state='Uploading' THEN 0 WHEN completed>0 THEN 3 WHEN state IN ('Failed','Drive request declined','File permission required','Drive item changed','File changed • select again','Google Drive storage is full','File exceeds limit') THEN 2 ELSE 1 END,completed DESC,id DESC"
    } else if path.is_empty() {
        filter = "completed>0 AND instr(lower(name),lower(?1))>0";
        term = s(&req["query"]).into()
    }
    let mut stmt = db.prepare(&format!(
        "SELECT {FIELDS} FROM jobs WHERE {filter} ORDER BY {order} LIMIT 61 OFFSET ?2"
    ))?;
    let offset = n(&req["offsetRows"]).max(0);
    let mut files = stmt
        .query_map(params![term, offset], |r| file_row(r, req, activity))?
        .collect::<Result<Vec<_>, _>>()?;
    let more = files.len() > 60;
    files.truncate(60);
    if !activity {
        rows.push(pair(
            small(
                if grid { "list" } else { "layout-grid" },
                if grid { "List" } else { "Grid" },
                "toggle:grid",
            ),
            small(
                "arrow-down-up",
                if flag(db, "alpha")? { "Name" } else { "Newest" },
                "toggle:alpha",
            ),
        ));
        rows.push(small("upload", "Upload files", "pick"));
    }
    if files.is_empty() {
        rows.push(note(if activity {
            "Your upload activity will appear here."
        } else {
            "No matching uploads in this folder."
        }))
    }
    if grid {
        for chunk in files.chunks(2) {
            rows.push(json!({"kind":"grid","files":chunk}))
        }
    } else {
        let mut group = "";
        for f in files {
            if activity {
                let next = if f["progress"].is_number() {
                    "Uploading"
                } else if f["selected"].is_boolean() {
                    "Completed"
                } else if [
                    "Failed",
                    "Drive request declined",
                    PERM,
                    "Drive item changed",
                    "File changed",
                    FULL,
                    "File exceeds",
                ]
                .iter()
                .any(|k| s(&f["sub"]).starts_with(k))
                {
                    "Needs attention"
                } else {
                    "Waiting"
                };
                if group != next {
                    rows.push(section(next));
                    group = next
                }
            }
            rows.push(f)
        }
    }
    if offset > 0 {
        rows.push(small("arrow-left", "Previous page", "prev"))
    }
    if more {
        rows.push(small("arrow-right", "Next page", "next"))
    }
    Ok(())
}
fn explorer(db: &Db, req: &V, path: &str, rows: &mut Vec<V>) -> R<()> {
    if path == "Marzuki Cloud" {
        rows.push(pair(
            small("calendar", "Choose date", "calendar"),
            small("search", "Search", "search"),
        ));
        rows.push(pair(
            small("star", "Favorites", "go:favorites"),
            small("link", "Recent links", "go:recent"),
        ));
    }
    if let Some(id) = folder_id(db, path)? {
        rows.push(pair(
            small("link", "Copy link", &format!("copy:{id}")),
            small("external-link", "Details", &format!("go:link:{id}")),
        ))
    }
    if let Some((parent, _)) = path.rsplit_once('/') {
        rows.push(small(
            "arrow-left",
            &parent.replace('/', "  /  "),
            &format!("go:folder:{parent}"),
        ))
    }
    if path.split('/').count() == 4 {
        let mut days = db
            .prepare("SELECT DISTINCT day FROM jobs WHERE completed>0 ORDER BY day")?
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let parse =
            |path: &str| chrono::NaiveDate::parse_from_str(path, "Marzuki Cloud/%Y/%B/%d %B").ok();
        days.sort_by_key(|d| parse(d));
        let prev = days.iter().rev().find(|d| parse(d) < parse(path));
        let next = days.iter().find(|d| parse(d) > parse(path));
        if prev.is_some() || next.is_some() {
            let nav = |d: Option<&String>, icon: &str| {
                d.map_or_else(
                    || small("calendar", "Choose date", "calendar"),
                    |d| {
                        small(
                            icon,
                            d.rsplit('/').next().unwrap_or_default(),
                            &format!("go:folder:{d}"),
                        )
                    },
                )
            };
            rows.push(pair(nav(prev, "arrow-left"), nav(next, "arrow-right")))
        }
    }
    if path.split('/').count() == 5 {
        return listing(db, req, rows, path, false);
    }
    let mut stmt=db.prepare("SELECT child.path,(SELECT count(*) FROM jobs WHERE completed>0 AND (day||'/'||category=child.path OR instr(day||'/',child.path||'/')=1)) FROM folder child JOIN folder parent ON child.parent=parent.id WHERE parent.path=? ORDER BY child.rowid DESC")?;
    let mut folders = stmt
        .query_map([path], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    if path.split('/').count() == 4 {
        folders.sort_by_key(|(p, _)| CATS.iter().position(|c| p.ends_with(c)));
    }
    if folders.is_empty() {
        rows.push(note(
            "No backed-up files here yet. Folders appear as uploads begin.",
        ));
        rows.push(primary("upload", "Upload Files", "pick"))
    }
    for (p, count) in folders {
        rows.push(item(
            "folder",
            p.rsplit('/').next().unwrap_or_default(),
            format!("{count} {}", if count == 1 { "file" } else { "files" }),
            format!("go:folder:{p}"),
        ))
    }
    Ok(())
}
fn link_detail(db: &Db, req: &V, id: &str, rows: &mut Vec<V>) -> R<()> {
    let (path,url,created,fav):(String,String,String,bool)=db.query_row("SELECT path,link,created,favorite FROM folder WHERE id=?1 UNION ALL SELECT name,link,'',0 FROM jobs WHERE remote=?1 AND completed>0",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
    let folder = !created.is_empty();
    let mut hero = row(
        "link",
        if folder { "folder" } else { "file" },
        path.rsplit('/').next().unwrap_or_default(),
        "Google Drive",
        "",
    );
    hero["id"] = json!(id);
    if folder {
        let count:i64=db.query_row("SELECT count(*) FROM jobs WHERE completed>0 AND instr(day||'/'||category||'/',?||'/')=1",[&path],|r|r.get(0))?;
        hero["sub"] = json!(format!(
            "Google Drive  ·  {count} {}  ·  {}",
            if count == 1 { "file" } else { "files" },
            created.get(..10).unwrap_or_default()
        ));
    } else {
        let (uri, day, category, bytes, completed, job): (String, String, String, i64, i64, i64) =
            db.query_row(
                "SELECT uri,day,category,size,completed,id FROM jobs WHERE remote=?",
                [id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                },
            )?;
        hero["uri"] = json!(uri);
        hero["cmd"] = json!(format!("local:{uri}"));
        hero["sub"] = json!(format!(
            "{day}/{category}\n{}  ·  Uploaded {}",
            size(bytes),
            date_time(completed, req)
        ));
        hero["job"] = json!(job)
    }
    let job = n(&hero["job"]);
    rows.push(hero);
    rows.push(item("link", url, "", format!("copy:{id}")));
    rows.push(primary("copy", "Copy Link", &format!("copy:{id}")));
    rows.push(pair(
        small("share-2", "Share", &format!("share:{id}")),
        small("external-link", "Open in Drive", &format!("open:{id}")),
    ));
    rows.push(item(
        "lock",
        "Manage access",
        if s(&req["level"]).is_empty() {
            "Check current Drive permissions"
        } else {
            s(&req["level"])
        },
        format!("access:{id}"),
    ));
    rows.push(note("Copying a link keeps access unchanged. Private links require an authorized account or connector."));
    if folder {
        rows.push(item(
            "star",
            if fav {
                "Remove from favorites"
            } else {
                "Add to favorites"
            },
            "",
            format!("favorite:{id}"),
        ))
    } else {
        rows.push(item(
            "upload",
            "Upload again",
            "Creates an additional copy",
            format!("again:{job}"),
        ))
    }
    Ok(())
}
fn sources_screen(db: &Db, rows: &mut Vec<V>) -> R<()> {
    rows.push(note("Choose a folder and its subfolders for automatic backup. Android may block Downloads, storage roots and protected folders. Use Upload Files for individual items."));
    let mut stmt =
        db.prepare("SELECT uri,label,mapping,mode,issue FROM sources WHERE enabled=1")?;
    let mut count = 0;
    for result in stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
        ))
    })? {
        let (uri, name, cat, mode, issue) = result?;
        count += 1;
        rows.push(item(
            "folder",
            name,
            format!(
                "{}  ·  {}  {}",
                if cat.is_empty() { "Automatic" } else { &cat },
                if mode == "baseline" {
                    "Preparing baseline"
                } else if mode == "import" {
                    "Include existing"
                } else {
                    "New files"
                },
                issue
            ),
            format!("mapping:{uri}"),
        ));
        rows.push(small("minus", "Remove source", &format!("remove:{uri}")))
    }
    rows.push(primary("folder-plus", "Choose a Folder", "tree"));
    rows.push(note("New files only skips files present at the first scan. Tap a folder to change its category mapping."));
    if !flag(db, "ready")? {
        rows.push(small(
            "arrow-right",
            if count == 0 {
                "Use manual uploads"
            } else {
                "Continue"
            },
            "go:review",
        ))
    } else {
        rows.push(item(
            "list",
            "Categories",
            "Choose which files to include",
            "go:categories",
        ))
    }
    Ok(())
}
fn settings(db: &Db, rows: &mut Vec<V>, page: &str) -> R<()> {
    let p = profile(db)?;
    let user = &p["user"];
    match page {
        "account" => {
            rows.push(item(
                "user",
                s(&user["displayName"]),
                s(&user["emailAddress"]),
                "",
            ));
            rows.push(item(
                "cloud",
                "Reconnect",
                "Refresh Google Drive access",
                "login",
            ));
            rows.push(item(
                "user",
                "Switch account",
                "Queues stay separate",
                "switch",
            ));
            rows.push(item(
                "log-out",
                "Sign out",
                "Keep local history and pause this account",
                "signout",
            ));
            rows.push(item(
                "unlink",
                "Disconnect Drive",
                "Revoke authorization. Keep original and cloud files.",
                "disconnect",
            ));
        }
        "categories" => {
            for cat in CATS {
                rows.push(toggle(db, &format!("off{cat}"), cat, true)?)
            }
            rows.push(preference(db, "fallback", "Other file types")?);
            rows.push(note("Category exclusions apply to automatic discovery. Upload Files always uses your explicit selection."))
        }
        "preferences" | "review" => {
            if page == "review" {
                rows.push(section("Your backup"));
                rows.push(note("Only selected folders are scanned. Backups are one-way and private by default. No originals are deleted."));
                rows.push(item(
                    "folder",
                    "Marzuki Cloud",
                    "Example · 2026 / December / 29 December / Camera",
                    "go:categories",
                ))
            } else {
                rows.push(toggle(db, "auto", "Automatic upload", false)?)
            }
            rows.push(toggle(db, "wifi", "Wi-Fi only", false)?);
            rows.push(note(
                "Turn off Wi-Fi only to allow mobile data, including manual uploads.",
            ));
            for (k, t) in [
                ("background", "Periodic background checks"),
                ("charging", "Charging only"),
                ("saver", "Respect Battery Saver"),
                ("quiet", "Quiet hours · 10 pm to 7 am"),
            ] {
                rows.push(toggle(db, k, t, false)?)
            }
            rows.push(toggle(db, "novideo", "Include videos", true)?);
            rows.push(preference(db, "battery", "Minimum battery")?);
            rows.push(preference(db, "limit", "Maximum file size")?);
            rows.push(item(
                "list",
                "Categories",
                "Automatic mapping and exclusions",
                "go:categories",
            ));
            if page == "review" {
                let count: i64 =
                    db.query_row("SELECT count(*) FROM sources WHERE enabled=1", [], |r| {
                        r.get(0)
                    })?;
                rows.push(primary(
                    "check",
                    if count > 0 {
                        "Enable Automatic Backup"
                    } else {
                        "Continue to Dashboard"
                    },
                    "confirm",
                ))
            }
        }
        "appearance" => {
            rows.push(preference(db, "wall", "Background")?);
            rows.push(preference(db, "glass", "Glass tint")?);
            rows.push(preference(db, "tempo", "Animation speed")?);
            rows.push(item(
                "image",
                "Choose wallpaper",
                "Stored on this device",
                "wallpaper",
            ));
            for (k, t) in [
                ("opaque", "Reduced transparency"),
                ("motion", "Reduce motion"),
                ("haptic", "Haptic feedback"),
                ("memory", "Low memory mode"),
            ] {
                rows.push(toggle(db, k, t, false)?)
            }
            rows.push(item(
                "trash-2",
                "Clear thumbnails",
                "In-memory cache only",
                "clearcache",
            ))
        }
        "notifications" => {
            rows.push(item(
                "bell",
                "Allow notifications",
                "Open Android notification settings",
                "notify",
            ));
            for (k, t) in [
                ("complete", "Uploads completed"),
                ("failure", "Upload failed"),
                ("warning", "Storage warning"),
                ("reconnect", "Reconnect required"),
                ("summary", "Daily summary after 8 pm"),
            ] {
                rows.push(toggle(db, k, t, false)?)
            }
        }
        "about" => {
            rows.push(section("Marzuki Cloud 0.1.0-alpha.1"));
            rows.push(note("Your phone sends selected files directly to Google Drive. No ads or analytics. Deleting a file here or in Drive never triggers deletion on the other side. Local history stays on this device until app data is erased."));
            rows.push(note("Android may defer work in Doze or Battery Saver. On Realme, check App battery management and allow background activity if uploads are delayed."));
            rows.push(item("info", "Open-source notices", "", "licenses"));
            rows.push(item(
                "share-2",
                "Export diagnostics",
                "Counts only. No file or account identifiers.",
                "diagnostics",
            ));
        }
        _ => {
            rows.push(item(
                "user",
                s(&user["displayName"]),
                s(&user["emailAddress"]),
                "go:account",
            ));
            rows.push(section("Backup"));
            rows.push(toggle(db, "auto", "Automatic upload", false)?);
            rows.push(toggle(db, "wifi", "Wi-Fi only", false)?);
            rows.push(item(
                "folder",
                "Source folders",
                "Choose folders and mappings",
                "go:sources",
            ));
            rows.push(item(
                "sliders-horizontal",
                "Upload preferences",
                "Battery, size limits and categories",
                "go:preferences",
            ));
            rows.push(item(
                "refresh-cw",
                "Sync now",
                "Check selected sources and resume eligible work",
                "sync",
            ));
            rows.push(section("App"));
            for (i, t, c) in [
                ("image", "Appearance", "appearance"),
                ("bell", "Notifications", "notifications"),
                ("info", "Privacy & about", "about"),
            ] {
                rows.push(item(i, t, "", format!("go:{c}")))
            }
        }
    }
    Ok(())
}
pub fn render(db: &Db, r: &V) -> R<V> {
    let page = s(&r["page"]);
    let (kind, arg) = page.split_once(':').unwrap_or((page, ""));
    let mut rows = vec![];
    let ready = flag(db, "ready")?;
    let mut title = match kind {
        "home" => "Marzuki Cloud",
        "files" => "Files",
        "folder" => arg.rsplit('/').next().unwrap_or_default(),
        "job" => "Transfer",
        "activity" => "Activity",
        "link" => "Link details",
        "sources" => "Source folders",
        "review" => "Upload preferences",
        "account" => "Google account",
        "preferences" => "Upload preferences",
        "about" => "Privacy & about",
        "recent" => "Recent links",
        "favorites" => "Favorites",
        "categories" => "Categories",
        "appearance" => "Appearance",
        "notifications" => "Notifications",
        "search" => "Search",
        _ => "Settings",
    }
    .to_owned();
    let tab = match kind {
        "home" => 0,
        "files" | "folder" | "search" | "favorites" | "recent" | "link" => 1,
        "activity" | "job" => 2,
        _ => 3,
    };
    if flag(db, "auth")? {
        rows.push(item("lock", AUTH, "Uploads are paused", "login"))
    }
    if r["online"] == false {
        rows.push(note("Offline · Showing saved information."))
    }
    let selected = r["selected"].as_array().map_or(0, Vec::len);
    if selected > 0 {
        title = format!("{selected} selected");
        rows.push(pair(
            small("copy", "Copy links", "multi"),
            small("x", "Clear", "unselect"),
        ))
    }
    match kind {
        "home" => home(db, &queue::date(s(&r["today"]))?, &mut rows)?,
        "files" => explorer(db, r, "Marzuki Cloud", &mut rows)?,
        "folder" => explorer(db, r, arg, &mut rows)?,
        "search" => {
            rows.push(item("search", s(&r["query"]), "Change search", "search"));
            listing(db, r, &mut rows, "", false)?
        }
        "recent" | "favorites" => {
            let mut stmt=db.prepare(if kind=="recent"{"SELECT path,id,recent FROM folder WHERE recent>0 UNION ALL SELECT name,remote,recent FROM jobs WHERE recent>0 ORDER BY recent DESC LIMIT 60"}else{"SELECT path,id,0 FROM folder WHERE favorite=1 ORDER BY path"})?;
            let before = rows.len();
            for res in stmt.query_map([], |q| {
                Ok(item(
                    "link",
                    q.get::<_, String>(0)?,
                    "",
                    format!("go:link:{}", q.get::<_, String>(1)?),
                ))
            })? {
                rows.push(res?)
            }
            if rows.len() == before {
                rows.push(note("Open a link or save a favorite to see it here."))
            }
        }
        "link" => link_detail(db, r, arg, &mut rows)?,
        "activity" => {
            rows.push(pair(
                small("upload", "Upload files", "pick"),
                small("refresh-cw", "Sync now", "sync"),
            ));
            rows.push(pair(
                small(
                    "pause",
                    if flag(db, "paused")? {
                        "Resume all"
                    } else {
                        "Pause all"
                    },
                    "toggle:paused",
                ),
                small("rotate-ccw", "Retry failed", "retry"),
            ));
            listing(db, r, &mut rows, "", true)?;
            rows.push(small("trash-2", "Clear completed history", "clear"))
        }
        "job" => {
            let (v, st): (V, String) = db.query_row(
                &format!("SELECT {FIELDS} FROM jobs WHERE id=?"),
                [arg],
                |q| Ok((file_row(q, r, true)?, q.get(1)?)),
            )?;
            rows.push(v);
            if st != "Completed" {
                rows.push(primary(
                    "refresh-cw",
                    if st == "Paused" { "Resume" } else { "Retry" },
                    &format!("resume:{arg}"),
                ));
                if st != "Paused" {
                    rows.push(small("pause", "Pause", &format!("pause:{arg}")))
                }
                rows.push(small("x", "Cancel upload", &format!("cancel:{arg}")));
                rows.push(small("upload", "Select a file again", "pick"))
            }
        }
        "sources" => sources_screen(db, &mut rows)?,
        _ => settings(db, &mut rows, kind)?,
    }
    Ok(
        json!({"pending":queue::pending(db)?>0,"title":title,"rows":rows,"tab":if ready{tab}else{-1},"back":!matches!(kind,"home"|"activity"|"settings"|"files"),"wall":get(db,"wall")?,"glass":get(db,"glass")?,"opaque":flag(db,"opaque")?,"motion":if flag(db,"motion")?{0}else{match get(db,"tempo")?.as_str(){"Quick"=>175,"Gentle"=>315,_=>250}},"haptic":flag(db,"haptic")?,"memory":flag(db,"memory")?,"ready":ready}),
    )
}
fn cycle(db: &Db, k: &str, options: &[&str]) -> R<()> {
    let cur = get(db, k)?;
    let i = options
        .iter()
        .position(|x| *x == cur)
        .map_or(0, |i| (i + 1) % options.len());
    put(db, k, options[i])
}
fn copy(db: &Db, id: &str) -> R<String> {
    let link:String=db.query_row("SELECT link FROM folder WHERE id=?1 UNION ALL SELECT link FROM jobs WHERE remote=?1 AND completed>0",[id],|r|r.get(0))?;
    db.execute("UPDATE folder SET recent=? WHERE id=?", params![now(), id])?;
    db.execute(
        "UPDATE jobs SET recent=? WHERE remote=?",
        params![now(), id],
    )?;
    Ok(link)
}
pub fn action(db: &Db, r: &V) -> R<V> {
    let command = s(&r["op"]);
    let (op, arg) = command.split_once(':').unwrap_or((command, ""));
    match op {
        "source" => {
            let uri = s(&r["uri"]);
            if !uri.starts_with("content://") {
                return Err(PERM.into());
            }
            let tx = db.unchecked_transaction()?;
            tx.execute("DELETE FROM seen WHERE src=?", [uri])?;
            tx.execute(
                "INSERT OR REPLACE INTO sources(uri,label,mode) VALUES(?,?,?)",
                params![
                    uri,
                    s(&r["label"]),
                    if r["existing"] == true {
                        "import"
                    } else {
                        "baseline"
                    }
                ],
            )?;
            tx.commit()?;
        }
        "issue" => {
            db.execute(
                "UPDATE sources SET issue='Check permission' WHERE uri=?",
                [s(&r["uri"])],
            )?;
        }
        "remove" => {
            let tx = db.unchecked_transaction()?;
            tx.execute("DELETE FROM sources WHERE uri=?", [arg])?;
            tx.execute("DELETE FROM seen WHERE src=?", [arg])?;
            tx.execute(
                "UPDATE jobs SET state='Cancelled',session='' WHERE src=? AND completed=0",
                [arg],
            )?;
            tx.commit()?;
        }
        "mapping" => {
            let map = s(&r["map"]);
            if map.is_empty() || CATS.contains(&map) {
                db.execute(
                    "UPDATE sources SET mapping=? WHERE uri=?",
                    params![map, arg],
                )?;
            }
        }
        "pauseAll" => put(db, "paused", "1")?,
        "confirm" => {
            let any: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM sources WHERE enabled=1)",
                [],
                |r| r.get(0),
            )?;
            put(db, "ready", "1")?;
            put(db, "auto", if any { "1" } else { "0" })?;
        }
        "toggle" => {
            if ![
                "auto",
                "wifi",
                "background",
                "charging",
                "saver",
                "novideo",
                "quiet",
                "opaque",
                "motion",
                "haptic",
                "memory",
                "complete",
                "failure",
                "warning",
                "reconnect",
                "summary",
                "paused",
                "alpha",
                "grid",
            ]
            .contains(&arg)
                && !arg.starts_with("off")
            {
                return Err("Unknown setting".into());
            }
            if arg == "auto" && !flag(db, "auto")? && sources_empty(db)? {
                return Ok(json!({"go":"sources"}));
            }
            put(db, arg, if flag(db, arg)? { "0" } else { "1" })?;
            if arg == "auto" || arg.starts_with("off") || arg == "novideo" {
                db.execute(
                    "UPDATE jobs SET state='Queued' WHERE state='Source paused' AND src!='manual'",
                    [],
                )?;
            }
        }
        "cycle" => match arg {
            "wall" => cycle(db, arg, &["Misty Mountains", "Graphite", "Midnight"])?,
            "glass" => cycle(db, arg, &["Dark", "Light", "Balanced"])?,
            "tempo" => cycle(db, arg, &["Quick", "Gentle", "Standard"])?,

            "limit" => cycle(db, arg, &["100", "500", "2048", "0"])?,
            "battery" => cycle(db, arg, &["0", "10", "15", "20", "30", "50"])?,
            "fallback" => cycle(db, arg, &CATS)?,
            _ => return Err("Unknown setting".into()),
        },
        "custom" => put(db, "wall", "Custom")?,
        "copy" | "share" | "open" => return Ok(json!({"url":copy(db,arg)?})),
        "multi" => {
            let mut links = vec![];
            if let Some(ids) = r["selected"].as_array() {
                for id in ids.iter().take(120) {
                    let name: String = db.query_row(
                        "SELECT name FROM jobs WHERE remote=? AND completed>0",
                        [s(id)],
                        |q| q.get(0),
                    )?;
                    links.push(format!("{name} — {}", copy(db, s(id))?));
                }
            }
            return Ok(json!({"url":links.join("\n")}));
        }
        "favorite" => {
            db.execute("UPDATE folder SET favorite=1-favorite WHERE id=?", [arg])?;
        }
        "again" => {
            db.execute("INSERT INTO jobs(src,uri,name,mime,size,mtime,day,category,force,due) SELECT 'manual',uri,name,mime,size,mtime,day,category,1,0 FROM jobs WHERE id=? AND completed>0",[arg])?;
        }
        "pause" | "resume" | "cancel" => {
            let state = match op {
                "pause" => "Paused",
                "cancel" => "Cancelled",
                _ => "Queued",
            };
            db.execute("UPDATE jobs SET state=?1,due=0,attempts=0,session=CASE WHEN ?1='Cancelled' THEN '' ELSE session END WHERE id=?2 AND completed=0",params![state,arg])?;
        }
        "retry" => {
            db.execute("UPDATE jobs SET state='Queued',due=0,attempts=0 WHERE completed=0 AND state NOT IN ('Cancelled','Paused','Duplicate skipped','Hashing','Uploading','Waiting for file completion')",[])?;
        }
        "clear" => {
            db.execute("UPDATE jobs SET hidden=1 WHERE completed>0", [])?;
        }
        "calendar" => return Ok(json!({"go":format!("folder:{}",queue::date(s(&r["date"]))?)})),
        "summary" => {
            let today = s(&r["today"]);
            if get(db, "lastSummary")? == today {
                return Ok(json!({}));
            }
            let (count,total):(i64,i64)=db.query_row("SELECT count(*),coalesce(sum(size),0) FROM jobs WHERE completed>=? AND completed>0",[n(&r["start"])],|row|Ok((row.get(0)?,row.get(1)?)))?;
            if count > 0 {
                put(db, "lastSummary", today)?;
                return Ok(json!({"text":format!("Today · {count} uploaded · {}",size(total))}));
            }
            return Ok(json!({}));
        }
        "diagnostics" => {
            let (all, done): (i64, i64) = db.query_row(
                "SELECT count(*),count(nullif(completed,0)) FROM jobs",
                [],
                |q| Ok((q.get(0)?, q.get(1)?)),
            )?;
            return Ok(
                json!({"text":format!("Marzuki Cloud 0.1.0-alpha.1\nQueue records {all}\nVerified uploads {done}")}),
            );
        }
        _ => return Err("Action unavailable".into()),
    }
    Ok(json!({}))
}
fn sources_empty(db: &Db) -> R<bool> {
    Ok(db.query_row(
        "SELECT NOT EXISTS(SELECT 1 FROM sources WHERE enabled=1)",
        [],
        |r| r.get(0),
    )?)
}
