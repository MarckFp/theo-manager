//! Browser tests for the built web app (`dx build --release --platform web`).
//!
//! - [`serve`] serves the build on `127.0.0.1` like GitHub Pages does (unknown paths get
//!   `index.html`, so the app's routes open directly).
//! - [`Browser`] starts headless Chrome (or Edge) and drives it through the DevTools protocol:
//!   open a page, run JavaScript, wait for a condition, click and type like a user.
//!
//! Tests are in `tests/browser.rs`; see `README.md` for how to run them.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tungstenite::WebSocket;

/// The build to test (`…/target/dx/theo-manager/release/web/public`), from `THEO_E2E_DIST`.
/// A relative path is taken from the repository root.
pub fn dist() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var_os("THEO_E2E_DIST")?);
    let p = if p.is_relative() { Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(p) } else { p };
    p.join("index.html").is_file().then_some(p)
}

// ---------------------------------------------------------------------------------------------
// Static server
// ---------------------------------------------------------------------------------------------

/// Serves `dir` on a free port of 127.0.0.1 until the test process ends. Returns the base URL.
pub fn serve(dir: &Path) -> Result<String, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    let root = dir.to_path_buf();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let root = root.clone();
            std::thread::spawn(move || {
                let _ = answer(stream, &root);
            });
        }
    });
    Ok(format!("http://{addr}"))
}

fn answer(mut stream: TcpStream, root: &Path) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    // The rest of the headers are not needed.
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line == "\r\n" {
            break;
        }
    }
    let path = request.split_whitespace().nth(1).unwrap_or("/").split(['?', '#']).next().unwrap_or("/");
    let clean: PathBuf = path.split('/').filter(|s| !s.is_empty() && *s != "..").collect();
    let mut file = root.join(&clean);
    if !file.is_file() {
        file = root.join("index.html");
    }
    let body = std::fs::read(&file)?;
    let mime = match file.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript",
        "wasm" => "application/wasm",
        "css" => "text/css",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "json" | "webmanifest" => "application/json",
        _ => "application/octet-stream",
    };
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())?;
    stream.write_all(&body)
}

// ---------------------------------------------------------------------------------------------
// Browser
// ---------------------------------------------------------------------------------------------

/// A headless browser with one page, driven over the DevTools protocol. Closed when dropped.
pub struct Browser {
    child: Child,
    profile: PathBuf,
    ws: WebSocket<TcpStream>,
    next_id: u64,
    /// JavaScript errors the page threw (uncaught) and panics, collected while waiting for answers.
    pub errors: Vec<String>,
    /// Requests that failed (cancelled map images, blocked addresses…): for diagnostics only.
    pub network_errors: Vec<String>,
    /// Service worker registrations seen (after `ServiceWorker.enable`): id and scope.
    pub sw_registrations: Vec<(String, String)>,
}

/// The browser to run: `THEO_E2E_CHROME`, else Chrome, Chromium or Edge where they usually are.
fn browser_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("THEO_E2E_CHROME") {
        return Some(PathBuf::from(p));
    }
    let mut candidates: Vec<PathBuf> = ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser"]
        .iter()
        .filter_map(|name| std::env::var_os("PATH").and_then(|paths| std::env::split_paths(&paths).map(|d| d.join(name)).find(|p| p.is_file())))
        .collect();
    for var in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            candidates.push(Path::new(&base).join("Google/Chrome/Application/chrome.exe"));
            candidates.push(Path::new(&base).join("Microsoft/Edge/Application/msedge.exe"));
        }
    }
    candidates.push(PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"));
    candidates.into_iter().find(|p| p.is_file())
}

/// Progress on stderr when `THEO_E2E_VERBOSE` is set (shown with `cargo test -- --nocapture`).
fn trace(what: &str) {
    if std::env::var_os("THEO_E2E_VERBOSE").is_some() {
        eprintln!("[e2e] {what}");
    }
}

