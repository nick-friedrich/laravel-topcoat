#!/usr/bin/env python3
"""The same Chirper on Laravel Rust with htmx and with Datastar, measured.

    python3 hypermedia.py wire      # JavaScript sent, bytes per chirp posted, bytes per live update
    python3 hypermedia.py loc       # lines written per app (templates, handlers, browser code)
    python3 hypermedia.py fanout    # N browsers watching the feed: RAM, and how fast a chirp reaches all

Release builds (`cargo build --release` in htmx/ and datastar/), production mode, cookie sessions.
Results go to results/hypermedia-<step>.json.
"""

import asyncio, gzip, http.cookiejar, json, os, re, resource, signal, subprocess, sys, time, urllib.parse, urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
APPS = {"htmx": (ROOT / "htmx", 8001), "datastar": (ROOT / "datastar", 8002)}
ENV = {"APP_ENV": "production", "APP_DEBUG": "false", "LOG_LEVEL": "warn", "SESSION_DRIVER": "cookie",
       "SERVER_HOST": "127.0.0.1", "SERVER_MAX_CONNECTIONS": "0"}
HEADER = {"htmx": ("HX-Request", "true"), "datastar": ("Datastar-Request", "true")}


def save(name, data):
    (HERE / "results").mkdir(exist_ok=True)
    (HERE / "results" / f"hypermedia-{name}.json").write_text(json.dumps(data, indent=2))
    print(json.dumps(data, indent=2))


