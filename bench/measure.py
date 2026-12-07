#!/usr/bin/env python3
"""The same Chirper three ways, measured: Laravel Rust + Topcoat, Laravel Rust + Inertia + React,
and Laravel Go + Templ + Svelte islands.

    python3 measure.py builds    # clean release builds + incremental dev rebuilds (slow, rotating order)
    python3 measure.py sizes     # binary, assets, node_modules, SSR bundle
    python3 measure.py runtime   # RAM and throughput (Topcoat, Inertia CSR, Inertia SSR) + JS sent to the browser
    python3 measure.py loc       # lines of code written per app

Results go to results/<step>.json. Run on AC power; the Mac throttles, so builds rotate
order and cool down between runs.
"""

import gzip, json, os, re, shutil, signal, subprocess, sys, tempfile, threading, time, urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
RESULTS = HERE / "results"
TOPCOAT = HERE.parent
INERTIA = HERE.parent / "inertia"
GO = HERE.parent / "go-templ"
GO_ENV = {"SERVER_PORT": "8080", "SERVER_HOST": "127.0.0.1", "APP_URL": "http://localhost:8080",
          "DATABASE_URL": "sqlite:storage/database.sqlite"}
FEED = {"topcoat": "Laravel now speaks Rust.", "inertia_csr": "Laravel now speaks Rust.",
        "inertia_ssr": "Laravel now speaks Rust.", "go": "Laravel now speaks Go."}
COOLDOWN = 60

# Same session driver for all (Laravel's default). The Inertia starter would use the database.
COMMON_ENV = {"APP_ENV": "production", "APP_DEBUG": "false", "LOG_LEVEL": "warn", "SESSION_DRIVER": "cookie"}