/// A minimal HTTP GET to the browser's DevTools endpoint.
fn http_get(port: u16, path: &str) -> Result<String, String> {
    let mut s = TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
    write!(s, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n").map_err(|e| e.to_string())?;
    // The browser keeps the connection open: read the headers, then exactly Content-Length.
    let mut reader = BufReader::new(s);
    let mut length = 0usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).map_err(|e| e.to_string())? == 0 || line == "\r\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    String::from_utf8(body).map_err(|e| e.to_string())
}

impl Browser {
    /// Starts a fresh browser (its own empty profile) with the UI language `lang` ("en-US",
    /// "es-ES"…), 1280×900.
    pub fn launch(lang: &str) -> Result<Browser, String> {
        let exe = browser_path().ok_or("No Chrome, Chromium or Edge found: set THEO_E2E_CHROME.")?;
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let profile = std::env::temp_dir().join(format!("theo-e2e-{}-{n}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&profile).map_err(|e| e.to_string())?;
        let child = Command::new(&exe)
            .args([
                "--headless=new",
                "--disable-gpu",
                "--no-first-run",
                "--no-default-browser-check",
                "--no-sandbox",
                "--disable-dev-shm-usage",
                "--force-prefers-reduced-motion",
                "--window-size=1280,900",
                "--remote-debugging-port=0",
                &format!("--lang={lang}"),
                &format!("--user-data-dir={}", profile.display()),
                "about:blank",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("{}: {e}", exe.display()))?;
        // The browser writes its port to DevToolsActivePort in the profile.
        let port_file = profile.join("DevToolsActivePort");
        let start = Instant::now();
        let port = loop {
            if let Some(port) = std::fs::read_to_string(&port_file).ok().and_then(|t| t.lines().next().and_then(|l| l.trim().parse::<u16>().ok())) {
                break port;
            }
            if start.elapsed() > Duration::from_secs(30) {
                return Err("The browser did not start.".into());
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        trace(&format!("browser {} on port {port}", exe.display()));
        let targets: Value = serde_json::from_str(&http_get(port, "/json/list")?).map_err(|e| e.to_string())?;
        let ws_url = targets
            .as_array()
            .and_then(|list| list.iter().find(|t| t["type"] == "page"))
            .and_then(|t| t["webSocketDebuggerUrl"].as_str())
            .ok_or("The browser has no page.")?
            .to_string();
        let stream = TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
        stream.set_read_timeout(Some(Duration::from_secs(60))).map_err(|e| e.to_string())?;
        let (ws, _) = tungstenite::client(ws_url.as_str(), stream).map_err(|e| e.to_string())?;
        trace("connected to the page");
        let mut b = Browser { child, profile, ws, next_id: 0, errors: Vec::new(), network_errors: Vec::new(), sw_registrations: Vec::new() };
        b.call("Runtime.enable", json!({}))?;
        b.call("Page.enable", json!({}))?;
        b.call("Network.enable", json!({}))?;
        // Every form submission, and whether the app stopped the browser's own (it must).
        b.call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": "window.__submits = []; document.addEventListener('submit', e => setTimeout(() => window.__submits.push(e.defaultPrevented ? 'prevented' : 'NOT PREVENTED')), true);" }),
        )?;
        Ok(b)
    }

    /// Sends a DevTools command and returns its result.
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        if method != "Runtime.evaluate" {
            trace(method);
        }
        self.next_id += 1;
        let id = self.next_id;
        let msg = json!({ "id": id, "method": method, "params": params }).to_string();
        self.ws.send(tungstenite::Message::text(msg)).map_err(|e| e.to_string())?;
        loop {
            let text = match self.ws.read().map_err(|e| format!("{method}: {e}"))? {
                tungstenite::Message::Text(t) => t.to_string(),
                _ => continue,
            };
            let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            if v["method"] == "Runtime.consoleAPICalled" && v["params"]["type"] == "error" {
                let text = v["params"]["args"][0]["value"].as_str().unwrap_or("").to_string();
                if text.contains("stopped") || text.contains("panicked") {
                    self.errors.push(text);
                }
            }
            if v["method"] == "Runtime.exceptionThrown" {
                let d = &v["params"]["exceptionDetails"];
                self.errors.push(d["exception"]["description"].as_str().or(d["text"].as_str()).unwrap_or("error").to_string());
            }
            if std::env::var_os("THEO_E2E_VERBOSE").is_some() && v["method"].is_string() {
                let p = &v["params"];
                let what = p["request"]["url"].as_str().or(p["response"]["url"].as_str()).or(p["url"].as_str()).or(p["frame"]["url"].as_str()).unwrap_or("");
                let extra = format!("{} {} {}", p["request"]["method"].as_str().unwrap_or(""), p["errorText"].as_str().unwrap_or(""), p["canceled"]);
                trace(&format!("{} {} {}", v["method"], what.chars().take(80).collect::<String>(), extra));
            }
            if v["method"] == "ServiceWorker.workerRegistrationUpdated" {
                for r in v["params"]["registrations"].as_array().into_iter().flatten() {
                    let id = r["registrationId"].as_str().unwrap_or_default().to_string();
                    if !id.is_empty() && !self.sw_registrations.iter().any(|(x, _)| *x == id) {
                        self.sw_registrations.push((id, r["scopeURL"].as_str().unwrap_or_default().to_string()));
                    }
                }
            }
            if v["method"] == "Network.loadingFailed" && v["params"]["type"] != "Ping" {
                let p = &v["params"];
                self.network_errors.push(format!("request failed: {} {}", p["errorText"].as_str().unwrap_or(""), p["blockedReason"].as_str().unwrap_or("")));
            }
            if v["id"] == id {
                if let Some(e) = v.get("error") {
                    return Err(format!("{method}: {e}"));
                }
                return Ok(v["result"].clone());
            }
        }
    }

    /// Runs JavaScript in the page (promises are awaited) and returns its value.
    pub fn eval(&mut self, js: &str) -> Result<Value, String> {
        let r = self.call("Runtime.evaluate", json!({ "expression": js, "awaitPromise": true, "returnByValue": true }))?;
        if let Some(d) = r.get("exceptionDetails") {
            return Err(format!("{js}: {}", d["exception"]["description"].as_str().unwrap_or("error")));
        }
        Ok(r["result"]["value"].clone())
    }

    /// Opens `url` (a full page load).
    pub fn open(&mut self, url: &str) -> Result<(), String> {
        self.call("Page.navigate", json!({ "url": url })).map(|_| ())
    }

    /// Waits until `js` is true, for at most `secs` seconds.
    pub fn wait(&mut self, js: &str, secs: u64) -> Result<(), String> {
        trace(&format!("wait for {js}"));
        let start = Instant::now();
        loop {
            if self.eval(js).ok().and_then(|v| v.as_bool()) == Some(true) {
                return Ok(());
            }
            if start.elapsed() > Duration::from_secs(secs) {
                let at = self.eval("location.pathname").unwrap_or_default();
                let alert = self.eval("(document.querySelector('[role=alert]') || {}).innerText || ''").unwrap_or_default();
                // A direct request from the page shows whether a server it uses answers.
                let probe = match std::env::var("THEO_E2E_PROBE") {
                    Ok(url) => self.eval(&format!("fetch({url:?}).then(r => 'HTTP ' + r.status).catch(e => String(e))")).unwrap_or_default().to_string(),
                    Err(_) => String::new(),
                };
                let submits = self.eval("JSON.stringify(window.__submits || [])").unwrap_or_default();
                return Err(format!(
                    "timed out waiting for {js} (at {at}, alert {alert}, page errors {:?}, failed requests {:?}, form submissions {submits}{})",
                    self.errors,
                    self.network_errors,
                    if probe.is_empty() { String::new() } else { format!(", probe {probe}") }
                ));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// Goes to an app route without reloading (as a link in the app does).
    pub fn go(&mut self, path: &str) -> Result<(), String> {
        self.eval(&format!("history.pushState({{}}, '', {path:?}); window.dispatchEvent(new PopStateEvent('popstate')); true"))?;
        std::thread::sleep(Duration::from_millis(800));
        Ok(())
    }

    /// Clicks the first button whose text starts with `text`.
    pub fn click(&mut self, text: &str) -> Result<(), String> {
        let js = format!(
            "(() => {{ const b = [...document.querySelectorAll('button, [role=radio], label')].find(e => e.innerText.trim().startsWith({text:?})); if (!b) return false; b.click(); return true; }})()"
        );
        match self.eval(&js)?.as_bool() {
            Some(true) => {
                std::thread::sleep(Duration::from_millis(400));
                Ok(())
            }
            _ => Err(format!("no button {text:?}")),
        }
    }

    /// Types `value` into the `n`-th element matching `selector` (an input), as a user would.
    pub fn type_into(&mut self, selector: &str, n: usize, value: &str) -> Result<(), String> {
        let js = format!(
            "(() => {{ const i = document.querySelectorAll({selector:?})[{n}]; if (!i) return false; Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, {value:?}); i.dispatchEvent(new Event('input', {{ bubbles: true }})); return true; }})()"
        );
        match self.eval(&js)?.as_bool() {
            Some(true) => Ok(()),
            _ => Err(format!("no input {selector} #{n}")),
        }
    }

    /// Chooses `value` in the first select that has an option with value `has_option`.
    pub fn choose(&mut self, has_option: &str, value: &str) -> Result<(), String> {
        let js = format!(
            "(() => {{ const s = [...document.querySelectorAll('select')].find(s => [...s.options].some(o => o.value === {has_option:?})); if (!s) return false; s.value = {value:?}; s.dispatchEvent(new Event('change', {{ bubbles: true }})); return true; }})()"
        );
        match self.eval(&js)?.as_bool() {
            Some(true) => {
                std::thread::sleep(Duration::from_millis(400));
                Ok(())
            }
            _ => Err(format!("no select with {has_option:?}")),
        }
    }

    /// Submits the form on the page (its submit button).
    pub fn submit(&mut self) -> Result<(), String> {
        self.eval("(() => { const b = document.querySelector('form button[type=submit]'); if (b) b.click(); return !!b; })()")?;
        std::thread::sleep(Duration::from_millis(600));
        Ok(())
    }

    /// Shows the page at `width`×`height` CSS pixels (a tablet or a phone, for example).
    pub fn size(&mut self, width: u32, height: u32) -> Result<(), String> {
        self.call("Emulation.setDeviceMetricsOverride", json!({ "width": width, "height": height, "deviceScaleFactor": 1, "mobile": false }))?;
        std::thread::sleep(Duration::from_millis(500));
        Ok(())
    }

    /// Like [`Browser::size`], as a phone (touch, mobile layout).
    pub fn size_phone(&mut self, width: u32, height: u32) -> Result<(), String> {
        self.call("Emulation.setDeviceMetricsOverride", json!({ "width": width, "height": height, "deviceScaleFactor": 1, "mobile": true }))?;
        std::thread::sleep(Duration::from_millis(500));
        Ok(())
    }

    /// Drags with the mouse from the middle of the first element matching `selector`, by
    /// (`dx`, `dy`) pixels, in small steps (pointer events, like a user).
    pub fn drag(&mut self, selector: &str, dx: f64, dy: f64) -> Result<(), String> {
        let js = format!("(() => {{ const r = document.querySelector({selector:?}).getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }})()");
        let at = self.eval(&js)?;
        let (x, y) = (at[0].as_f64().unwrap_or(0.0), at[1].as_f64().unwrap_or(0.0));
        self.call("Input.dispatchMouseEvent", json!({ "type": "mousePressed", "x": x, "y": y, "button": "left", "buttons": 1, "clickCount": 1 }))?;
        std::thread::sleep(Duration::from_millis(300));
        for i in 1..=10 {
            let f = f64::from(i) / 10.0;
            self.call("Input.dispatchMouseEvent", json!({ "type": "mouseMoved", "x": x + dx * f, "y": y + dy * f, "button": "left", "buttons": 1 }))?;
            std::thread::sleep(Duration::from_millis(40));
        }
        self.call("Input.dispatchMouseEvent", json!({ "type": "mouseReleased", "x": x + dx, "y": y + dy, "button": "left", "buttons": 0, "clickCount": 1 }))?;
        std::thread::sleep(Duration::from_millis(500));
        Ok(())
    }

    /// Like [`Browser::drag`], but quick, as a hurried user: press, two moves and release, without
    /// pauses (the page gets no time to measure anything in between).
    pub fn quick_drag(&mut self, selector: &str, dx: f64, dy: f64) -> Result<(), String> {
        let js = format!("(() => {{ const r = document.querySelector({selector:?}).getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }})()");
        let at = self.eval(&js)?;
        let (x, y) = (at[0].as_f64().unwrap_or(0.0), at[1].as_f64().unwrap_or(0.0));
        self.call("Input.dispatchMouseEvent", json!({ "type": "mousePressed", "x": x, "y": y, "button": "left", "buttons": 1, "clickCount": 1 }))?;
        for f in [0.5, 1.0] {
            self.call("Input.dispatchMouseEvent", json!({ "type": "mouseMoved", "x": x + dx * f, "y": y + dy * f, "button": "left", "buttons": 1 }))?;
        }
        self.call("Input.dispatchMouseEvent", json!({ "type": "mouseReleased", "x": x + dx, "y": y + dy, "button": "left", "buttons": 0, "clickCount": 1 }))?;
        std::thread::sleep(Duration::from_millis(500));
        Ok(())
    }

    /// Saves what the page shows as a PNG.
    pub fn screenshot(&mut self, path: &Path) -> Result<(), String> {
        let r = self.call("Page.captureScreenshot", json!({ "format": "png" }))?;
        let data = base64_decode(r["data"].as_str().unwrap_or_default()).ok_or("The screenshot could not be read.")?;
        std::fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Moves the mouse to the middle of the first element matching `selector` (hover).
    pub fn hover(&mut self, selector: &str) -> Result<(), String> {
        let js = format!("(() => {{ const r = document.querySelector({selector:?}).getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }})()");
        let at = self.eval(&js)?;
        let (x, y) = (at[0].as_f64().unwrap_or(0.0), at[1].as_f64().unwrap_or(0.0));
        self.call("Input.dispatchMouseEvent", json!({ "type": "mouseMoved", "x": x, "y": y }))?;
        std::thread::sleep(Duration::from_millis(400));
        Ok(())
    }

    /// The page title (`h1` of the main area, or of the page).
    pub fn heading(&mut self) -> String {
        self.eval("(document.querySelector('main h1') || document.querySelector('h1') || {}).innerText || ''")
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default()
    }

    /// Text ids shown instead of a text (a text missing in every language), e.g.
    /// `users-title`.
    pub fn raw_ids(&mut self) -> Vec<String> {
        let js = r"(document.body.innerText.match(/\b(common|dates|ui|action|account|settings|users|people|meetings|reports|service|territories|month|weekday)-[a-z0-9]+(-[a-z0-9]+)+\b/g) || [])";
        self.eval(js).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().filter_map(|v| v.as_str().map(str::to_string)).collect()
    }

    /// The dashboard's widgets, by title, in order.
    pub fn widgets(&mut self) -> Vec<String> {
        let js = "[...document.querySelectorAll('[data-span]')].map(w => w.innerText.split('\\n')[0].trim())";
        self.eval(js).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().filter_map(|v| v.as_str().map(str::to_string)).collect()
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.ws.close(None);
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.profile);
    }
}

/// Standard base64 (the DevTools protocol sends images this way).
fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let clean: Vec<u8> = text.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=').collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks(4) {
        let mut n = 0u32;
        for (i, c) in chunk.iter().enumerate() {
            n |= value(*c)? << (18 - 6 * i);
        }
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..chunk.len().saturating_sub(1)]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_decodes() {
        assert_eq!(super::base64_decode("aGVsbG8gd29ybGQ="), Some(b"hello world".to_vec()));
        assert_eq!(super::base64_decode("YQ=="), Some(b"a".to_vec()));
    }
}
