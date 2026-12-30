"""Run ONLY on a fresh, single-use emulator in CI. Never log in to a real account."""
from pathlib import Path
import datetime
import hashlib
import json
import os
import re
import sqlite3
import subprocess
import time
import xml.etree.ElementTree as ET

app = "win.marzuki.cloud"
out = Path("captures")
out.mkdir(exist_ok=True)


def adb(*args, data=None):
    return subprocess.check_output(["adb", *map(str, args)], input=data, timeout=35)


def shell(*args):
    return adb("shell", *args).decode().strip()


def snap(name):
    time.sleep(1.15)
    (out / (name + ".png")).write_bytes(adb("exec-out", "screencap", "-p"))


def tap(x, y, long):
    if long:
        shell("input", "swipe", x, y, x, y, 680)
    else:
        shell("input", "tap", x, y)


controls = {}
replay = False


def ui():
    for attempt in range(5):
        shell("uiautomator", "dump", "/sdcard/window.xml")
        root = ET.fromstring(adb("exec-out", "cat", "/sdcard/window.xml"))
        # A cold Pixel Launcher can time out while a hosted AVD finishes booting.
        if not any(n.get("text", "").startswith("Pixel Launcher isn") for n in root.iter("node")):
            return root
        for node in root.iter("node"):
            if node.get("text") == "Close app":
                x, y, r, b = map(int, re.findall(r"\d+", node.get("bounds")))
                tap((x+r)//2, (y+b)//2, False)
                time.sleep(2)
                break
    raise RuntimeError("Launcher has not settled")


def hit(label, long=False):
    if replay:
        time.sleep(1.85)
        return tap(*controls[label], long)
    for attempt in range(3):
        time.sleep(0.55)
        root = ui()
        for n in root.iter("node"):
            if label in (n.get("text"), n.get("content-desc")):
                x1, y1, x2, y2 = map(int, re.findall(r"\d+", n.get("bounds")))
                x, y = (x1+x2)//2, (y1+y2)//2
                controls[label] = x, y
                print(label, x, y, flush=True)
                tap(x, y, long)
                return
    snap("unexpected")
    print([n.get("text") or n.get("content-desc") for n in root.iter("node")], flush=True)
    raise RuntimeError("Missing control: " + label)


def seed():
    # Synthetic history, never a simulated transfer. No bearer token or real URL.
    today = datetime.date.fromisoformat(shell("date", "+%F"))
    day = today.strftime("Marzuki Cloud/%Y/%B/%d %B")
    with sqlite3.connect("fixture.sqlite") as db:
        db.executescript(Path("src/schema.sql").read_text())
        profile = {"user": {"displayName": "Field demo", "emailAddress": "demo@example.invalid"},
                   "storageQuota": {"usage": "2348810240", "limit": "6442450944"}}
        db.executemany("INSERT OR REPLACE INTO kv VALUES (?,?)",
                       [("ready", "1"), ("grid", "1"), ("background", "0"),
                        ("profile", json.dumps(profile))])
        def folder(path, key, parent):
            db.execute("INSERT INTO folder(path,id,parent,link,created) VALUES(?,?,?,?,?)",
                       (path,key,parent,"https://example.invalid/"+key,str(today)))
        folder(day, "day", "month")
        for category in ["Camera","Screenshots","Documents","Videos","WhatsApp","Downloads"]:
            folder(day + "/" + category, category, "day")
        for index, name in enumerate(["West roof.jpg", "String 04.jpg", "Cable route.jpg",
                                      "East roof.jpg", "Survey notes.pdf", "Roof layout.dwg"]):
            key = "example" + str(index)
            photo = index < 4
            db.execute("""INSERT INTO jobs(uri,day,category,name,size,mime,state,remote,completed,link)
                          VALUES(?,?,?,?,?,?,'Completed',?,?,?)""",
                       ("content://example.invalid/"+key, day, "Camera" if photo else "Documents",
                        name, 1270123+index*394806, "image/jpeg" if photo else "application/octet-stream",
                        key, int(time.time())-3200-index*180, "https://example.invalid/"+key))
    identity = "emulator"
    db_name = hashlib.sha256(identity.encode()).hexdigest() + ".sqlite"
    prefs = b'<map><string name="account">emulator</string><boolean name="ready" value="true"/></map>'
    shell("run-as",app,"mkdir","-p","no_backup","shared_prefs")
    for path, payload in [("no_backup/"+db_name, Path("fixture.sqlite").read_bytes()),
                          ("shared_prefs/active.xml", prefs)]:
        Path("payload.bin").write_bytes(payload)
        adb("push", "payload.bin", "/data/local/tmp/payload.bin")
        shell(f"cat /data/local/tmp/payload.bin | run-as {app} sh -c 'cat > {path}'")
        assert int(shell("run-as",app,"stat","-c","%s",path)) == len(payload)


def launch():
    stats = shell("am","start","-W","-n",app+"/.Main")
    print(stats, flush=True)
    time.sleep(2.6)


def tour(recording=False):
    launch()
    if not recording:
        snap("02-home")
        (out/"foreground.txt").write_text(shell("dumpsys","meminfo",app))
    hit("Today")
    if not recording:
        snap("03-day")
        hit("Details")
        snap("06-sharing")
        shell("input","keyevent","BACK")
    hit("Camera")
    if not recording:
        snap("04-files")
    else:
        time.sleep(1.2)
    time.sleep(0.65)
    shell("input","keyevent","BACK")
    hit("Documents")
    if not recording:
        snap("09-documents")
    hit("Survey notes.pdf", long=True)
    time.sleep(1.1)
    hit("Clear")
    hit("Activity")
    if not recording:
        snap("05-activity")
    else:
        time.sleep(1.5)
    hit("Home")
    hit("Copy Today’s Folder Link")
    time.sleep(1.5)
    hit("Settings")
    if not recording:
        snap("07-settings")
    time.sleep(1.0)
    hit("Home")
    time.sleep(1.4)


if os.environ.get("GITHUB_ACTIONS") != "true" or shell("getprop","ro.kernel.qemu") != "1":
    raise SystemExit("Use a fresh GitHub Actions AVD")
if os.environ.get("SIGNED_TEST") == "true":
    # Release APK is not debuggable. Only exercise screens before consent.
    launch()
    ui()
    snap("01-welcome")
    hit("Google Cloud setup")
    snap("08-connect")
    assert any(n.get("text") == "Copy signing SHA-1" for n in ui().iter("node"))
    for i in range(5):
        shell("am", "force-stop", app)
        launch()
        shell("input", "keyevent", "BACK")
        time.sleep(1)
        launch()
    (out/"foreground.txt").write_text(shell("dumpsys", "meminfo", app))
    shell("input", "keyevent", "HOME")
    time.sleep(5)
    (out/"background.txt").write_text(shell("dumpsys", "meminfo", app))
    raise SystemExit(0)
if ".sqlite" in shell("run-as",app,"ls","-R","."):
    raise SystemExit("Expected a clean installation")
launch()
ui()
snap("01-welcome")
hit("Google Cloud setup")
snap("08-connect")
shell("am","force-stop",app)
seed()
tour()
shell("am","force-stop",app)
record = subprocess.Popen(["adb","shell","screenrecord","--bit-rate","6000000",
                           "--time-limit","55","/sdcard/demo.mp4"])
time.sleep(.6)
replay = True
tour(True)
shell("pkill","-2","screenrecord")
record.wait(timeout=60)
adb("pull","/sdcard/demo.mp4",out/"demo.mp4")
shell("input","keyevent","HOME")
time.sleep(5)
(out/"background.txt").write_text(shell("dumpsys","meminfo",app))