def run(cmd, cwd, env=None):
    start = time.monotonic()
    subprocess.run(cmd, cwd=cwd, env={**os.environ, **(env or {})}, check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return round(time.monotonic() - start, 2)


def save(name, data):
    RESULTS.mkdir(exist_ok=True)
    (RESULTS / f"{name}.json").write_text(json.dumps(data, indent=2))
    print(json.dumps(data, indent=2))


# --- builds -----------------------------------------------------------------------------------

def clean_build(app):
    # A throwaway target and build dir for each run: the Inertia starter's .cargo/config.toml
    # shares one build dir across all Laravel Rust projects, so deleting target/ isn't clean.
    with tempfile.TemporaryDirectory() as tmp:
        env = {"CARGO_TARGET_DIR": f"{tmp}/target", "CARGO_BUILD_BUILD_DIR": f"{tmp}/build"}
        if app == "topcoat":
            cargo = run(["cargo", "build", "--release"], TOPCOAT, env)
            assets = run(["topcoat", "asset", "bundle", "--release"], TOPCOAT, env)
            return {"cargo": cargo, "frontend": assets, "total": round(cargo + assets, 2)}
        if app == "go":
            # A throwaway Go build cache; downloaded modules stay, like cargo's registry.
            shutil.rmtree(GO / "public/build", ignore_errors=True)
            templ = run(["go", "tool", "templ", "generate", "--path", "resources/pages"], GO, {"GOCACHE": f"{tmp}/gocache"})
            go = run(["go", "build", "-o", "chirper-go", "."], GO, {"GOCACHE": f"{tmp}/gocache"})
            vite = run(["npx", "vp", "build"], GO)
            return {"go": round(templ + go, 2), "frontend": vite, "total": round(templ + go + vite, 2)}
        shutil.rmtree(INERTIA / "public/build", ignore_errors=True)
        cargo = run(["cargo", "build", "--release"], INERTIA, env)
        vite = run(["npm", "run", "build"], INERTIA)
        return {"cargo": cargo, "frontend": vite, "total": round(cargo + vite, 2)}


def page_edit(app, n):
    """Change the page's subtitle, as a developer would, and rebuild in dev mode."""
    path = {"topcoat": TOPCOAT / "src/web/mod.rs", "inertia": INERTIA / "resources/js/pages/Chirps.tsx",
            "go": GO / "resources/pages/chirps.templ"}[app]
    original = path.read_text()
    path.write_text(original.replace("frontend", f"frontend {n}", 1))
    try:
        if app == "topcoat":
            # What `topcoat dev` does on a save: rebuild the binary (browser code is compiled with it).
            return run(["cargo", "build"], TOPCOAT)
        if app == "go":
            # What the starter's dev watcher does on a save: regenerate Templ, rebuild the binary.
            return round(run(["go", "tool", "templ", "generate", "--path", "resources/pages"], GO)
                         + run(["go", "build", "-o", "chirper-go", "."], GO), 2)
        # Vite's dev server hot-reloads without a build; a production build is the slowest case.
        return run(["npm", "run", "build"], INERTIA)
    finally:
        path.write_text(original)


def builds():
    order = ["topcoat", "inertia", "go", "go", "inertia", "topcoat"]
    clean = {"topcoat": [], "inertia": [], "go": []}
    for app in order:
        print(f"clean release build: {app}", flush=True)
        clean[app].append(clean_build(app))
        time.sleep(COOLDOWN)
    # Warm the dev builds once, then time page edits.
    run(["cargo", "build"], TOPCOAT)
    run(["go", "build", "-o", "chirper-go", "."], GO)
    edits = {"topcoat": [], "inertia": [], "go": []}
    for i, app in enumerate(["topcoat", "inertia", "go"] * 3):
        print(f"page edit: {app}", flush=True)
        edits[app].append(page_edit(app, i))
        time.sleep(15)
    run(["cargo", "build"], TOPCOAT)  # back to the unedited page
    run(["go", "tool", "templ", "generate", "--path", "resources/pages"], GO)
    run(["go", "build", "-o", "chirper-go", "."], GO)
    save("builds", {"clean_release": clean, "page_edit_rebuild_s": edits})


# --- sizes ------------------------------------------------------------------------------------

def du(path):
    out = subprocess.run(["du", "-sk", str(path)], capture_output=True, text=True).stdout
    return int(out.split()[0]) * 1024 if out else 0


def stripped_size(binary):
    with tempfile.TemporaryDirectory() as tmp:
        copy = Path(tmp) / "bin"
        shutil.copy(binary, copy)
        subprocess.run(["strip", str(copy)], check=True)
        return copy.stat().st_size


def sizes():
    if not (INERTIA / "bootstrap/ssr").exists():
        run(["npm", "run", "build:ssr"], INERTIA)
    node = shutil.which("node")
    tb, ib = TOPCOAT / "target/release/laravel-topcoat", INERTIA / "target/release/chirper-inertia"
    save("sizes", {
        "topcoat": {
            "binary": tb.stat().st_size, "binary_stripped": stripped_size(tb),
            "assets": du(TOPCOAT / "target/release/assets"),
        },
        "inertia": {
            "binary": ib.stat().st_size, "binary_stripped": stripped_size(ib),
            "public_build": du(INERTIA / "public/build"),
            "ssr_bundle": du(INERTIA / "bootstrap/ssr"),
            "node_modules": du(INERTIA / "node_modules"),
            "node_binary": Path(os.path.realpath(node)).stat().st_size,
            "node_version": subprocess.run([node, "--version"], capture_output=True, text=True).stdout.strip(),
        },
        "go": {
            "binary": (GO / "chirper-go").stat().st_size, "binary_stripped": stripped_size(GO / "chirper-go"),
            "public_build": du(GO / "public/build"),
            "node_modules": du(GO / "node_modules"),
        },
    })


# --- runtime ----------------------------------------------------------------------------------

def rss(pid):
    out = subprocess.run(["ps", "-o", "rss=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
    return int(out) * 1024 if out else 0


def wait_up(url, timeout=60):
    end = time.time() + timeout
    while time.time() < end:
        try:
            with urllib.request.urlopen(url, timeout=2) as r:
                if r.status == 200:
                    return
        except Exception:
            time.sleep(0.2)
    raise RuntimeError(f"{url} did not come up")


def fetch(url):
    with urllib.request.urlopen(url, timeout=10) as r:
        return r.read()


def js_sent(base, html):
    """Every script and stylesheet the page loads, raw and gzipped."""
    text = html.decode()
    urls = set(re.findall(r'<script[^>]+src="([^"]+)"', text))
    urls |= set(re.findall(r'<link[^>]+rel="modulepreload"[^>]+href="([^"]+)"', text))
    urls |= set(re.findall(r'<link[^>]+href="([^"]+)"[^>]+rel="modulepreload"', text))
    css = set(re.findall(r'<link[^>]+rel="stylesheet"[^>]+href="([^"]+)"', text))
    inline = "".join(re.findall(r"<script(?![^>]*\bsrc=)(?![^>]*application/json)[^>]*>(.*?)</script>", text, re.S))
    files = {}
    for u in sorted(urls):
        body = fetch(u if u.startswith("http") else base + u)
        files[u] = {"raw": len(body), "gzip": len(gzip.compress(body, 9))}
    css_raw = sum(len(fetch(u if u.startswith("http") else base + u)) for u in css)
    raw = sum(f["raw"] for f in files.values()) + len(inline.encode())
    gz = sum(f["gzip"] for f in files.values()) + (len(gzip.compress(inline.encode(), 9)) if inline else 0)
    return {"files": files, "inline_js": len(inline.encode()), "js_raw": raw, "js_gzip": gz,
            "external_css_raw": css_raw, "html": len(html)}


K6 = """
import http from 'k6/http';
import { check } from 'k6';
export const options = { vus: 50, duration: '20s' };
export default function () {
  const r = http.get(__ENV.URL);
  check(r, { ok: (r) => r.status === 200 && r.body.includes(__ENV.FEED) });
}
"""


def load(url, pids, feed):
    peak = {p: 0 for p in pids}
    stop = threading.Event()

    def sample():
        while not stop.is_set():
            for p in pids:
                peak[p] = max(peak[p], rss(p))
            time.sleep(0.1)

    t = threading.Thread(target=sample)
    t.start()
    with tempfile.TemporaryDirectory() as tmp:
        script, summary = Path(tmp) / "load.js", Path(tmp) / "summary.json"
        script.write_text(K6)
        subprocess.run(["k6", "run", "--quiet", "--summary-export", str(summary), "-e", f"URL={url}", "-e", f"FEED={feed}", str(script)],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        data = json.loads(summary.read_text())
    stop.set()
    t.join()
    m = data["metrics"]
    return {
        "req_per_s": round(m["http_reqs"]["rate"], 1),
        "p50_ms": round(m["http_req_duration"]["med"], 2),
        "p95_ms": round(m["http_req_duration"]["p(95)"], 2),
        "checks_passed": m["checks"]["passes"], "checks_failed": m["checks"]["fails"],
        "peak_rss": peak,
    }


def start(cmd, cwd, env):
    return subprocess.Popen(cmd, cwd=cwd, env={**os.environ, **COMMON_ENV, **env},
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)


def stop(proc):
    os.killpg(proc.pid, signal.SIGTERM)
    proc.wait(timeout=10)


def measure_config(name, base, procs):
    server = procs[0]
    wait_up(base + "/")
    time.sleep(2)
    idle = {n: rss(p.pid) for n, p in zip(["app", "ssr"], procs)}
    html = fetch(base + "/")
    first_html_has_feed = (FEED[name] + "</p>").encode() in html
    sent = js_sent(base, html)
    for _ in range(200):
        fetch(base + "/")
    warm = {n: rss(p.pid) for n, p in zip(["app", "ssr"], procs)}
    result = load(base + "/", [p.pid for p in procs], FEED[name])
    result["peak_rss"] = {n: result["peak_rss"][p.pid] for n, p in zip(["app", "ssr"], procs)}
    return {"idle_rss": idle, "warm_rss": warm, "load": result,
            "feed_in_first_html": first_html_has_feed, "browser": sent}


def runtime():
    out = {}
    tb = str(TOPCOAT / "target/release/laravel-topcoat")
    ib = str(INERTIA / "target/release/chirper-inertia")

    p = start([tb], TOPCOAT, {"PORT": "3000", "HOST": "127.0.0.1"})
    try:
        out["topcoat"] = measure_config("topcoat", "http://localhost:3000", [p])
    finally:
        stop(p)
    time.sleep(COOLDOWN)

    p = start([ib], INERTIA, {"INERTIA_SSR": "false"})
    try:
        out["inertia_csr"] = measure_config("inertia_csr", "http://localhost:8000", [p])
    finally:
        stop(p)
    time.sleep(COOLDOWN)

    ssr = start(["node", "bootstrap/ssr/app.js"], INERTIA, {"NODE_ENV": "production"})
    time.sleep(2)
    p = start([ib], INERTIA, {"INERTIA_SSR": "true"})
    try:
        out["inertia_ssr"] = measure_config("inertia_ssr", "http://localhost:8000", [p, ssr])
    finally:
        stop(p)
        stop(ssr)
    time.sleep(COOLDOWN)

    # Back to the seeded feed, so every app serves the same two chirps.
    run(["go", "run", ".", "migrate:fresh", "--seed"], GO, GO_ENV)
    p = start([str(GO / "chirper-go"), "serve"], GO, GO_ENV)
    try:
        out["go"] = measure_config("go", "http://localhost:8080", [p])
    finally:
        stop(p)
    save("runtime", out)


# --- lines of code ----------------------------------------------------------------------------

def count(paths):
    total, per = 0, {}
    for p in paths:
        n = sum(1 for line in p.read_text().splitlines() if line.strip())
        per[str(p.relative_to(HERE.parent))] = n
        total += n
    return total, per


def loc():
    # Only what each app needs for the Chirper itself (the Inertia starter's queue, cache,
    # console and config files are left out).
    topcoat = [*TOPCOAT.glob("src/**/*.rs"), TOPCOAT / "src/web/style.css",
               *TOPCOAT.glob("database/migrations/*.rs")]
    inertia_rust = [INERTIA / p for p in [
        "src/app.rs", "src/main.rs", "src/lib.rs", "src/routes/web.rs", "src/http/mod.rs",
        "src/http/handlers/mod.rs", "src/http/handlers/chirps.rs", "src/http/handlers/session.rs",
        "src/http/middleware/mod.rs", "src/http/middleware/handle_inertia_requests.rs",
        "src/models/mod.rs", "src/models/user.rs", "src/models/chirp.rs",
        "database/migrations/0001_01_01_000000_create_users_table.rs",
        "database/migrations/0001_01_01_000003_create_chirps_table.rs", "database/seeders/mod.rs"]]
    inertia_front = [INERTIA / p for p in [
        "resources/js/app.tsx", "resources/js/pages/Chirps.tsx", "resources/js/pages/Error.tsx",
        "resources/views/app.html", "resources/css/app.css", "vite.config.ts", "package.json", "tsconfig.json"]]
    go = [GO / p for p in [
        "main.go", "bootstrap/app.go", "routes/web.go", "handlers/chirps/chirps.go", "handlers/sessions/sessions.go",
        "models/user.go", "models/chirp.go", "database/migrations/migrations.go",
        "database/migrations/0001_01_01_000000_create_users_table.go",
        "database/migrations/0001_01_01_000003_create_chirps_table.go", "database/seeders/seeders.go",
        "resources/pages/chirps.templ", "resources/pages/props.go",
        "resources/js/islands.ts", "resources/js/islands/Composer.svelte", "resources/css/app.css",
        "vite.config.ts", "package.json", "tsconfig.json"]]
    t, tp = count(topcoat)
    r, rp = count(inertia_rust)
    f, fp = count(inertia_front)
    g, gp = count(go)
    langs = {"topcoat": ["Rust", "CSS"], "inertia": ["Rust", "TypeScript/TSX", "HTML template", "CSS", "JSON/config"],
             "go": ["Go", "Templ", "TypeScript", "Svelte", "CSS", "JSON/config"]}
    save("loc", {"topcoat": {"total": t, "files": tp},
                 "inertia": {"total": r + f, "rust": r, "frontend_and_config": f, "files": {**rp, **fp}},
                 "go": {"total": g, "files": gp},
                 "languages": langs})


if __name__ == "__main__":
    {"builds": builds, "sizes": sizes, "runtime": runtime, "loc": loc}[sys.argv[1]]()
