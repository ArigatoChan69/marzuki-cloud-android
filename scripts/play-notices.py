"""Append the notices included by Google in each locked runtime AAR."""
import json
import os
import pathlib
import zipfile

root = pathlib.Path(__file__).resolve().parents[1]
cache = pathlib.Path(os.getenv("GRADLE_USER_HOME", pathlib.Path.home() / ".gradle"))
licenses = {}
for line in (root / "app/gradle.lockfile").read_text().splitlines():
    if not line.startswith("com.google.android.gms:") or "releaseRuntimeClasspath" not in line:
        continue
    group, package, version = line.split("=")[0].split(":")
    folder = cache / "caches/modules-2/files-2.1" / group / package / version
    aar, = folder.glob("*/*.aar")
    with zipfile.ZipFile(aar) as archive:
        body = archive.read("third_party_licenses.txt")
        for name, loc in json.loads(archive.read("third_party_licenses.json")).items():
            start = loc["start"]
            text = body[start:start + loc["length"]].decode().strip()
            licenses.setdefault(text, set()).add(name)
with (root / "app/src/main/assets/NOTICES.txt").open("a") as out:
    out.write("\nGoogle Play services dependency notices\n")
    for text, names in licenses.items():
        out.write("\n" + ", ".join(sorted(names)) + "\n" + text + "\n")
