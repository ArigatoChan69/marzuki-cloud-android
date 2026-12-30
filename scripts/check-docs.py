"""Validate tracked Markdown links, HTML images, diagrams and action pins offline."""
from pathlib import Path
import re
import subprocess
from urllib.parse import unquote, urlsplit
from xml.etree import ElementTree

root = Path(__file__).resolve().parents[1]
tracked = {root / p for p in subprocess.check_output(
    ["git", "ls-files", "-z"], cwd=root, text=True).split("\0") if p}
links = re.compile(r"""!?\[[^]]*\]\(([^)\s]+)\)|(?:href|src)=["']([^"']+)["']|^\[[^]]+\]:\s*(\S+)""", re.M)
bad = []
count = 0
for path in sorted(tracked):
    if path.suffix == ".svg":
        ElementTree.parse(path)
    if path.parent.name == "workflows":
        for ref in re.findall(r"uses:\s+(\S+)", path.read_text()):
            if not re.fullmatch(r"[\w./-]+@[a-f0-9]{40}", ref):
                bad.append(f"{path.name}: unpinned action {ref}")
    if path.suffix != ".md":
        continue
    body = re.sub(r"^```.*?^```", "", path.read_text(), flags=re.S | re.M)
    for match in links.finditer(body):
        link = next(value for value in match.groups() if value)
        url = urlsplit(link)
        if url.scheme == "https" and url.hostname:
            continue
        target = (path.parent / unquote(url.path)).resolve() if url.path else path
        count += 1
        if target not in tracked or not target.is_file():
            bad.append(f"{path.name}: missing {link}")
        elif url.fragment and target.suffix == ".md":
            headings = re.findall(r"^#+\s+(.*)", target.read_text(), re.M)
            ids = {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in headings}
            if unquote(url.fragment) not in ids:
                bad.append(f"{path.name}: missing heading {link}")
if bad:
    raise SystemExit("\n".join(bad))
print(f"Checked {count} local references, SVG markup and action pins.")
