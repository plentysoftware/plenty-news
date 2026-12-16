"""The Screens check's made-up person for Plenty News (made-up data only): the Open source bundle from Add a feed
(crates/news/data/bundles.json, public feeds) in its own folder, as adding the bundle keeps it. Printed as the seed
that crates/logic/examples/screens_seed.rs writes the way the app keeps it (tools/screens_seed.sh puts it on the
emulator); the stories come from the feeds on the emulator."""
import hashlib, json, os, time
from urllib.parse import urlsplit
here = os.path.dirname(os.path.abspath(__file__))
now = int(time.time() * 1000)
ME = "seedme"
def feed_key(url):
    # news::story::feed_key: lower-case scheme and host, no www., no trailing /, no #...; 12 bytes of SHA-256
    u = urlsplit(url.strip())
    host = (u.hostname or "").lower()
    host = host[4:] if host.startswith("www.") else host
    same = f"{u.scheme.lower()}://{host}{u.path.rstrip('/')}" + (f"?{u.query}" if u.query else "")
    return hashlib.sha256(same.encode()).hexdigest()[:24]
with open(os.path.join(here, "..", "crates", "news", "data", "bundles.json")) as f:
    bundle = next(b for b in json.load(f)["bundles"] if b["key"] == "open-source")
folder = f"{ME}.folder.s1"
records = [{"collection": "news", "id": folder,
            "data": dict(kind="folder", name=bundle["name"], icon=bundle.get("icon", ""), colour="", order=0)}]
for i, fd in enumerate(bundle["feeds"]):
    records.append({"collection": "news", "id": f"{ME}.feed.{feed_key(fd['url'])}",
                    "data": dict(kind="feed", url=fd["url"], name=fd["name"], folder=folder, order=i, added=now)})
state = {"welcomed": False, "me": ME, "shared": {
    "plenty_theme_mode": 3, "plenty_screenshots_asked": True, "plenty_secure_screen": False}}
print(json.dumps({"files": {"news-app.json": state}, "records": records}))
