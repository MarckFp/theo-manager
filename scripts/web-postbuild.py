#!/usr/bin/env python3
"""Finishes the web build for static hosting (GitHub Pages).

Usage: python3 scripts/web-postbuild.py <public-dir> [--base /theo-manager/] [--version 1.2.3]
                                        [--icons theo-app/icons/gen]

1. Writes the service worker (sw.js): it keeps the app's files so it opens offline, and shows
   the timer's notification and the reminders. With --icons it also makes the web app
   installable (a PWA): copies the icons, writes manifest.webmanifest and adds the manifest and
   the touch icon to index.html.
2. Copies index.html to 404.html, so deep links (/app/users/all/3) load the app on GitHub Pages,
   and, with --routes, to <route>/index.html for every route without parameters (/app/,
   /app/users/all/â€¦), so those answer 200 instead of 404.
3. Writes a source map for each JavaScript file that has none. The JavaScript is generated
   glue code (wasm-bindgen) with no other source, so the map points each line at itself and
   embeds the file. Browsers and Lighthouse then have a source map for every first-party script.

4. Adds to index.html the app icon (else browsers ask for /favicon.ico at the site's root, a 404)
   and a preload of the WebAssembly, so it downloads while the JavaScript loads.

--routes is theo-app/src/main.rs: its #[route]/#[nest] attributes give the routes.
--base is the path the site is served under (GitHub Pages: /<repository>/); it must start and end
with "/". --version names the service worker's cache, so a new release replaces the old files.
"""

import argparse
import base64
import hashlib
import json
import re
import shutil
import sys
from pathlib import Path


def identity_map(name: str, text: str) -> str:
    lines = text.count("\n") + 1
    # First line: column 0 of source 0, line 0. Each next line: one line further ("AACA").
    mappings = ";".join(["AAAA"] + ["AACA"] * (lines - 1))
    return json.dumps(
        {"version": 3, "file": name, "sources": [name], "sourcesContent": [text], "names": [], "mappings": mappings}
    )


# The icons the PWA needs, from the files scripts/icons.sh generates (Tauri CLI layout).
ICONS = {
    "icon-192.png": "android/mipmap-xxxhdpi/ic_launcher.png",  # 192 px
    "icon-512.png": "icon.png",  # 512 px
    "icon-maskable.png": "ios/AppIcon-512@2x.png",  # 1024 px, no transparent corners
    "apple-touch-icon.png": "ios/AppIcon-60x60@3x.png",  # 180 px, no transparent corners
}