class Server:
    """One app's release binary on a freshly seeded database."""

    def __init__(self, app):
        self.app, (self.dir, self.port) = app, APPS[app]
        self.env = {**os.environ, **ENV, "SERVER_PORT": str(self.port), "APP_URL": f"http://localhost:{self.port}"}
        self.base = f"http://localhost:{self.port}"

    def __enter__(self):
        binary = self.dir / f"target/release/chirper-{self.app}"
        subprocess.run([binary, "migrate:fresh", "--seed", "--force"], cwd=self.dir, env=self.env, check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.proc = subprocess.Popen([binary, "serve"], cwd=self.dir, env=self.env,
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(100):
            try:
                urllib.request.urlopen(self.base + "/up", timeout=1)
                break
            except OSError:
                time.sleep(0.1)
        return self

    def __exit__(self, *_):
        self.proc.send_signal(signal.SIGTERM)
        self.proc.wait(timeout=30)

    def rss_mb(self):
        return round(int(subprocess.check_output(["ps", "-o", "rss=", "-p", str(self.proc.pid)])) / 1024, 1)


class Browser:
    """A cookie jar that logs in and posts forms with the page's CSRF token."""

    def __init__(self, base):
        self.base, self.jar = base, http.cookiejar.CookieJar()
        self.http = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(self.jar))

    def get(self, path="/"):
        return self.http.open(self.base + path).read().decode()

    def token(self):
        return re.search(r'name="_token" value="([^"]+)"', self.get()).group(1)

    def post(self, path, fields, headers=()):
        body = urllib.parse.urlencode({"_token": self.token(), **fields}).encode()
        req = urllib.request.Request(self.base + path, data=body, headers=dict(headers))
        with self.http.open(req) as res:
            return res.read()

    def login(self, email="ferris@example.com"):
        self.post("/login", {"email": email, "password": "password"})
        return self


def js_sent(base, page):
    """Every script the page loads, minified and gzipped (-9), in KB."""
    total = gz = 0
    files = {}
    for src in re.findall(r'<script[^>]+src="([^"]+)"', page):
        data = urllib.request.urlopen(base + src).read()
        files[src] = round(len(data) / 1000, 1)
        total, gz = total + len(data), gz + len(gzip.compress(data, 9))
    return {"files": files, "kb": round(total / 1000, 1), "gzip_kb": round(gz / 1000, 1)}


async def read_event(reader):
    """Reads one server-sent event (up to the blank line); comments are keep-alives."""
    lines = []
    while True:
        line = (await reader.readline()).decode()
        if not line:
            raise ConnectionError("stream closed")
        if line in ("\n", "\r\n"):
            if lines:
                return "".join(lines)
            continue
        if not line.startswith(":"):
            lines.append(line)


async def open_feed(port):
    reader, writer = await asyncio.open_connection("127.0.0.1", port)
    writer.write(f"GET /feed HTTP/1.0\r\nHost: localhost:{port}\r\nAccept: text/event-stream\r\n\r\n".encode())
    await writer.drain()
    while (await reader.readline()) not in (b"\r\n", b""):
        pass  # response headers
    return reader, writer


def wire():
    out = {}
    for app in APPS:
        with Server(app) as s:
            guest = urllib.request.urlopen(s.base + "/").read().decode()
            b = Browser(s.base).login()
            page = b.get()

            async def one_push():
                reader, writer = await open_feed(s.port)
                await asyncio.sleep(0.2)
                response = await asyncio.to_thread(b.post, "/chirps", {"text": "Hello from the wire test"}, [HEADER[app]])
                event = await asyncio.wait_for(read_event(reader), 5)
                writer.close()
                return response, event

            response, event = asyncio.run(one_push())
            out[app] = {
                "js_guest": js_sent(s.base, guest),
                "js_logged_in": js_sent(s.base, page),
                "page_html_kb": round(len(page.encode()) / 1000, 1),
                "post_response_bytes": len(response),
                "post_response": response.decode()[:300],
                "push_event_bytes": len(event.encode()),
                "push_event": event,
            }
    save("wire", out)


def count(path):
    """Non-blank lines that aren't only a comment."""
    n = 0
    for line in path.read_text().splitlines():
        s = line.strip()
        if s and not s.startswith(("//", "{#", "#", "/*", "*")):
            n += 1
    return n


def loc():
    out = {}
    for app, (d, _) in APPS.items():
        files = sorted([*d.glob("resources/views/**/*.html"), d / "src/http/handlers/chirps.rs", d / "src/models/chirp.rs",
                        d / "src/routes/web.rs"])
        per = {str(f.relative_to(d)): count(f) for f in files}
        out[app] = {"files": per, "total": sum(per.values()), "own_js_files": len(list((d / "public").glob("**/app*.js")))}
    save("loc", out)


async def fanout_one(s, n):
    readers = []
    for i in range(0, n, 200):  # open in batches so the listen backlog keeps up
        readers += await asyncio.gather(*(open_feed(s.port) for _ in range(min(200, n - i))))
    await asyncio.sleep(2)
    rss_connected = max(s.rss_mb() for _ in range(3) if not time.sleep(0.5))
    b = Browser(s.base).login()
    t0 = time.monotonic()
    post = asyncio.create_task(asyncio.to_thread(b.post, "/chirps", {"text": f"Hello, {n} browsers"}, [HEADER[s.app]]))

    async def wait(reader):
        await asyncio.wait_for(read_event(reader), 30)
        return time.monotonic() - t0

    times = sorted(await asyncio.gather(*(wait(r) for r, _ in readers)))
    await post
    rss_after = s.rss_mb()
    for _, w in readers:
        w.close()
    return {"browsers": n, "rss_connected_mb": rss_connected, "rss_after_push_mb": rss_after,
            "all_received_ms": round(times[-1] * 1000, 1), "median_ms": round(times[len(times) // 2] * 1000, 1)}


def fanout():
    soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
    resource.setrlimit(resource.RLIMIT_NOFILE, (min(hard, 65536), hard))
    sizes = [int(x) for x in sys.argv[2:]] or [1, 1000, 5000]
    path = HERE / "results/hypermedia-fanout.json"
    out = json.loads(path.read_text()) if path.exists() else {}
    for app in os.environ.get("ONLY", " ".join(APPS)).split():
        out[app] = []
        for n in [n for n in sizes for _ in range(3)]:  # three runs each: RSS on macOS is noisy
            with Server(app) as s:
                time.sleep(1)
                idle = s.rss_mb()
                r = asyncio.run(fanout_one(s, n))
                out[app].append({"rss_idle_mb": idle, **r})
                print(app, out[app][-1], flush=True)
                time.sleep(35)  # let the client ports in TIME_WAIT free up
    save("fanout", out)


if __name__ == "__main__":
    {"wire": wire, "loc": loc, "fanout": fanout}[sys.argv[1]]()