SERVICE_WORKER = """// Theo Manager service worker, written by scripts/web-postbuild.py. It keeps the app's files so
// the installed app opens without a connection. Each release has its own cache.
const CACHE = "theo-manager-%(version)s";
const BASE = "%(base)s";
const FILES = %(files)s;

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(FILES)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((k) => k.startsWith("theo-manager-") && k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

// The ministry timer's notification (theo-app/src/timer.rs): a button goes to the open app,
// which changes the timer and the notification; without an open app, a page that does it.
// The notification itself opens the app.
self.addEventListener("notificationclick", (event) => {
  if (event.notification.tag !== "theo-timer") return;
  const action = event.action;
  event.waitUntil(
    self.clients.matchAll({ type: "window", includeUncontrolled: true }).then((list) => {
      const client = list.find((c) => c.url.startsWith(self.location.origin + BASE));
      if (!action) {
        event.notification.close();
        return client ? client.focus() : self.clients.openWindow(BASE + "app");
      }
      if (client) {
        client.postMessage({ theoTimer: action });
        return action === "log" ? client.focus() : undefined;
      }
      return self.clients.openWindow(BASE + "app/me/ministry/timer/" + action);
    })
  );
});

// Reminders of assignments (theo-app/src/reminders.rs): the app leaves the list in Cache Storage;
// when the browser wakes this worker (periodic background sync, installed app), it shows the due
// ones it has not shown yet, as the app does. A reminder opens My assignments.
async function theoReminders() {
  const cache = await caches.open("theo-reminders");
  const stored = await cache.match("/__theo-reminders");
  if (!stored) return;
  const data = await stored.json();
  const plan = data.entries || [];
  const shown = new Set(data.shown || []);
  const now = Date.now();
  for (const e of plan) {
    const at = new Date(e.at).getTime(), until = new Date(e.until).getTime();
    if (at <= now && now < until && now - at < 12 * 3600 * 1000 && !shown.has(e.id)) {
      shown.add(e.id);
      await self.registration.showNotification(e.title, { tag: "theo-reminder-" + e.id, body: e.body, timestamp: at });
    }
  }
  await cache.put("/__theo-reminders", new Response(JSON.stringify({ entries: plan, shown: [...shown] })));
}

self.addEventListener("periodicsync", (event) => {
  if (event.tag === "theo-reminders") event.waitUntil(theoReminders());
});

self.addEventListener("notificationclick", (event) => {
  if (!event.notification.tag.startsWith("theo-reminder-")) return;
  event.notification.close();
  event.waitUntil(
    self.clients.matchAll({ type: "window", includeUncontrolled: true }).then((list) => {
      const client = list.find((c) => c.url.startsWith(self.location.origin + BASE));
      return client ? client.focus() : self.clients.openWindow(BASE + "app/me/assignments");
    })
  );
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET" || !request.url.startsWith(self.location.origin + BASE)) return;
  if (request.mode === "navigate") {
    // The app is one page: from the network when online (fresh after a release), else the kept one.
    event.respondWith(fetch(request).catch(() => caches.match(BASE + "index.html")));
    return;
  }
  // Everything else: the kept file first; files fetched later are kept too.
  event.respondWith(
    caches.match(request).then(
      (hit) =>
        hit ||
        fetch(request).then((response) => {
          if (response.ok) {
            const copy = response.clone();
            caches.open(CACHE).then((cache) => cache.put(request, copy));
          }
          return response;
        })
    )
    // No connection and not kept: a clean "offline" answer instead of an uncaught
    // "Failed to fetch" in the worker.
    .catch(() => new Response("", { status: 503, statusText: "Offline" }))
  );
});
"""


def static_routes(main_rs: Path) -> list[str]:
    """The routes without parameters, from the Routable enum's attributes (nests included)."""
    nest: list[str] = []
    out = []
    for line in main_rs.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if m := re.match(r'#\[nest\("([^"]*)"\)\]', line):
            nest.append(m.group(1))
        elif line.startswith("#[end_nest]") and nest:
            nest.pop()
        elif m := re.match(r'#\[route\("([^"]*)"\)\]', line):
            path = ("".join(nest) + m.group(1)).rstrip("/")
            if path and ":" not in path:
                out.append(path.strip("/"))
    return out


def finish_head(public: Path, base: str, icon: Path | None) -> None:
    index = public / "index.html"
    html = index.read_text(encoding="utf-8")
    head = ""
    if icon is not None and "rel=\"icon\"" not in html:
        (public / "icons").mkdir(exist_ok=True)
        shutil.copyfile(icon, public / "icons" / "icon.svg")
        head += f'<link rel="icon" type="image/svg+xml" href="{base}icons/icon.svg">'
    # The JavaScript fetches the WebAssembly by this address (wasm-bindgen: fetch, CORS mode).
    wasm = sorted(public.glob("assets/*.wasm"), key=lambda f: f.stat().st_mtime)
    if wasm and "as=\"fetch\"" not in html:
        name = wasm[-1].name
        js = "".join(f.read_text(encoding="utf-8", errors="replace") for f in public.glob("assets/*.js"))
        m = re.search(r'"([^"]*' + re.escape(name) + ')"', js)
        if m:
            head += f'<link rel="preload" as="fetch" type="application/wasm" href="{m.group(1)}" crossorigin>'
    if head:
        index.write_text(html.replace("</head>", head + "</head>", 1), encoding="utf-8")


def make_pwa(public: Path, base: str, version: str, icons: Path) -> None:
    out = public / "icons"
    out.mkdir(exist_ok=True)
    for name, source in ICONS.items():
        src = icons / source
        if not src.is_file():
            sys.exit(f"missing icon {src}: run scripts/icons.sh first")
        shutil.copyfile(src, out / name)

    manifest = {
        "id": base,
        "name": "Theo Manager",
        "short_name": "Theo Manager",
        "description": "Organise a congregation: private and end-to-end encrypted, works offline.",
        "lang": "en",
        "start_url": base,
        "scope": base,
        "display": "standalone",
        "background_color": "#0f0f12",
        "theme_color": "#3756d6",
        "icons": [
            {"src": base + "icons/icon-192.png", "sizes": "192x192", "type": "image/png", "purpose": "any"},
            {"src": base + "icons/icon-512.png", "sizes": "512x512", "type": "image/png", "purpose": "any"},
            {"src": base + "icons/icon-maskable.png", "sizes": "1024x1024", "type": "image/png", "purpose": "maskable"},
        ],
    }
    # Long-press shortcuts of the installed app: log today's ministry, start the timer.
    manifest["shortcuts"] = [
        {"name": "Log today's ministry", "short_name": "Log today", "url": base + "app/me/ministry/today",
         "icons": [{"src": base + "icons/icon-192.png", "sizes": "192x192", "type": "image/png"}]},
        {"name": "Start the ministry timer", "short_name": "Timer", "url": base + "app/me/ministry/timer",
         "icons": [{"src": base + "icons/icon-192.png", "sizes": "192x192", "type": "image/png"}]},
    ]
    # Screenshots for the install dialog (theo-app/icons/screenshots, made from the demo by the
    # ignored browser test `pwa_screenshots`): wide-*.png for computers, narrow-*.png for phones.
    shots = icons.parent / "screenshots"
    if shots.is_dir():
        manifest["screenshots"] = []
        for f in sorted(shots.glob("*.png")):
            shutil.copyfile(f, out / f"screenshot-{f.name}")
            wide = f.name.startswith("wide")
            manifest["screenshots"].append({
                "src": base + f"icons/screenshot-{f.name}",
                "sizes": "1280x800" if wide else "412x892",
                "type": "image/png",
                "form_factor": "wide" if wide else "narrow",
                "label": f.stem.split("-", 1)[-1].replace("-", " ").capitalize(),
            })
    (public / "manifest.webmanifest").write_text(json.dumps(manifest, indent=2), encoding="utf-8")

    head = (
        f'<link rel="manifest" href="{base}manifest.webmanifest">'
        f'<link rel="apple-touch-icon" href="{base}icons/apple-touch-icon.png">'
        '<meta name="mobile-web-app-capable" content="yes">'
        '<meta name="apple-mobile-web-app-capable" content="yes">'
        '<meta name="apple-mobile-web-app-title" content="Theo Manager">'
    )
    index = public / "index.html"
    html = index.read_text(encoding="utf-8")
    if "manifest.webmanifest" not in html:
        html = html.replace("</head>", head + "</head>", 1)
        index.write_text(html, encoding="utf-8")
    print("pwa: manifest and icons")


def make_service_worker(public: Path, base: str, version: str) -> None:
    """The service worker (offline files, the timer notification, reminders), also without the
    PWA icons (CI's browser tests use it)."""
    # Keep every file of the app (not source maps, not 404.html which is the same as index.html).
    files = [base, base + "index.html"]
    for f in sorted(public.rglob("*")):
        if f.is_file() and f.suffix != ".map" and f.name not in ("404.html", "sw.js", "index.html"):
            files.append(base + f.relative_to(public).as_posix())
    sw = SERVICE_WORKER % {"version": version, "base": base, "files": json.dumps(files, indent=2)}
    (public / "sw.js").write_text(sw, encoding="utf-8")
    register = (
        '<script>if("serviceWorker" in navigator){addEventListener("load",function(){'
        f'navigator.serviceWorker.register("{base}sw.js",{{scope:"{base}"}})'
        "})}</script>"
    )
    index = public / "index.html"
    html = index.read_text(encoding="utf-8")
    if "serviceWorker.register" not in html:
        html = html.replace("</head>", register + "</head>", 1)
        index.write_text(html, encoding="utf-8")
    print(f"service worker: {len(files)} files kept")


def plain_http_cloud() -> str:
    """The build's Cloud server when it is plain http (a local test server, as in CI): the
    policy allows https everywhere, so only such an address must be added. Empty otherwise."""
    import os

    url = os.environ.get("THEO_CLOUD_URL", "").strip()
    url = re.sub(r"^ws://", "http://", url)
    m = re.match(r"^(http://[^/]+)", url)
    return f" {m.group(1)}" if m else ""


def add_csp(public: Path) -> None:
    """The Content-Security-Policy (R-331), as a meta tag (static hosting has no headers).
    Scripts come only from the app itself: its files, and the inline scripts of index.html by
    their hash. `wasm-unsafe-eval` runs the WebAssembly; `unsafe-eval` is for Dioxus'
    `document::eval` (the app's own fixed scripts). Images and connections may go to any HTTPS
    host: map tiles, the jw.org publications and the Cloud server of the build."""
    index = public / "index.html"
    html = index.read_text(encoding="utf-8")
    if "Content-Security-Policy" in html:
        return
    hashes = []
    for m in re.finditer(r"<script(?![^>]*src=)[^>]*>(.*?)</script>", html, re.S):
        digest = base64.b64encode(hashlib.sha256(m.group(1).encode("utf-8")).digest()).decode()
        hashes.append(f"'sha256-{digest}'")
    policy = "; ".join(
        [
            "default-src 'self'",
            "script-src 'self' 'wasm-unsafe-eval' 'unsafe-eval' " + " ".join(hashes),
            "style-src 'self' 'unsafe-inline'",
            "img-src 'self' data: blob: https:",
            "font-src 'self' data:",
            "connect-src 'self' blob: data: https: wss:" + plain_http_cloud(),
            # Announcement PDFs are shown by the browser's viewer from a blob: URL.
            "frame-src 'self' blob:",
            "worker-src 'self'",
            "manifest-src 'self'",
            "object-src 'none'",
            "base-uri 'self'",
            "form-action 'self'",
        ]
    )
    meta = f'<meta http-equiv="Content-Security-Policy" content="{policy}">'
    # First in <head>: the policy covers everything after it.
    html = re.sub(r"(<head[^>]*>)", lambda m: m.group(1) + meta, html, count=1)
    index.write_text(html, encoding="utf-8")
    print(f"content security policy: {len(hashes)} inline script(s) allowed by hash")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("public", type=Path)
    parser.add_argument("--base", default="/")
    parser.add_argument("--version", default="dev")
    parser.add_argument("--icons", type=Path)
    parser.add_argument("--routes", type=Path)
    args = parser.parse_args()
    public = args.public
    base = args.base if args.base.endswith("/") else args.base + "/"
    if not base.startswith("/"):
        base = "/" + base
    index = public / "index.html"
    if not index.is_file():
        print(f"no index.html in {public}")
        return 1

    for js in sorted(public.rglob("*.js")):
        text = js.read_text(encoding="utf-8")
        if "sourceMappingURL=" in text:
            continue
        map_name = js.name + ".map"
        (js.parent / map_name).write_text(identity_map(js.name, text), encoding="utf-8")
        js.write_text(text.rstrip("\n") + f"\n//# sourceMappingURL={map_name}\n", encoding="utf-8")
        print(f"source map: {js.relative_to(public)}")

    icon = args.icons.parent / "icon.svg" if args.icons else None
    finish_head(public, base, icon if icon is not None and icon.is_file() else None)
    if args.icons:
        make_pwa(public, base, args.version, args.icons)
    make_service_worker(public, base, args.version)
    add_csp(public)
    shutil.copyfile(index, public / "404.html")
    # Written after the service worker's list: they are the same page (navigations use index.html).
    if args.routes:
        routes = static_routes(args.routes)
        for route in routes:
            (public / route).mkdir(parents=True, exist_ok=True)
            shutil.copyfile(index, public / route / "index.html")
        print(f"routes: index.html for {len(routes)} pages")
    return 0


if __name__ == "__main__":
    sys.exit(main())
