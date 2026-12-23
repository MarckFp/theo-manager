//! The web app in a real browser. Skipped unless `THEO_E2E_DIST` points to a web build; the Cloud
//! test also needs `THEO_E2E_CLOUD=1`, a build made with `THEO_CLOUD_URL` and that server running
//! with the schema. See `README.md`.

use theo_e2e::{dist, serve, Browser};

/// The served build, or `None` (the test is skipped).
fn site() -> Option<Result<String, String>> {
    match dist() {
        Some(d) => Some(serve(&d)),
        None => {
            eprintln!("THEO_E2E_DIST is not set: skipped");
            None
        }
    }
}

/// Submits the form and waits for `done`. If the app says the server could not be reached, it
/// submits once more, as a user would: on some machines (seen on Windows with Edge and a local
/// SurrealDB in Docker) the browser now and then cancels a request (net::ERR_ABORTED) with no
/// navigation and no error in the page.
fn submit_until(b: &mut Browser, done: &str, secs: u64) -> Result<(), String> {
    b.submit()?;
    let unreachable = "(document.querySelector('[role=alert]') || {}).innerText?.includes('could not be reached') === true";
    let either = format!("({done}) || ({unreachable})");
    b.wait(&either, secs)?;
    if b.eval(done)?.as_bool() == Some(true) {
        return Ok(());
    }
    eprintln!("warning: the browser cancelled a request; submitting again");
    b.submit()?;
    b.wait(done, secs)
}

/// Signs in to the demo and opens its first congregation (password `demo`).
fn open_demo(b: &mut Browser, url: &str) -> Result<(), String> {
    b.open(&format!("{url}/login"))?;
    b.wait("!!document.querySelector('form button[type=submit]')", 90)?;
    // The demo button is the last button outside the form.
    b.eval("[...document.querySelectorAll('button')].filter(b => !b.closest('form')).pop().click(); true")?;
    b.wait("location.pathname.startsWith('/unlock') || location.pathname.startsWith('/app')", 30)?;
    if b.eval("location.pathname.startsWith('/unlock')")?.as_bool() == Some(true) {
        b.wait("!!document.querySelector('form input[type=password]')", 30)?;
        b.type_into("form input[type=password]", 0, "demo")?;
        b.submit()?;
    }
    b.wait("location.pathname.startsWith('/app')", 60)?;
    b.wait("document.querySelectorAll('[data-span]').length > 0", 30)
}

/// Every page of the demo opens, has a title, shows no text id instead of a text, and throws
/// no JavaScript error.
/// Elements a page should not have; each found one as "rule: element".
const LINT_JS: &str = r#"(() => {
  const out = [];
  const roleless = new Set(['DIV', 'SPAN', 'P', 'B', 'I', 'EM', 'STRONG', 'SMALL', 'LABEL', 'rect', 'path', 'circle', 'g', 'line', 'polyline', 'polygon', 'text']);
  for (const e of document.querySelectorAll('[aria-label], [aria-labelledby]')) {
    if (!e.hasAttribute('role') && roleless.has(e.tagName)) {
      out.push('aria-label without a role: <' + e.tagName.toLowerCase() + ' class="' + (e.getAttribute('class') || '').slice(0, 40) + '" aria-label="' + e.getAttribute('aria-label') + '">');
    }
  }
  for (const e of document.querySelectorAll('input, select, textarea')) {
    if (!e.id && !e.name) {
      out.push('form field without id or name: <' + e.tagName.toLowerCase() + ' type="' + (e.getAttribute('type') || '') + '" class="' + (e.getAttribute('class') || '').slice(0, 40) + '">');
    }
  }
  return [...new Set(out)];
})()"#;

#[test]
fn every_page_opens_with_its_texts() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    // index.html preloads the WebAssembly (scripts/web-postbuild.py): the app must use that
    // download, not fetch it a second time.
    let wasm = b.eval("performance.getEntriesByType('resource').filter(e => e.name.endsWith('.wasm')).length")?;
    if wasm.as_u64().unwrap_or(0) > 1 {
        return Err(format!("the WebAssembly was downloaded {wasm} times"));
    }
    let pages = [
        "/app",
        "/app/me",
        "/app/me/ministry",
        "/app/me/assignments",
        "/app/me/absences",
        "/app/settings",
        "/app/users/all",
        "/app/users/all/new",
        "/app/users/all/3",
        "/app/users/privileges",
        "/app/users/absences",
        "/app/users/permissions",
        "/app/users/moved-away",
        "/app/users/elderly-care",
        "/app/meetings/midweek",
        "/app/meetings/weekend",
        "/app/meetings/talks",
        "/app/meetings/outgoing",
        "/app/meetings/announcements",
        "/app/departments/audio-video",
        "/app/departments/attendants",
        "/app/departments/microphones",
        "/app/departments/cleaning",
        "/app/departments/maintenance",
        "/app/meetings/attendance",
        "/app/meetings/events",
        "/app/ministry/reports",
        "/app/ministry/witnessing",
        "/app/ministry/service-meetings",
        "/app/ministry/territories",
        "/app/ministry/territories/1",
        "/app/ministry/groups",
        "/app/departments/custom-tasks",
    ];
    let mut problems = Vec::new();
    for page in pages {
        b.go(page)?;
        let heading = b.heading();
        if heading.is_empty() || heading == "Page not found" {
            problems.push(format!("{page}: no page ({heading:?})"));
        }
        let ids = b.raw_ids();
        if !ids.is_empty() {
            problems.push(format!("{page}: texts missing: {ids:?}"));
        }        // Lighthouse "Elements use prohibited ARIA attributes": a name (aria-label) on an element
        // without a role (div, span, SVG shapes…). Chrome "A form field element should have an id
        // or name attribute": inputs, selects and text areas.
        let found = b.eval(LINT_JS)?;
        if let Some(list) = found.as_array().filter(|l| !l.is_empty()) {
            problems.push(format!("{page}: {list:?}"));
        }
    }
    if !b.errors.is_empty() {
        problems.push(format!("JavaScript errors: {:?}", b.errors));
    }
    if problems.is_empty() { Ok(()) } else { Err(problems.join("\n")) }
}

/// The user's own language wins over the congregation's: Spanish on every screen.
#[test]
fn the_users_language_is_used() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("es-ES")?;
    open_demo(&mut b, &url)?;
    b.go("/app/me")?;
    // The language select is the one with an empty "congregation default" option and German.
    b.eval("(() => { const s = [...document.querySelectorAll('select')].find(s => [...s.options].some(o => o.value === 'de') && [...s.options].some(o => o.value === '')); s.value = 'es'; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()")?;
    b.wait("document.documentElement.lang === 'es'", 10)?;
    b.go("/app/ministry/reports")?;
    let heading = b.heading();
    if heading != "Informes de predicación" {
        return Err(format!("the reports page says {heading:?}"));
    }
    let ids = b.raw_ids();
    if !ids.is_empty() {
        return Err(format!("texts missing: {ids:?}"));
    }
    // A weekday standing alone has a capital letter ("Jueves"; in a sentence it is "jueves").
    b.go("/app/settings")?;
    b.wait("document.body.innerText.includes('Jueves')", 10).map_err(|e| format!("no \"Jueves\" in the settings: {e}"))?;
    // The built-in assignment labels follow the language (the demo was made in Spanish).
    b.go("/app/me")?;
    b.eval("(() => { const s = [...document.querySelectorAll('select')].find(s => [...s.options].some(o => o.value === 'de') && [...s.options].some(o => o.value === '')); s.value = 'de'; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()")?;
    b.wait("document.documentElement.lang === 'de'", 10)?;
    b.go("/app/ministry/territories/settings")?;
    b.wait("document.body.innerText.includes('Gedächtnismahl-Aktion')", 10).map_err(|e| format!("built-in labels not in German: {e}"))?;
    // The built-in duties too (the demo's were made in Spanish: "Plataforma").
    b.go("/app/departments/audio-video")?;
    b.wait("document.body.innerText.includes('Bühne') && !document.body.innerText.includes('Plataforma')", 10).map_err(|e| format!("built-in duties not in German: {e}"))?;
    Ok(())
}

/// The app's version is shown on the landing and login pages, so a tester can tell which build
/// is running.
#[test]
fn the_app_version_is_shown() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    for path in ["/", "/login"] {
        b.open(&format!("{url}{path}"))?;
        b.wait(r"/Version \d+\.\d+\.\d+.* \((dev|[0-9a-f]{7})\)/.test(document.body.innerText)", 90).map_err(|e| format!("no version on {path}: {e}"))?;
    }
    Ok(())
}

/// A congregation on this device (no account) is stored in the browser, and a person can be
/// added to it.
#[test]
fn a_local_account_creates_a_congregation() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    b.open(&format!("{url}/signup"))?;
    b.wait("!!document.querySelector('form button[type=submit]')", 90)?;
    if b.eval("document.querySelectorAll('form input[type=password]').length")?.as_u64() != Some(0) {
        return Err("this device asks for a password before any congregation exists".into());
    }
    b.submit()?;
    b.wait("location.pathname.startsWith('/congregations/new')", 60)?;
    b.submit()?; // start: from zero
    // Details: congregation name, then your first and last name and gender.
    b.type_into("form input", 0, "Brookside")?;
    b.type_into("form input", 2, "Lena")?;
    b.type_into("form input", 3, "Local")?;
    b.choose("female", "female")?;
    b.submit()?; // to the meetings step
    b.submit()?; // to the storage step
    b.click("Local")?;
    b.submit()?; // to the security step: keep the generated passphrase, confirm it is saved
    b.eval("(() => { const i = [...document.querySelectorAll('form input[type=checkbox]')].pop(); if (i && !i.checked) i.click(); return true; })()")?;
    b.submit()?; // to the review step
    b.submit()?; // create
    b.wait("location.pathname.startsWith('/app')", 90)?;
    b.go("/app/users/all/new")?;
    b.wait("document.querySelectorAll('form input').length >= 2", 10)?;
    b.type_into("form input", 0, "Pablo")?;
    b.type_into("form input", 1, "Person")?;
    b.choose("male", "male")?;
    b.submit()?;
    b.go("/app/users/all")?;
    b.wait("document.querySelector('main').innerText.includes('Pablo Person')", 10)?;
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    Ok(())
}

/// Cloud (needs a server): the home layout made on one device appears on another device of
/// the same account.
#[test]
fn the_home_layout_follows_a_cloud_account() -> Result<(), String> {
    if std::env::var("THEO_E2E_CLOUD").ok().as_deref() != Some("1") {
        eprintln!("THEO_E2E_CLOUD is not 1: skipped");
        return Ok(());
    }
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let user = format!("e2e{}", nanos % 1_000_000_000);
    let password = "Correct-Horse-Battery-9";

    let mut first = Browser::launch("en-US")?;
    first.open(&format!("{url}/signup"))?;
    first.wait("!!document.querySelector('form button[type=submit]')", 90)?;
    first.click("Cloud")?;
    first.wait("document.querySelectorAll('form input[type=password]').length >= 2", 10)?;
    first.type_into("form input", 0, "Cleo Cloud")?;
    first.type_into("form input", 1, &user)?;
    first.type_into("form input", 2, password)?;
    first.type_into("form input", 3, password)?;
    submit_until(&mut first, "location.pathname.startsWith('/congregations/new')", 90)?;
    first.submit()?; // start: from zero
    first.type_into("form input", 0, "Hilltop")?;
    first.type_into("form input", 2, "Cleo")?;
    first.type_into("form input", 3, "Cloud")?;
    first.choose("female", "female")?;
    first.submit()?;
    first.submit()?;
    first.click("Cloud")?;
    first.submit()?;
    first.eval("(() => { const i = [...document.querySelectorAll('form input[type=checkbox]')].pop(); if (i && !i.checked) i.click(); return true; })()")?;
    first.submit()?;
    submit_until(&mut first, "location.pathname.startsWith('/app')", 120)?;
    first.wait("document.querySelectorAll('[data-span]').length > 0", 30)?;
    first.click("Customize")?;
    first.eval("document.querySelectorAll('button[aria-label^=Remove]')[0].click(); true")?;
    std::thread::sleep(std::time::Duration::from_millis(500));
    first.click("Done")?;
    std::thread::sleep(std::time::Duration::from_secs(3));
    let arranged = first.widgets();

    let mut second = Browser::launch("en-US")?;
    second.open(&format!("{url}/login"))?;
    second.wait("!!document.querySelector('form button[type=submit]')", 90)?;
    second.click("Cloud")?;
    second.wait("!!document.querySelector('form input[type=password]')", 10)?;
    second.type_into("form input", 0, &user)?;
    second.type_into("form input", 1, password)?;
    submit_until(&mut second, "location.pathname.startsWith('/unlock')", 90)?;
    second.wait("!!document.querySelector('form button[type=submit]')", 30)?;
    // No passkey in a headless browser.
    second.eval("(() => { const s = document.querySelector('form input[type=checkbox]:checked'); if (s) s.click(); return true; })()")?;
    if second.eval("!!document.querySelector('form input[type=password]')")?.as_bool() == Some(true) {
        second.type_into("form input[type=password]", 0, password)?;
    }
    submit_until(&mut second, "location.pathname.startsWith('/app')", 120)?;
    second.wait("document.querySelectorAll('[data-span]').length > 0", 30)?;
    let shown = second.widgets();
    if shown != arranged {
        return Err(format!("the second device shows {shown:?}, the first arranged {arranged:?}"));
    }
    Ok(())
}

/// Signs up a Cloud account and creates a Cloud congregation with the wizard (as the owner).
fn cloud_owner(b: &mut Browser, url: &str, user: &str, password: &str, first: &str, last: &str) -> Result<(), String> {
    b.open(&format!("{url}/signup"))?;
    b.wait("!!document.querySelector('form button[type=submit]')", 90)?;
    b.click("Cloud")?;
    b.wait("document.querySelectorAll('form input[type=password]').length >= 2", 10)?;
    b.type_into("form input", 0, &format!("{first} {last}"))?;
    b.type_into("form input", 1, user)?;
    b.type_into("form input", 2, password)?;
    b.type_into("form input", 3, password)?;
    submit_until(b, "location.pathname.startsWith('/congregations/new')", 90)?;
    b.submit()?; // start: from zero
    b.type_into("form input", 0, "Hilltop")?;
    b.type_into("form input", 2, first)?;
    b.type_into("form input", 3, last)?;
    b.choose("female", "female")?;
    b.submit()?;
    b.submit()?;
    b.click("Cloud")?;
    b.submit()?;
    b.eval("(() => { const i = [...document.querySelectorAll('form input[type=checkbox]')].pop(); if (i && !i.checked) i.click(); return true; })()")?;
    b.submit()?;
    submit_until(b, "location.pathname.startsWith('/app')", 120)?;
    b.wait("document.querySelectorAll('[data-span]').length > 0", 30)
}

/// Adds a person on the open congregation's people list.
fn add_person(b: &mut Browser, first: &str, last: &str) -> Result<(), String> {
    b.go("/app/users/all/new")?;
    b.wait("document.querySelectorAll('form input').length >= 2", 10)?;
    b.type_into("form input", 0, first)?;
    b.type_into("form input", 1, last)?;
    b.choose("male", "male")?;
    b.submit()?;
    b.go("/app/users/all")?;
    b.wait(&format!("document.querySelector('main').innerText.includes({:?})", format!("{first} {last}")), 15)
}

/// Cloud (needs a server): a member sees only the pages their permissions include, cannot change
/// what they may only read, and sees the owner's changes (live updates, R-245).
#[test]
fn a_member_sees_and_changes_only_what_their_permissions_allow() -> Result<(), String> {
    if std::env::var("THEO_E2E_CLOUD").ok().as_deref() != Some("1") {
        eprintln!("THEO_E2E_CLOUD is not 1: skipped");
        return Ok(());
    }
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let (owner, member) = (format!("own{}", nanos % 1_000_000_000), format!("mem{}", nanos % 1_000_000_000));
    let password = "Correct-Horse-Battery-9";

    let mut a = Browser::launch("en-US")?;
    cloud_owner(&mut a, &url, &owner, password, "Olga", "Owner")?;
    add_person(&mut a, "Bob", "Member")?;
    // Bob's page, then an invite as Life and Ministry overseer: reads people, writes the midweek meeting.
    a.eval("(() => { const e = [...document.querySelectorAll('main *')].find(e => e.children.length === 0 && e.textContent.trim() === 'Bob Member'); (e.closest('a,button,[role=button]') || e).click(); return true; })()")?;
    a.wait("/\\/app\\/users\\/all\\/\\d+/.test(location.pathname)", 10)?;
    let bob = a.eval("location.pathname.split('/').pop()")?.as_str().unwrap_or_default().to_string();
    a.click("Invite")?;
    a.choose("lmm-overseer", "lmm-overseer")?;
    a.click("Create invitation")?;
    a.wait("[...document.querySelectorAll('code')].some(c => c.innerText.includes('/join#'))", 60)?;
    let link = a.eval("[...document.querySelectorAll('code')].map(c => c.innerText).find(t => t.includes('/join#'))")?.as_str().unwrap_or_default().to_string();
    if !link.starts_with(&url) {
        return Err(format!("the invite link {link:?} does not start with the app's address {url:?}"));
    }
    a.click("Done")?;

    let mut b = Browser::launch("en-US")?;
    b.open(&link)?;
    b.wait("!!document.querySelector('form button[type=submit]')", 90)?;
    b.click("New account")?;
    b.wait("document.querySelectorAll('form input[type=password]').length >= 2", 10)?;
    // The link, then name, username, password, repeat.
    b.type_into("form input", 1, "Bob Member")?;
    b.type_into("form input", 2, &member)?;
    b.type_into("form input", 3, password)?;
    b.type_into("form input", 4, password)?;
    submit_until(&mut b, "location.pathname.startsWith('/unlock') || location.pathname.startsWith('/app')", 120)?;
    if b.eval("location.pathname.startsWith('/unlock')")?.as_bool() == Some(true) {
        b.wait("!!document.querySelector('form button[type=submit]')", 30)?;
        b.eval("(() => { const s = document.querySelector('form input[type=checkbox]:checked'); if (s) s.click(); return true; })()")?;
        submit_until(&mut b, "location.pathname.startsWith('/app')", 120)?;
    }
    // Joining changes nothing he may not change (no warning).
    if b.eval("document.body.innerText.includes('You may not make this change')")?.as_bool() == Some(true) {
        return Err("the member is told a change was undone right after joining".into());
    }
    // The owner's app links Bob to his account (live updates), then Bob's app reads that.
    b.go("/app/users/all")?;
    b.wait("document.querySelector('main').innerText.includes('Olga Owner')", 60).map_err(|e| format!("the member does not see the people list: {e}"))?;
    // Read only: no button to add people.
    let add = "[...document.querySelectorAll('main button')].some(e => e.innerText.trim().startsWith('Add'))";
    b.wait(&format!("!({add})"), 30).map_err(|e| format!("the member is offered to add people: {e}"))?;
    // Home: of the congregation widgets, only Publishers (he reads All users, nothing else).
    b.go("/app")?;
    let congregation = "(() => { const all = ['Publishers', 'Field service reports', 'Territories', 'Away this week', 'Meeting attendance', 'Duties this week']; return [...document.querySelectorAll('[data-placed]')].map(w => w.innerText.split('\\n')[0].trim()).filter(t => all.includes(t)).join('|'); })()";
    if b.wait(&format!("{congregation} === 'Publishers'"), 30).is_err() {
        return Err(format!("the member's home shows these congregation widgets: {:?}", b.eval(congregation)?));
    }
    // Reports are not in his permissions: no page, and no menu entry.
    b.go("/app/ministry/reports")?;
    b.wait("document.querySelector('main').innerText.includes('No access to this page')", 10).map_err(|e| format!("the member opens the reports: {e}"))?;
    if b.eval("[...document.querySelectorAll('nav a, nav button, aside a, aside button')].some(e => e.innerText.includes('Field service reports'))")?.as_bool() == Some(true) {
        return Err("the menu offers the reports to the member".into());
    }
    // The midweek meeting is his to plan: its page opens without "No access".
    b.go("/app/meetings/midweek")?;
    b.wait("!document.querySelector('main').innerText.includes('No access to this page')", 10)?;
    // The owner adds someone: the member sees them without reloading.
    add_person(&mut a, "Dana", "New")?;
    b.go("/app/users/all")?;
    b.wait("document.querySelector('main').innerText.includes('Dana New')", 60).map_err(|e| format!("the owner's change does not reach the member: {e}"))?;
    // The owner makes him secretary while his app is open: the reports open for him without
    // signing in again (new keys and write rights, read by his app).
    a.go(&format!("/app/users/permissions/{bob}"))?;
    a.wait("!!document.querySelector('form')", 10)?;
    a.choose("secretary", "secretary")?;
    a.submit()?;
    a.wait("document.body.innerText.includes('Permissions saved.')", 30).map_err(|e| format!("the permissions were not saved: {e}"))?;
    let mut opened = false;
    for _ in 0..12 {
        b.go("/app/users/all")?;
        b.go("/app/ministry/reports")?;
        if b.eval("!document.querySelector('main').innerText.includes('No access to this page')")?.as_bool() == Some(true) {
            opened = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
    if !opened {
        return Err("the reports did not open for the member after the owner allowed them".into());
    }
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    drop(b);

    // Bob forgot his password: the owner sends him a password link (D-93). He chooses a new one
    // on another device, keeps his username, and gets his congregation back from the owner's app.
    a.go(&format!("/app/users/all/{bob}"))?;
    a.wait("[...document.querySelectorAll('button')].some(e => e.innerText.trim() === 'Send change password link')", 30)?;
    a.click("Send change password link")?;
    a.wait("[...document.querySelectorAll('code')].some(c => c.innerText.includes('/reset#'))", 60)
        .map_err(|e| format!("no password link: {e} {:?}", a.eval("document.body.innerText.slice(0, 2000)")))?;
    let reset = a.eval("[...document.querySelectorAll('code')].map(c => c.innerText).find(t => t.includes('/reset#'))")?.as_str().unwrap_or_default().to_string();
    if !reset.starts_with(&url) || !reset.contains(&format!("u={member}")) {
        return Err(format!("the password link {reset:?} is not for {member} at {url:?}"));
    }
    let new_password = "Another-Staple-Horse-7";
    let mut c = Browser::launch("en-US")?;
    c.open(&reset)?;
    c.wait("document.querySelectorAll('form input[type=password]').length >= 2", 90)?;
    if c.eval(&format!("document.body.innerText.includes({member:?})"))?.as_bool() != Some(true) {
        return Err("the reset page does not name the account".into());
    }
    // The link, the name, the password and its repetition.
    c.type_into("form input", 1, "Bob Member")?;
    c.type_into("form input[type=password]", 0, new_password)?;
    c.type_into("form input[type=password]", 1, new_password)?;
    submit_until(&mut c, "location.pathname.startsWith('/unlock') || location.pathname.startsWith('/app')", 120)?;
    // The owner's app grants his keys again (once a minute); until then the congregation does not open.
    let mut back = false;
    for _ in 0..12 {
        if c.eval("location.pathname.startsWith('/unlock')")?.as_bool() == Some(true) {
            c.wait("!!document.querySelector('form button[type=submit]')", 30)?;
            c.eval("(() => { const s = document.querySelector('form input[type=checkbox]:checked'); if (s) s.click(); return true; })()")?;
            c.submit()?;
        }
        if c.wait("location.pathname.startsWith('/app')", 10).is_ok() {
            c.go("/app/users/all")?;
            if c.wait("document.querySelector('main').innerText.includes('Olga Owner')", 15).is_ok() {
                back = true;
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
    if !back {
        return Err(format!("the member did not get his congregation back after the new password: {:?}", c.eval("document.body.innerText.slice(0, 1500)")));
    }
    if !c.errors.is_empty() {
        return Err(format!("JavaScript errors after the reset: {:?}", c.errors));
    }
    Ok(())
}

/// An export of the demo starts a new Local congregation in the wizard, with all its people.
#[test]
fn an_export_file_starts_a_new_congregation() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    // 1. Export the demo; the download is caught in the page.
    let mut demo = Browser::launch("en-US")?;
    open_demo(&mut demo, &url)?;
    demo.eval(
        "window.__exported = null; const click = HTMLAnchorElement.prototype.click; HTMLAnchorElement.prototype.click = function () { if (this.download) { fetch(this.href).then(r => r.arrayBuffer()).then(buf => { let s = ''; for (const x of new Uint8Array(buf)) s += String.fromCharCode(x); window.__exported = btoa(s); }); return; } return click.call(this); }; true",
    )?;
    demo.go("/app/settings")?;
    demo.click("Export")?;
    demo.wait("!!document.querySelector('[role=dialog] code')", 10)?;
    let password = demo.eval("document.querySelector('[role=dialog] code').innerText.trim()")?.as_str().unwrap_or_default().to_string();
    demo.eval("document.querySelector('[role=dialog] input[type=checkbox]').click(); true")?;
    demo.eval("[...document.querySelectorAll('[role=dialog] button')].filter(b => b.innerText.trim() === 'Export').pop().click(); true")?;
    demo.wait("typeof window.__exported === 'string'", 60)?;
    let file = demo.eval("window.__exported")?.as_str().unwrap_or_default().to_string();
    drop(demo);

    // 2. Another device creates its congregation from that file.
    let mut b = Browser::launch("en-US")?;
    b.open(&format!("{url}/signup"))?;
    b.wait("!!document.querySelector('form button[type=submit]')", 90)?;
    b.submit()?;
    b.wait("location.pathname.startsWith('/congregations/new')", 60)?;
    b.click("From an export file")?;
    b.wait("!!document.querySelector('form input[type=file]')", 10)?;
    b.eval(&format!(
        "(() => {{ const bin = atob({file:?}); const bytes = new Uint8Array(bin.length); for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i); const dt = new DataTransfer(); dt.items.add(new File([bytes], 'demo.theobackup')); const input = document.querySelector('form input[type=file]'); input.files = dt.files; input.dispatchEvent(new Event('change', {{ bubbles: true }})); return true; }})()"
    ))?;
    b.wait("document.querySelector('form').innerText.includes('demo.theobackup')", 10)?;
    b.type_into("form input[type=password]", 0, &password)?;
    b.submit()?; // opens the file and goes to storage
    b.wait("[...document.querySelectorAll('form *')].some(e => e.innerText && e.innerText.trim() === 'Local')", 60)?;
    b.click("Local")?;
    b.submit()?; // to the security step
    b.eval("(() => { const i = [...document.querySelectorAll('form input[type=checkbox]')].pop(); if (i && !i.checked) i.click(); return true; })()")?;
    b.submit()?; // to the review step
    b.wait("document.querySelector('form').innerText.includes('From the export file')", 10)?;
    b.submit()?; // create
    b.wait("location.pathname.startsWith('/app')", 90)?;
    b.go("/app/users/all")?;
    b.wait("document.querySelector('main').innerText.includes('Samuel Okafor')", 15)?;
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    Ok(())
}

/// Elderly care: help planned for one person on Fridays, with one helper, gives that helper a turn
/// every Friday of the month (Fill and assign).
#[test]
fn elderly_care_plans_help_for_a_person() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.go("/app/users/elderly-care")?;
    b.wait("[...document.querySelectorAll('button')].some(e => e.innerText.trim() === 'Add help')", 10)?;
    b.click("Add help")?;
    b.wait("document.querySelectorAll('[role=dialog] input[type=radio]').length > 1", 10)?;
    let name = b
        .eval("(() => { const i = [...document.querySelectorAll('[role=dialog] input[type=radio]')].find(i => !i.id.endsWith('-none')); i.click(); return (i.closest('label') || i.parentElement).innerText.split('\\n')[0].trim(); })()")?
        .as_str()
        .unwrap_or_default()
        .to_string();
    if name.is_empty() {
        return Err("no person to choose".into());
    }
    b.eval("[...document.querySelectorAll('[role=dialog] button')].find(e => e.innerText.trim() === 'Friday').click(); true")?;
    // One helper: the first person of the list (not "Select all").
    let helper = b
        .eval("(() => { const i = [...document.querySelectorAll('[role=dialog] input[type=checkbox]')].find(i => !(i.closest('label') || i.parentElement).innerText.includes('Select all')); i.click(); return (i.closest('label') || i.parentElement).innerText.split('\\n').map(l => l.trim()).find(l => l.includes(' ')) || ''; })()")?
        .as_str()
        .unwrap_or_default()
        .to_string();
    b.eval("[...document.querySelectorAll('[role=dialog] button')].find(e => e.innerText.trim() === 'Save').click(); true")?;
    b.wait(&format!("!document.querySelector('[role=dialog]') && document.querySelector('main').innerText.includes({name:?})"), 10)
        .map_err(|e| format!("the help for {name} is not on the page: {e}"))?;
    // The turns of next month: one for each Friday, all with the helper.
    b.click("Turns")?;
    b.wait("[...document.querySelectorAll('button')].some(e => e.innerText.trim() === 'Fill month')", 10)?;
    b.click("Fill month")?;
    b.click("Fill and assign")?;
    b.wait(&format!("document.querySelector('main').innerText.includes({helper:?})"), 10)
        .map_err(|e| format!("no turns for {helper} helping {name}: {e}"))?;
    // The turns of the month export, and the statistics list the helper.
    b.click("Export")?;
    b.wait("!!document.querySelector('[role=dialog]')", 10)?;
    let lines = b.eval("(() => { const m = document.querySelector('[role=dialog]').innerText.match(/([0-9]+) lines?/); return m ? Number(m[1]) : 0; })()")?;
    if lines.as_u64().unwrap_or(0) == 0 {
        return Err("the turns export is empty".into());
    }
    b.click("Cancel")?;
    b.wait("!document.querySelector('[role=dialog]')", 10)?;
    b.click("Statistics")?;
    b.wait(&format!("document.querySelector('main').innerText.includes('Turns per helper') && document.querySelector('main').innerText.includes({helper:?})"), 10)
        .map_err(|e| format!("the statistics do not list {helper}: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    Ok(())
}

/// Public talks: another congregation is added in its tab, and an outgoing talk to it is planned
/// for a local speaker.
#[test]
fn an_outgoing_talk_is_planned_for_a_new_congregation() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.go("/app/meetings/talks")?;
    b.click("Congregations")?;
    b.wait("[...document.querySelectorAll('button')].some(e => e.innerText.trim() === 'Add a congregation')", 10)?;
    b.click("Add a congregation")?;
    b.wait("!!document.querySelector('[role=dialog] input')", 10)?;
    b.type_into("[role=dialog] input", 0, "Eastside Test")?;
    // Their meeting: Saturday at 18:00.
    b.eval("(() => { const s = document.querySelector('[role=dialog] select'); s.value = '6'; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()")?;
    b.type_into("[role=dialog] input[type=time]", 0, "18:00")?;
    b.eval("[...document.querySelectorAll('[role=dialog] button')].find(e => e.innerText.trim() === 'Save').click(); true")?;
    b.wait("!document.querySelector('[role=dialog]') && document.querySelector('main').innerText.includes('Eastside Test')", 10)
        .map_err(|e| format!("the congregation is not listed: {e}"))?;

    b.go("/app/meetings/outgoing")?;
    b.wait("[...document.querySelectorAll('button')].some(e => e.innerText.trim() === 'Plan a talk')", 10)?;
    b.click("Plan a talk")?;
    b.wait("document.querySelectorAll('[role=dialog] select').length >= 2", 10)?;
    // The speaker (first select) and the new congregation (second select).
    let speaker = b
        .eval("(() => { const s = document.querySelectorAll('[role=dialog] select')[0]; s.value = s.options[1].value; s.dispatchEvent(new Event('change', { bubbles: true })); return s.options[1].text; })()")?
        .as_str()
        .unwrap_or_default()
        .to_string();
    b.eval("(() => { const s = document.querySelectorAll('[role=dialog] select')[1]; const o = [...s.options].find(o => o.text === 'Eastside Test'); s.value = o.value; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()")?;
    std::thread::sleep(std::time::Duration::from_millis(300));
    // Their meeting time is filled in, and the date moves to their Saturday.
    b.wait("document.querySelector('[role=dialog] input[type=time]').value === '18:00'", 5).map_err(|e| format!("their meeting time was not filled in: {e}"))?;
    b.wait("new Date(document.querySelector('[role=dialog] input[type=date]').value + 'T12:00').getDay() === 6", 5).map_err(|e| format!("the date is not their meeting day: {e}"))?;
    // A talk without a number: its title.
    b.eval("(() => { const s = document.querySelectorAll('[role=dialog] select')[2]; s.value = 'other'; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()")?;
    b.wait("document.querySelectorAll('[role=dialog] input[type=text], [role=dialog] input:not([type])').length > 0", 5)?;
    b.eval("(() => { const i = [...document.querySelectorAll('[role=dialog] input')].find(i => !['date', 'time'].includes(i.type)); const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; set.call(i, 'Funeral talk'); i.dispatchEvent(new Event('input', { bubbles: true })); return true; })()")?;
    std::thread::sleep(std::time::Duration::from_millis(300));
    b.eval("[...document.querySelectorAll('[role=dialog] button')].find(e => e.innerText.trim() === 'Save').click(); true")?;
    b.wait(&format!("!document.querySelector('[role=dialog]') && document.querySelector('main').innerText.includes('Eastside Test') && document.querySelector('main').innerText.includes({speaker:?}) && document.querySelector('main').innerText.includes('Funeral talk')"), 10)
        .map_err(|e| format!("the outgoing talk of {speaker} is not listed: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    Ok(())
}

/// An administrator views the app as another person, then goes back to their own view.
#[test]
fn an_administrator_views_the_app_as_someone_else() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.go("/app/users/all/3")?;
    b.wait("[...document.querySelectorAll('button')].some(e => e.innerText.trim() === 'View as this person')", 10)?;
    b.click("View as this person")?;
    b.wait("['/app', '/app/'].includes(location.pathname) && document.body.innerText.includes('Viewing as')", 10)?;
    b.click("Back to my view")?;
    b.wait("location.pathname.startsWith('/app/users') && !document.body.innerText.includes('Viewing as')", 10)?;
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    Ok(())
}

/// *See their own territories* (D-102): viewed as Michael (that permission, no access to
/// Territories), *My territories* on the home page opens his territory; the Territories page
/// stays closed.
#[test]
fn a_publisher_sees_only_their_own_territories() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.go("/app/users/all/5")?;
    b.wait("[...document.querySelectorAll('button')].some(e => e.innerText.trim() === 'View as this person')", 10)?;
    b.click("View as this person")?;
    b.wait("['/app', '/app/'].includes(location.pathname) && document.body.innerText.includes('Viewing as')", 10)?;
    // The first territory in the widget My territories.
    let widget = "[...document.querySelectorAll('[data-placed]')].find(w => w.innerText.startsWith('My territories'))";
    b.wait(&format!("!!{widget} && !!{widget}.querySelector('button')"), 10).map_err(|e| format!("My territories lists nothing: {e}"))?;
    b.eval(&format!("{widget}.querySelector('button').click(); true"))?;
    b.wait("/\\/ministry\\/territories\\/\\d+$/.test(location.pathname) && !document.body.innerText.includes('No access') && !document.body.innerText.includes('not available')", 10)
        .map_err(|e| format!("his territory does not open: {e}"))?;
    b.go("/app/ministry/territories")?;
    b.wait("document.body.innerText.includes('Viewing as') && document.body.innerText.includes('No access to this page')", 10)
        .map_err(|e| format!("the Territories page is open to him: {e}"))?;
    // He has pages of his own (audio and video): the buttons to his own pages stay on Home.
    b.go("/app")?;
    b.wait("[...document.querySelectorAll('main button')].some(x => x.innerText.trim() === 'My territories')", 10)
        .map_err(|e| format!("Home has no My territories button for him: {e}"))?;
    b.click("Back to my view")?;
    b.wait("location.pathname === '/app/users/all'", 10)?;
    // Andrew (13) sees only his own pages (the Publisher preset): they are in the dock (D-103),
    // not as buttons on Home.
    b.go("/app/users/all/13")?;
    b.wait("[...document.querySelectorAll('button')].some(e => e.innerText.trim() === 'View as this person')", 10)?;
    b.click("View as this person")?;
    b.wait("['/app', '/app/'].includes(location.pathname) && document.body.innerText.includes('Viewing as')", 10)?;
    b.size_phone(390, 844)?;
    let dock = "[...document.querySelectorAll('nav')].find(n => n.className.includes('bottom-3'))";
    let labels = format!("[...{dock}.querySelectorAll('button')].map(x => x.innerText.trim()).join('|')");
    b.wait(&format!("!!{dock} && {labels} === 'Home|Ministry|Assignments|Absences|Territories'"), 10)
        .map_err(|e| format!("the dock is {:?}: {e}", b.eval(&labels)))?;
    if b.eval("[...document.querySelectorAll('main button')].some(x => x.innerText.trim() === 'My absences')")? == serde_json::json!(true) {
        return Err("the buttons to his own pages are still on Home".into());
    }
    b.eval(&format!("[...{dock}.querySelectorAll('button')].find(x => x.innerText.trim() === 'Territories').click(); true"))?;
    b.wait("location.pathname === '/app/me/territories' && document.body.innerText.includes('The territories you have now')", 10)?;
    b.eval("document.querySelector('main ul li button').click(); true")?;
    b.wait("/\\/ministry\\/territories\\/\\d+$/.test(location.pathname) && !document.body.innerText.includes('not available')", 10)
        .map_err(|e| format!("a territory of My territories does not open: {e}"))?;
    b.wait(&format!("{dock}.querySelector('[aria-current=page]')?.innerText.trim() === 'Territories'"), 10)
        .map_err(|e| format!("Territories is not the active dock item on his territory: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    Ok(())
}

/// Tablet width (icon rail): hovering a section shows its pages; clicking it opens its page.
#[test]
fn the_tablet_rail_opens_sections_on_click_and_pages_on_hover() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(900, 800)?;
    // The rail's own button for Users (the desktop one is hidden at this width).
    let users = "aside nav button[title='Users']:not([aria-expanded])";
    b.hover(users)?;
    let flyout = "[...document.querySelectorAll('aside nav button')].some(x => x.innerText.trim() === 'Privileges' && x.offsetParent !== null)";
    b.wait(flyout, 5)?;
    b.eval(&format!("document.querySelector({users:?}).click(); true"))?;
    b.wait("location.pathname === '/app/users'", 10)?;
    Ok(())
}

/// On a touch screen a tap on a rail section opens its page, and its flyout never shows: a tap
/// fires hover events too, and Safari (iPhone in landscape, iPad) treats a tap whose hover changes
/// the page as a hover only, so the flyout opened, the click never came and it stayed open.
#[test]
fn a_tap_on_the_tablet_rail_opens_the_section() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(900, 800)?;
    b.call("Emulation.setTouchEmulationEnabled", serde_json::json!({ "enabled": true, "maxTouchPoints": 5 }))?;
    let at = b.eval("(() => { const r = document.querySelector(\"aside nav button[title='Users']:not([aria-expanded])\").getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()")?;
    let (x, y) = (at[0].as_f64().unwrap_or(0.0), at[1].as_f64().unwrap_or(0.0));
    // Notes whether the flyout shows at any moment of the tap.
    b.eval("window.__flyout = false; new MutationObserver(() => { if ([...document.querySelectorAll('aside nav button')].some(x => x.innerText.trim() === 'Privileges' && x.offsetParent !== null)) window.__flyout = true; }).observe(document.body, { subtree: true, childList: true, attributes: true }); true")?;
    for kind in ["touchStart", "touchEnd"] {
        let points = if kind == "touchEnd" { serde_json::json!([]) } else { serde_json::json!([{ "x": x, "y": y }]) };
        b.call("Input.dispatchTouchEvent", serde_json::json!({ "type": kind, "touchPoints": points }))?;
    }
    b.wait("location.pathname === '/app/users'", 10)?;
    std::thread::sleep(std::time::Duration::from_millis(500));
    if b.eval("window.__flyout")?.as_bool() == Some(true) {
        return Err("a tap opened the flyout".into());
    }
    Ok(())
}

/// On a wide screen a widget can be dropped on an empty cell: it stays there, with a gap above.
#[test]
fn a_widget_can_be_left_with_empty_space() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    // Tall enough that the whole drag stays in the window (events outside it are not delivered).
    b.size(1440, 2000)?;
    b.click("Customize")?;
    // The first widget's place, then drag it far down (below the others).
    let place = |b: &mut Browser| b.eval(r"(() => { const w = document.querySelector('[data-placed]:not(.theo-dash-ghost)'); return [getComputedStyle(w).getPropertyValue('--x').trim(), getComputedStyle(w).getPropertyValue('--y').trim(), w.innerText.split('\n')[0]]; })()");
    let before = place(&mut b)?;
    let title = before[2].as_str().unwrap_or_default().to_string();
    let rows = b.eval("Math.max(...[...document.querySelectorAll('[data-placed]')].map(w => +getComputedStyle(w).getPropertyValue('--y') + +w.dataset.rows))")?.as_f64().unwrap_or(4.0);
    let handle = "[data-placed] button[aria-label^='Move']";
    b.drag(handle, 0.0, (rows + 1.0) * 176.0)?;
    let after = b.eval(&format!("(() => {{ const w = [...document.querySelectorAll('[data-placed]')].find(w => w.innerText.startsWith({title:?})); return +getComputedStyle(w).getPropertyValue('--y'); }})()"))?.as_f64().unwrap_or(0.0);
    if after <= rows {
        return Err(format!("{title} is at row {after}, expected below row {rows} (an empty row between)"));
    }
    // A row without widgets stays between it and the others.
    let used = b.eval("[...new Set([...document.querySelectorAll('[data-placed]')].flatMap(w => { const y = +getComputedStyle(w).getPropertyValue('--y'); return [...Array(+w.dataset.rows).keys()].map(i => y + i); }))]")?;
    let used: Vec<f64> = used.as_array().cloned().unwrap_or_default().iter().filter_map(|v| v.as_f64()).collect();
    if !(1..after as i64).any(|r| !used.contains(&(r as f64))) {
        return Err(format!("no empty row: rows used {used:?}"));
    }
    Ok(())
}

/// Places of the home widgets: title → (column, row), 1-based (the --x and --y of the grid).
fn widget_places(b: &mut Browser) -> Result<Vec<(String, i64, i64)>, String> {
    let v = b.eval(r"[...document.querySelectorAll('[data-placed]:not(.theo-dash-ghost)')].map(w => [w.innerText.split('\n')[0], +getComputedStyle(w).getPropertyValue('--x'), +getComputedStyle(w).getPropertyValue('--y')])")?;
    Ok(v.as_array().cloned().unwrap_or_default().iter().map(|w| (w[0].as_str().unwrap_or_default().to_string(), w[1].as_i64().unwrap_or(0), w[2].as_i64().unwrap_or(0))).collect())
}

/// A widget dropped quickly on an empty cell lands exactly there, and nothing else moves (it used
/// to depend on the page measuring the grid after the press: quick drops did nothing or swapped
/// widgets).
#[test]
fn a_quick_drop_lands_on_the_cell_under_it() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1440, 2000)?;
    b.click("Customize")?;
    let before = widget_places(&mut b)?;
    let Some((title, x0, y0)) = before.first().cloned() else { return Err("no widgets".into()) };
    let cols = b.eval("+document.querySelector('[data-placed]:not(.theo-dash-ghost)').dataset.span")?.as_i64().unwrap_or(1);
    let bottom = b.eval("Math.max(...[...document.querySelectorAll('[data-placed]:not(.theo-dash-ghost)')].map(w => +getComputedStyle(w).getPropertyValue('--y') + +w.dataset.rows))")?.as_i64().unwrap_or(4);
    let step = 176.0; // a row (10rem) and the gap
    let col_step = b.eval("(() => { const g = document.querySelector('.theo-dash'); return (g.getBoundingClientRect().width + 16) / 4; })()")?.as_f64().unwrap_or(350.0);
    let handle = "[data-placed]:not(.theo-dash-ghost) button[aria-label^='Move']";
    let others = |list: &[(String, i64, i64)]| list.iter().filter(|w| w.0 != title).cloned().collect::<Vec<_>>();
    // 1. Down to an empty row below the others (one row left free between).
    let target_y = bottom + 1;
    b.quick_drag(handle, 0.0, (target_y - y0) as f64 * step)?;
    let after = widget_places(&mut b)?;
    if !after.iter().any(|w| w.0 == title && w.1 == x0 && w.2 == target_y) {
        return Err(format!("{title}: expected at ({x0}, {target_y}), places now {after:?}"));
    }
    if others(&after) != others(&before) {
        return Err(format!("other widgets moved: {before:?} → {after:?}"));
    }
    // 2. One column to the right, still on that empty row (if it fits).
    if x0 + cols <= 4 {
        let sel = handle.to_string();
        let moved_handle = b.eval(&format!("[...document.querySelectorAll({sel:?})].findIndex(h => h.closest('[data-placed]').innerText.startsWith({title:?}))"))?.as_i64().unwrap_or(-1);
        if moved_handle < 0 {
            return Err("moved widget not found".into());
        }
        b.eval(&format!("document.querySelectorAll({sel:?}).forEach((h, i) => h.toggleAttribute('data-e2e', i === {moved_handle})); true"))?;
        b.quick_drag("button[data-e2e]", col_step, 0.0)?;
        let last = widget_places(&mut b)?;
        if !last.iter().any(|w| w.0 == title && w.1 == x0 + 1 && w.2 == target_y) {
            return Err(format!("{title}: expected at ({}, {target_y}), places now {last:?}", x0 + 1));
        }
        if others(&last) != others(&before) {
            return Err(format!("other widgets moved: {before:?} → {last:?}"));
        }
    }
    Ok(())
}

/// Turning map images off and on again (twice) keeps the app working.
#[test]
fn map_images_can_be_turned_off_and_on() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1600, 900)?;
    // Zoomed far out the world repeats side by side, so the same map image shows more than once
    // (their keys must still differ, or Dioxus fails with "invalid key" when the map goes).
    b.go("/app/ministry/territories/1")?;
    b.wait("!!document.querySelector('button[aria-label=\"Zoom out\"]')", 10)?;
    for _ in 0..14 {
        b.eval("document.querySelector('button[aria-label=\"Zoom out\"]').click(); true")?;
        std::thread::sleep(std::time::Duration::from_millis(120));
    }
    std::thread::sleep(std::time::Duration::from_millis(800));
    let tiles = b.eval("document.querySelectorAll('main img').length")?.as_u64().unwrap_or(0);
    let unique = b.eval("new Set([...document.querySelectorAll('main img')].map(i => i.src)).size")?.as_u64().unwrap_or(0);
    if unique >= tiles {
        return Err(format!("the test needs repeated map images: {tiles} images, {unique} different"));
    }
    for _ in 0..2 {
        b.go("/app/ministry/territories/settings")?;
        b.wait("!!document.querySelector('main input[role=switch], main input[type=checkbox]')", 10)?;
        // Off: the switch of "Show map images".
        b.eval("(() => { const l = [...document.querySelectorAll('main label')].find(l => l.innerText.includes('map images')); l.querySelector('input').click(); return true; })()")?;
        std::thread::sleep(std::time::Duration::from_millis(600));
        b.go("/app/ministry/territories")?;
        b.go("/app/ministry/territories/1")?;
        b.go("/app/ministry/territories/settings")?;
        // On again: the switch, then the privacy notice.
        b.eval("(() => { const l = [...document.querySelectorAll('main label')].find(l => l.innerText.includes('map images')); l.querySelector('input').click(); return true; })()")?;
        std::thread::sleep(std::time::Duration::from_millis(600));
        b.eval("(() => { const d = document.querySelector('[role=dialog]'); if (!d) return false; [...d.querySelectorAll('button')].pop().click(); return true; })()")?;
        std::thread::sleep(std::time::Duration::from_millis(1500));
        b.go("/app/ministry/territories/1")?;
        std::thread::sleep(std::time::Duration::from_millis(1000));
    }
    // Quickly, on the settings page (its preview map appears and goes each time).
    b.go("/app/ministry/territories/settings")?;
    for _ in 0..5 {
        b.eval("(() => { const l = [...document.querySelectorAll('main label')].find(l => l.innerText.includes('map images')); l.querySelector('input').click(); return true; })()")?;
        std::thread::sleep(std::time::Duration::from_millis(150));
        b.eval("(() => { const d = document.querySelector('[role=dialog]'); if (d) [...d.querySelectorAll('button')].pop().click(); return true; })()")?;
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    b.go("/app")?;
    b.wait("document.querySelectorAll('[data-span]').length > 0", 10)?;
    if !b.errors.is_empty() {
        return Err(format!("the app stopped: {:?}", b.errors));
    }
    Ok(())
}

/// Makes the screenshots of the installable web app (PWA) from the demo, into
/// `THEO_E2E_SCREENSHOTS` (normally `theo-app/icons/screenshots`). Run it by hand when the screens
/// change: `cargo test -p theo-e2e --test browser pwa_screenshots -- --ignored`.
#[test]
#[ignore]
fn pwa_screenshots() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let Some(out) = std::env::var_os("THEO_E2E_SCREENSHOTS").map(std::path::PathBuf::from) else {
        eprintln!("THEO_E2E_SCREENSHOTS is not set: skipped");
        return Ok(());
    };
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.eval("localStorage.setItem('theo-manager.theme', 'light'); true")?;
    // Wide: the home page, the midweek meeting and the field service reports.
    b.size(1280, 800)?;
    for (page, name) in [("/app", "wide-home"), ("/app/meetings/midweek", "wide-midweek"), ("/app/ministry/reports", "wide-reports")] {
        b.go(page)?;
        std::thread::sleep(std::time::Duration::from_secs(2));
        b.screenshot(&out.join(format!("{name}.png")))?;
    }
    // Narrow: the phone layout of the home page and of My ministry.
    b.size_phone(412, 892)?;
    for (page, name) in [("/app", "narrow-home"), ("/app/me/ministry", "narrow-ministry")] {
        b.go(page)?;
        std::thread::sleep(std::time::Duration::from_secs(2));
        b.screenshot(&out.join(format!("{name}.png")))?;
    }
    Ok(())
}


/// *My location* centres the map on the user and the device remembers the spot (rounded): a new
/// territory then starts there instead of showing every territory. The position is invented.
#[test]
fn my_location_is_used_and_remembered_for_new_territories() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.call("Browser.grantPermissions", serde_json::json!({ "permissions": ["geolocation"], "origin": url }))?;
    b.call("Emulation.setGeolocationOverride", serde_json::json!({ "latitude": 40.41678, "longitude": -3.70379, "accuracy": 10 }))?;
    b.go("/app/ministry/territories/new")?;
    b.wait("!!document.querySelector('button[aria-label=\"My location\"]')", 15)?;
    b.eval("document.querySelector('button[aria-label=\"My location\"]').click(); true")?;
    b.wait("!!document.querySelector('[title=\"You are here\"]')", 15)?;
    b.wait("[...document.querySelectorAll('main img')].some(i => i.src.includes('/16/'))", 15)?;
    let spot = b.eval("localStorage.getItem('theo-manager.map-spot')")?;
    if spot.as_str() != Some("40.417,-3.704") {
        return Err(format!("remembered spot: {spot}"));
    }
    // A new territory again: it starts at the spot (zoom 15), not at all the demo's territories.
    b.go("/app/ministry/territories")?;
    b.go("/app/ministry/territories/new")?;
    b.wait("[...document.querySelectorAll('main img')].some(i => i.src.includes('/15/'))", 15)?;
    if !b.errors.is_empty() {
        return Err(format!("page errors: {:?}", b.errors));
    }
    Ok(())
}


/// A widget is resized from its right edge (width) and from the grip on its bottom edge (height),
/// not only from the corner.
#[test]
fn a_widget_resizes_from_its_edges() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1440, 2000)?;
    b.click("Customize")?;
    // A one-column, one-row widget with free room on its right is not needed: neighbours move down.
    let found = b.eval("(() => { const w = [...document.querySelectorAll('[data-placed]:not(.theo-dash-ghost)')].find(w => w.dataset.span === '1' && w.dataset.rows === '1' && +getComputedStyle(w).getPropertyValue('--x') < 4); if (!w) return null; w.setAttribute('data-e2e', '1'); return w.innerText.split(String.fromCharCode(10))[0]; })()")?;
    let Some(title) = found.as_str().map(str::to_string) else { return Err("no 1x1 widget".into()) };
    // One column as the page draws it (4 columns on a wide grid, 2 below 1000 px): the widget's
    // own width and the gap.
    let col = b.eval("document.querySelector('[data-e2e]').getBoundingClientRect().width + 16")?.as_f64().unwrap_or(300.0);
    let grid = b.eval("document.querySelector('.theo-dash').getBoundingClientRect().width")?.as_f64().unwrap_or(0.0);
    let size = |b: &mut Browser| -> Result<String, String> {
        let js = format!("(() => {{ const w = [...document.querySelectorAll('[data-placed]:not(.theo-dash-ghost)')].find(w => w.innerText.startsWith({title:?})); w.setAttribute('data-e2e', '1'); return w.dataset.span + 'x' + w.dataset.rows; }})()");
        Ok(b.eval(&js)?.as_str().unwrap_or_default().to_string())
    };
    b.drag("[data-e2e] div.cursor-ew-resize", col, 0.0)?;
    let after_width = size(&mut b)?;
    if after_width != "2x1" {
        return Err(format!("{title}: after dragging the right edge by {col:.0} px (grid {grid:.0} px) it is {after_width}, expected 2x1"));
    }
    b.drag("[data-e2e] button.cursor-ns-resize", 0.0, 176.0)?;
    let after_height = size(&mut b)?;
    if after_height != "2x2" {
        return Err(format!("{title}: after dragging the bottom grip it is {after_height}, expected 2x2"));
    }
    Ok(())
}


/// The ministry timer shows a notification with its buttons; a button sent by the service worker
/// (here: pretended) pauses it and the first button becomes *Resume*. The page the service
/// worker opens when the app is closed does the same.
#[test]
fn the_timer_notification_follows_the_timer() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.call("Browser.grantPermissions", serde_json::json!({ "permissions": ["notifications"], "origin": url }))?;
    b.wait("navigator.serviceWorker.ready.then(() => true)", 20).map_err(|e| format!("no service worker: {e}"))?;
    let first_button = "navigator.serviceWorker.ready.then(r => r.getNotifications({ tag: 'theo-timer' })).then(n => n.length ? n[0].actions.map(a => a.action).join(',') : '')";
    b.go("/app/me/ministry/timer")?; // starts the timer (the installed app's shortcut)
    b.wait(&format!("{first_button}.then(a => a.startsWith('pause'))"), 15).map_err(|e| format!("no notification with Pause: {e}"))?;
    // Let it count a little: paused at 0 seconds the timer is empty, and its notification closes.
    std::thread::sleep(std::time::Duration::from_millis(2_000));
    // The service worker passes the notification's Pause to the open app.
    b.eval("navigator.serviceWorker.dispatchEvent(new MessageEvent('message', { data: { theoTimer: 'pause' } })); true")?;
    if let Err(e) = b.wait(&format!("{first_button}.then(a => a.startsWith('resume'))"), 15) {
        let paused = b.eval("document.body.innerText.includes('Paused')")?;
        let buttons = b.eval(first_button)?;
        return Err(format!("Pause did not become Resume (page paused: {paused}, buttons now: {buttons}): {e}"));
    }
    b.wait("document.body.innerText.includes('Paused')", 10)?;
    // With the app closed, the service worker opens the action's page: Delete closes it all.
    b.go("/app/me/ministry/timer/delete")?;
    b.wait(&format!("{first_button}.then(a => a === '')"), 15).map_err(|e| format!("Delete left the notification: {e}"))?;
    Ok(())
}

/// A custom task gets days, hours and a repeat, and people chosen with the people filters; its
/// card shows the next time.
#[test]
fn a_custom_task_is_scheduled() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.go("/app/departments/custom-tasks")?;
    b.click("Add task")?;
    b.wait("!!document.querySelector('[role=dialog] input')", 10)?;
    b.type_into("[role=dialog] input[type=text]", 0, "Hall cleaning")?;
    // The people filters, as in the events.
    let filters = b.eval("[...document.querySelectorAll('[role=dialog] button')].some(x => /Type|Group/.test(x.innerText))")?;
    if filters.as_bool() != Some(true) {
        return Err("no people filters in the task dialog".into());
    }
    b.eval("document.querySelector('[role=dialog] input[type=checkbox].toggle').click(); true")?;
    b.wait("!!document.querySelector('[role=dialog] input[type=time]')", 10)?;
    b.type_into("[role=dialog] input[type=date]", 0, "2026-12-12")?;
    b.type_into("[role=dialog] input[type=time]", 0, "10:00")?;
    b.type_into("[role=dialog] input[type=time]", 1, "12:00")?;
    b.choose("weekly", "weekly")?;
    // The demo user does it too, so it is in their assignments.
    tick_demo_user(&mut b)?;
    b.click("Save")?;
    b.wait("!document.querySelector('[role=dialog]')", 10)?;
    b.wait("document.body.innerText.includes('Hall cleaning') && document.body.innerText.includes('Every week') && document.body.innerText.includes('10:00')", 10)
        .map_err(|e| format!("the card does not show the schedule: {e}"))?;
    // In My assignments (the home widget shows only as many as fit).
    b.go("/app/me/assignments")?;
    b.wait("document.body.innerText.includes('Hall cleaning')", 10).map_err(|e| format!("the task is not in My assignments: {e}"))?;
    Ok(())
}

/// Ticks the demo user (John Smith) in the open dialog's people list.
fn tick_demo_user(b: &mut Browser) -> Result<(), String> {
    let ok = b.eval("(() => { const l = [...document.querySelectorAll('[role=dialog] li label')].find(l => l.innerText.includes('John Smith')); if (!l) return false; l.querySelector('input').click(); return true; })()")?;
    if ok.as_bool() == Some(true) { Ok(()) } else { Err("John Smith is not in the people list".into()) }
}

/// A reminder chosen in My settings shows as a notification when it is due (here: a task in 30
/// minutes, reminded 1 hour before), and the service worker shows it too when the browser wakes it
/// (periodic background sync, triggered here through DevTools).
#[test]
fn a_reminder_shows_before_an_assignment() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.call("Browser.grantPermissions", serde_json::json!({ "permissions": ["notifications"], "origin": url }))?;
    b.wait("navigator.serviceWorker.ready.then(() => true)", 20).map_err(|e| format!("no service worker: {e}"))?;
    // Today, starting in 30 minutes (local time), until in 90.
    let times = b.eval("(() => { const p = (n) => String(n).padStart(2, '0'); const d = (t) => t.getFullYear() + '-' + p(t.getMonth() + 1) + '-' + p(t.getDate()); const h = (t) => p(t.getHours()) + ':' + p(t.getMinutes()); const a = new Date(Date.now() + 30 * 60000), z = new Date(Date.now() + 90 * 60000); return [d(a), h(a), d(z), h(z)]; })()")?;
    let t = |i: usize| times[i].as_str().unwrap_or_default().to_string();
    if t(0) != t(2) {
        return Ok(()); // close to midnight: the task would span two days; not worth testing now
    }
    b.go("/app/departments/custom-tasks")?;
    b.click("Add task")?;
    b.wait("!!document.querySelector('[role=dialog] input')", 10)?;
    b.type_into("[role=dialog] input[type=text]", 0, "Sound check")?;
    b.eval("document.querySelector('[role=dialog] input[type=checkbox].toggle').click(); true")?;
    b.wait("!!document.querySelector('[role=dialog] input[type=time]')", 10)?;
    b.type_into("[role=dialog] input[type=date]", 0, &t(0))?;
    b.type_into("[role=dialog] input[type=time]", 0, &t(1))?;
    b.type_into("[role=dialog] input[type=time]", 1, &t(3))?;
    tick_demo_user(&mut b)?;
    b.click("Save")?;
    b.wait("!document.querySelector('[role=dialog]')", 10)?;
    // My settings › Reminders: 1 hour before.
    b.go("/app/me")?;
    b.wait("[...document.querySelectorAll('label')].some(l => l.innerText.trim() === '1 hour before')", 10)?;
    b.eval("[...document.querySelectorAll('label')].find(l => l.innerText.trim() === '1 hour before').querySelector('input').click(); true")?;
    let reminder = "navigator.serviceWorker.ready.then(r => r.getNotifications()).then(n => n.some(x => x.tag.startsWith('theo-reminder-') && x.body.includes('Sound check')))";
    b.wait(reminder, 15).map_err(|e| format!("no reminder notification: {e}"))?;
    // The service worker's own way, with the app's notification gone and "shown" forgotten.
    b.eval("navigator.serviceWorker.ready.then(r => r.getNotifications()).then(n => n.forEach(x => x.close())).then(() => caches.open('theo-reminders')).then(c => c.match('/__theo-reminders').then(r => r.json()).then(d => c.put('/__theo-reminders', new Response(JSON.stringify({ entries: d.entries, shown: [] })))))")?;
    b.call("ServiceWorker.enable", serde_json::json!({}))?;
    for _ in 0..25 {
        if !b.sw_registrations.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
        b.eval("true")?;
    }
    let Some((id, _)) = b.sw_registrations.first().cloned() else { return Err("no service worker registration".into()) };
    b.call("ServiceWorker.dispatchPeriodicSyncEvent", serde_json::json!({ "origin": url, "registrationId": id, "tag": "theo-reminders" }))?;
    b.wait(reminder, 15).map_err(|e| format!("the service worker did not show the reminder: {e}"))?;
    Ok(())
}

/// The weekend meeting page: the week with its public talk and study, a place chosen in the
/// dialog, the talk changed to a visiting speaker (which brings a hospitality place), the month,
/// and sending the week.
#[test]
fn the_weekend_meeting_is_planned_and_sent() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1280, 1400)?;
    b.go("/app/meetings/weekend")?;
    b.wait("document.body.innerText.includes('Watchtower Study') && document.body.innerText.includes('Public talk')", 15)
        .map_err(|e| format!("the week is not shown: {e}"))?;
    // Choose the reader in the dialog (the first candidate).
    b.eval("[...document.querySelectorAll('main button')].find(x => x.innerText.toLowerCase().startsWith('reader')).click(); true")?;
    b.wait("!!document.querySelector('[role=dialog] input[type=radio]')", 10)?;
    let reader = b.eval("(() => { const r = [...document.querySelectorAll('[role=dialog] input[type=radio]')].find(i => !i.checked && i.id.indexOf('none') < 0); const name = r.closest('label').innerText.split(String.fromCharCode(10))[0]; r.click(); return name; })()")?;
    let reader = reader.as_str().unwrap_or_default().to_string();
    b.wait("!document.querySelector('[role=dialog]')", 10)?;
    b.wait(&format!("document.body.innerText.includes({reader:?})"), 10).map_err(|e| format!("the reader is not shown: {e}"))?;
    // The talk: a visiting speaker with one of their talks; a hospitality place appears.
    b.click("Talk and speaker")?;
    b.wait("!!document.querySelector('[role=dialog]')", 10)?;
    b.click("Visiting speaker")?;
    b.wait("[...document.querySelectorAll('[role=dialog] select')].length >= 2", 10)?;
    b.eval("(() => { const s = document.querySelectorAll('[role=dialog] select')[0]; s.value = s.options[1].value; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()")?;
    std::thread::sleep(std::time::Duration::from_millis(300));
    // The talk is chosen from a list (the speaker's talks, or all of them).
    let talk = b.eval("(() => { const s = [...document.querySelectorAll('[role=dialog] select')][1]; const o = [...s.options].find(o => o.value !== ''); if (!o) return ''; s.value = o.value; s.dispatchEvent(new Event('change', { bubbles: true })); return o.value; })()")?;
    let talk = talk.as_str().unwrap_or_default().to_string();
    if talk.is_empty() {
        return Err("the list of talks is empty".into());
    }
    std::thread::sleep(std::time::Duration::from_millis(300));
    b.click("Save")?;
    b.wait("!document.querySelector('[role=dialog]')", 10).map_err(|e| format!("the talk was not saved: {e}"))?;
    b.wait(&format!("document.body.innerText.includes('Talk {talk}') && document.body.innerText.toLowerCase().includes('hospitality')"), 10)
        .map_err(|e| format!("the talk or the hospitality place is not shown: {e}"))?;
    // The month lists the meetings.
    b.click("Month")?;
    b.wait("[...document.querySelectorAll('main')].some(m => (m.innerText.match(/Open the week/g) || []).length >= 4)", 10)
        .map_err(|e| format!("the month does not list the meetings: {e}"))?;
    // Send the week.
    b.click("Week")?;
    b.wait("[...document.querySelectorAll('button')].some(x => x.innerText.trim().startsWith('Send ('))", 10)?;
    b.eval("[...document.querySelectorAll('button')].find(x => x.innerText.trim().startsWith('Send (')).click(); true")?;
    b.wait("!!document.querySelector('[role=alertdialog], [role=dialog]')", 10)?;
    b.eval("[...document.querySelectorAll('[role=alertdialog] button, [role=dialog] button')].filter(x => x.innerText.trim() === 'Send').pop().click(); true")?;
    b.wait("document.body.innerText.includes('Sent')", 10).map_err(|e| format!("the week was not sent: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("page errors: {:?}", b.errors));
    }
    Ok(())
}

/// Audio, video and stage: both meetings of the week, a place chosen with the candidates, and the
/// department's duties sent on their own.
#[test]
fn a_department_plans_and_sends_its_duties() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1280, 1400)?;
    b.go("/app/departments/audio-video")?;
    b.wait("document.body.innerText.includes('Midweek meeting') && document.body.innerText.includes('Weekend meeting') && document.body.innerText.includes('Audio')", 15)
        .map_err(|e| format!("the week is not shown: {e}"))?;
    // Next week: choose the video place.
    b.eval("document.querySelector('button[aria-label=\"Next week\"]').click(); true")?;
    std::thread::sleep(std::time::Duration::from_millis(500));
    b.eval("[...document.querySelectorAll('main button')].find(x => x.innerText.toLowerCase().startsWith('video')).click(); true")?;
    b.wait("!!document.querySelector('[role=dialog] input[type=radio]')", 10)?;
    b.eval("[...document.querySelectorAll('[role=dialog] input[type=radio]')].find(i => !i.checked && i.id.indexOf('none') < 0).click(); true")?;
    b.wait("!document.querySelector('[role=dialog]')", 10)?;
    // Send: the button counts the meetings to send.
    b.wait("[...document.querySelectorAll('button')].some(x => x.innerText.trim().startsWith('Send ('))", 10).map_err(|e| format!("nothing to send: {e}"))?;
    b.eval("[...document.querySelectorAll('button')].find(x => x.innerText.trim().startsWith('Send (')).click(); true")?;
    b.wait("!!document.querySelector('[role=alertdialog], [role=dialog]')", 10)?;
    b.eval("[...document.querySelectorAll('[role=alertdialog] button, [role=dialog] button')].filter(x => x.innerText.trim() === 'Send').pop().click(); true")?;
    b.wait("document.body.innerText.includes('sent.')", 10).map_err(|e| format!("not sent: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("page errors: {:?}", b.errors));
    }
    Ok(())
}

/// Cleaning: the month's times from the schedules, and a new schedule (every second Monday, any
/// publisher three at a time).
#[test]
fn cleaning_schedules_give_times() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1280, 1500)?;
    b.go("/app/departments/cleaning")?;
    b.wait("document.body.innerText.includes('After the meetings')", 15).map_err(|e| format!("no cleaning times: {e}"))?;
    b.click("Add a schedule")?;
    b.wait("!!document.querySelector('[role=dialog] input')", 10)?;
    b.type_into("[role=dialog] input[type=text]", 0, "Windows")?;
    b.click("Every few weeks")?;
    std::thread::sleep(std::time::Duration::from_millis(300));
    b.eval("(() => { const s = [...document.querySelectorAll('[role=dialog] select')]; s[0].value = '2'; s[0].dispatchEvent(new Event('change', { bubbles: true })); return true; })()")?;
    std::thread::sleep(std::time::Duration::from_millis(300));
    b.eval("(() => { const s = [...document.querySelectorAll('[role=dialog] select')]; s[1].value = '0'; s[1].dispatchEvent(new Event('change', { bubbles: true })); return true; })()")?;
    b.click("Anyone")?;
    b.click("Save")?;
    b.wait("!document.querySelector('[role=dialog]')", 10).map_err(|e| format!("the schedule was not saved: {e}"))?;
    b.click("Schedules")?;
    b.wait("document.body.innerText.includes('Windows') && document.body.innerText.includes('Every 2 weeks on')", 10).map_err(|e| format!("the schedule is not listed: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("page errors: {:?}", b.errors));
    }
    Ok(())
}

/// Maintenance: tasks by category, an overdue task; its person reports from My assignments (a
/// note is required when not finished), and a done report moves a repeating task to its next
/// date.
#[test]
fn a_maintenance_task_is_reported_from_my_assignments() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1280, 1400)?;
    b.go("/app/departments/maintenance")?;
    b.wait("document.body.innerText.includes('Safety') && document.body.innerText.includes('Check the fire extinguishers') && document.body.innerText.includes('Overdue since')", 15)
        .map_err(|e| format!("the tasks are not shown: {e}"))?;
    b.go("/app/me/assignments")?;
    b.wait("document.body.innerText.includes('Maintenance tasks')", 10).map_err(|e| format!("no maintenance card: {e}"))?;
    b.eval("[...document.querySelectorAll('main button')].find(x => x.innerText.includes('Check the fire extinguishers')).click(); true")?;
    b.wait("!!document.querySelector('[role=dialog] textarea')", 10)?;
    // Not finished without a note: refused.
    b.click("I could not finish it")?;
    b.click("Save")?;
    b.wait("!!document.querySelector('[role=dialog]') && document.body.innerText.includes('Say what is missing')", 10).map_err(|e| format!("a missing note was accepted: {e}"))?;
    // Done.
    b.click("I did it")?;
    b.click("Save")?;
    b.wait("!document.querySelector('[role=dialog]')", 10)?;
    // It repeats every 180 days: done now, it is due again later and no longer overdue.
    b.go("/app/departments/maintenance")?;
    b.wait("document.body.innerText.includes('Check the fire extinguishers') && !document.body.innerText.includes('Overdue since') && document.body.innerText.includes('Due on')", 10)
        .map_err(|e| format!("the task is still overdue: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("page errors: {:?}", b.errors));
    }
    Ok(())
}

/// Assigning a territory chooses the publisher with search and filters, like other assignments.
#[test]
fn a_territory_is_assigned_with_the_people_filters() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1280, 1400)?;
    let mut found = false;
    for id in 1..=12 {
        b.go(&format!("/app/ministry/territories/{id}"))?;
        std::thread::sleep(std::time::Duration::from_millis(300));
        if b.eval("[...document.querySelectorAll('main button')].some(x => x.innerText.trim().startsWith('Assign'))")?.as_bool() == Some(true) {
            found = true;
            break;
        }
    }
    if !found {
        return Err("no available territory".into());
    }
    b.eval("[...document.querySelectorAll('main button')].find(x => x.innerText.trim().startsWith('Assign')).click(); true")?;
    b.wait("!!document.querySelector('[role=dialog] input[type=search]')", 10).map_err(|e| format!("no search in the assign dialog: {e}"))?;
    let before = b.eval("document.querySelectorAll('[role=dialog] input[type=radio]').length")?.as_u64().unwrap_or(0);
    b.type_into("[role=dialog] input[type=search]", 0, "Garcia")?;
    std::thread::sleep(std::time::Duration::from_millis(400));
    let after = b.eval("document.querySelectorAll('[role=dialog] input[type=radio]').length")?.as_u64().unwrap_or(0);
    if !(after > 0 && after < before) {
        return Err(format!("the search did not narrow the list: {before} to {after}"));
    }
    b.eval("document.querySelector('[role=dialog] input[type=radio]').click(); true")?;
    b.eval("[...document.querySelectorAll('[role=dialog] button')].filter(x => x.innerText.trim() === 'Assign').pop().click(); true")?;
    b.wait("!document.querySelector('[role=dialog]')", 10).map_err(|e| format!("not assigned: {e}"))?;
    b.wait("document.body.innerText.includes('Garcia')", 10)?;
    Ok(())
}

/// The home widgets use real data: this week's duties with the people of the plan, and the
/// attendance averages written on the bars.
#[test]
fn home_widgets_show_real_duties_and_attendance_numbers() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1440, 2200)?;
    let duties = b.eval("(() => { const w = [...document.querySelectorAll('[data-placed]')].find(w => w.innerText.startsWith('Duties this week')); return w ? w.innerText : ''; })()")?;
    let duties = duties.as_str().unwrap_or_default().to_string();
    if !duties.contains("Audio, video and stage") || duties.contains("J. Smith") {
        return Err(format!("the duties widget is not the plan: {duties:?}"));
    }
    let numbers = b.eval("(() => { const w = [...document.querySelectorAll('[data-placed]')].find(w => w.innerText.startsWith('Meeting attendance')); if (!w) return -1; return [...w.querySelectorAll('span')].filter(s => s.innerText.trim() !== '' && !isNaN(Number(s.innerText.trim()))).length; })()")?;
    if numbers.as_i64().unwrap_or(0) < 1 {
        return Err(format!("no numbers on the attendance bars ({numbers})"));
    }
    Ok(())
}

/// Each department exports its months (duties, cleaning) or its tasks (maintenance): the dialog
/// counts what will be in the file.
#[test]
fn departments_export_their_schedules() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1280, 1200)?;
    for page in ["audio-video", "attendants", "microphones", "cleaning", "maintenance"] {
        b.go(&format!("/app/departments/{page}"))?;
        std::thread::sleep(std::time::Duration::from_millis(600));
        b.click("Export")?;
        b.wait("!!document.querySelector('[role=dialog]')", 10)?;
        let lines = b.eval("(() => { const m = document.querySelector('[role=dialog]').innerText.match(/([0-9]+) lines?/); return m ? Number(m[1]) : 0; })()")?;
        if lines.as_u64().unwrap_or(0) == 0 {
            return Err(format!("{page}: nothing to export"));
        }
        b.click("Cancel")?;
        b.wait("!document.querySelector('[role=dialog]')", 10)?;
    }
    if !b.errors.is_empty() {
        return Err(format!("page errors: {:?}", b.errors));
    }
    Ok(())
}

/// Public talks: the built-in titles, search, and a congregation's own title.
#[test]
fn public_talks_have_titles_that_can_be_changed() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1280, 1400)?;
    b.go("/app/meetings/talks")?;
    b.wait("document.body.innerText.includes('No. 1 · How Well Do You Know God?')", 15).map_err(|e| format!("no built-in titles: {e}"))?;
    b.type_into("main input[type=search]", 0, "Survivor")?;
    std::thread::sleep(std::time::Duration::from_millis(400));
    let shown = b.eval("document.querySelectorAll('main li, main [role=listitem], main button').length")?;
    if !b.eval("document.body.innerText.includes('No. 2 · Will You Be a Survivor') && !document.body.innerText.includes('No. 1 · How Well')")?.as_bool().unwrap_or(false) {
        return Err(format!("the search did not narrow the list ({shown})"));
    }
    b.eval("[...document.querySelectorAll('main button')].find(x => x.innerText.includes('No. 2 ·')).click(); true")?;
    b.wait("!!document.querySelector('[role=dialog] input')", 10)?;
    b.type_into("[role=dialog] input[type=text]", 0, "Our congregation's title")?;
    b.click("Save")?;
    b.wait("!document.querySelector('[role=dialog]')", 10)?;
    // The search still says "Survivor": look for the new title.
    b.type_into("main input[type=search]", 0, "congregation's title")?;
    b.wait("document.body.innerText.includes(\"No. 2 · Our congregation's title\") && document.body.innerText.includes('own title')", 10)
        .map_err(|e| format!("the title was not saved: {e}"))?;
    Ok(())
}

/// Weekend meeting: the talk with its number and title, the closing prayer decided per week, and
/// the main Watchtower conductor in the settings.
#[test]
fn the_weekend_talk_has_a_title_and_the_prayer_is_per_week() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size(1280, 1600)?;
    b.go("/app/meetings/weekend")?;
    b.wait("/No\\. [0-9]+ · /.test(document.body.innerText)", 15).map_err(|e| format!("the talk has no title: {e}"))?;
    // The speaker stays and prays this week: the closing prayer is by him.
    b.wait("document.body.innerText.includes('The speaker says the closing prayer')", 10)?;
    b.eval("[...document.querySelectorAll('label')].find(l => l.innerText.includes('The speaker says the closing prayer')).querySelector('input').click(); true")?;
    b.wait("document.body.innerText.includes('By the speaker')", 10).map_err(|e| format!("the switch did not change the prayer: {e}"))?;
    b.eval("[...document.querySelectorAll('label')].find(l => l.innerText.includes('The speaker says the closing prayer')).querySelector('input').click(); true")?;
    b.wait("!document.body.innerText.includes('By the speaker')", 10)?;
    // Settings: the main conductor.
    b.click("Settings")?;
    b.wait("document.body.innerText.includes('Main Watchtower conductor')", 10).map_err(|e| format!("no main conductor setting: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("page errors: {:?}", b.errors));
    }
    Ok(())
}


/// The notice board: the home card shows the announcements (an administrator also the one not
/// public yet), and a new one with a photo is added on its page; the photo is stored and shown.
#[test]
fn an_announcement_with_a_photo_is_posted() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.wait("document.querySelector('main').innerText.includes('Kingdom Hall cleaning day') && document.querySelector('main').innerText.includes('Not public yet')", 15)
        .map_err(|e| format!("the home page has no announcements: {e}"))?;
    b.click("See all")?;
    b.wait("location.pathname.endsWith('/meetings/announcements')", 10)?;
    b.click("Add announcement")?;
    b.wait("!!document.querySelector('[role=dialog] input')", 10)?;
    b.type_into("[role=dialog] input", 0, "Garden party")?;
    // A small photo, chosen as a user would (the file input's change event).
    b.eval(
        r#"(async () => {
            const c = document.createElement('canvas'); c.width = 40; c.height = 30;
            const x = c.getContext('2d'); x.fillStyle = '#3a7'; x.fillRect(0, 0, 40, 30);
            const blob = await new Promise(r => c.toBlob(r, 'image/png'));
            const dt = new DataTransfer(); dt.items.add(new File([blob], 'garden.png', { type: 'image/png' }));
            const input = document.querySelector('[role=dialog] input[type=file]');
            input.files = dt.files; input.dispatchEvent(new Event('change', { bubbles: true }));
            return true;
        })()"#,
    )?;
    b.wait("document.querySelector('[role=dialog]').innerText.includes('garden.png') && !!document.querySelector('[role=dialog] img[src^=\"data:image/png\"]')", 10)
        .map_err(|e| format!("the chosen photo is not shown: {e}"))?;
    b.eval("[...document.querySelectorAll('[role=dialog] button')].find(e => e.innerText.trim() === 'Save').click(); true")?;
    b.wait("!document.querySelector('[role=dialog]') && document.querySelector('main').innerText.includes('Garden party')", 10)
        .map_err(|e| format!("the announcement was not saved: {e}"))?;
    b.wait("!!document.querySelector('main img[src^=\"data:image/png\"]')", 10).map_err(|e| format!("the stored photo is not shown: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    Ok(())
}

/// An announcement with a PDF: its first page is the preview in the form and on the card, and
/// the file opens over the whole screen with its pages drawn by the app (D-101), also where the
/// browser has no PDF viewer.
#[test]
fn an_announcement_pdf_shows_its_pages() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.go("/app/meetings/announcements")?;
    b.click("Add announcement")?;
    b.wait("!!document.querySelector('[role=dialog] input')", 10)?;
    b.type_into("[role=dialog] input", 0, "Cleaning rota")?;
    // A one-page PDF with a square, built here with its cross-reference table.
    b.eval(
        r#"(() => {
            const objs = ['<< /Type /Catalog /Pages 2 0 R >>', '<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
                '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Contents 4 0 R >>'];
            const stream = '0 0 0 rg 10 10 50 50 re f';
            let out = '%PDF-1.4\n'; const offs = [];
            objs.forEach((o, i) => { offs.push(out.length); out += (i + 1) + ' 0 obj\n' + o + '\nendobj\n'; });
            offs.push(out.length); out += '4 0 obj\n<< /Length ' + stream.length + ' >>\nstream\n' + stream + '\nendstream\nendobj\n';
            const xref = out.length; out += 'xref\n0 5\n0000000000 65535 f \n';
            offs.forEach(o => { out += String(o).padStart(10, '0') + ' 00000 n \n'; });
            out += 'trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n' + xref + '\n%%EOF\n';
            const dt = new DataTransfer(); dt.items.add(new File([out], 'rota.pdf', { type: 'application/pdf' }));
            const input = document.querySelector('[role=dialog] input[type=file]');
            input.files = dt.files; input.dispatchEvent(new Event('change', { bubbles: true }));
            return true;
        })()"#,
    )?;
    b.wait("document.querySelector('[role=dialog]').innerText.includes('rota.pdf') && !!document.querySelector('[role=dialog] img[src^=\"data:image/png\"]')", 15)
        .map_err(|e| format!("the PDF has no preview in the form: {e}"))?;
    b.eval("[...document.querySelectorAll('[role=dialog] button')].find(e => e.innerText.trim() === 'Save').click(); true")?;
    b.wait("!document.querySelector('[role=dialog]') && document.querySelector('main').innerText.includes('Cleaning rota') && !!document.querySelector('main img[alt=\"rota.pdf\"]')", 15)
        .map_err(|e| format!("the card has no preview: {e}"))?;
    b.eval("document.querySelector('main button[title=\"rota.pdf\"]').click(); true")?;
    b.wait("!!document.querySelector('[role=dialog][aria-label=\"rota.pdf\"] img[src^=\"data:image/png\"]') && document.querySelector('[role=dialog]').innerText.includes('1 page')", 15)
        .map_err(|e| format!("the viewer does not show the page: {e}"))?;
    b.eval("document.querySelector('[role=dialog] button[aria-label=\"Close\"]').click(); true")?;
    b.wait("!document.querySelector('[role=dialog]')", 10).map_err(|e| format!("the viewer does not close: {e}"))?;
    // Closed with Close: its step in the history is gone again.
    b.wait("!(history.state && history.state.theoLayer)", 5).map_err(|e| format!("closing the viewer left a history step: {e}"))?;
    // *Back* (Android's back, a mouse's back button) closes the viewer and stays on the page.
    b.eval("document.querySelector('main button[title=\"rota.pdf\"]').click(); true")?;
    b.wait("!!document.querySelector('[role=dialog][aria-label=\"rota.pdf\"]') && !!(history.state && history.state.theoLayer)", 15)?;
    b.eval("history.back(); true")?;
    b.wait("!document.querySelector('[role=dialog]')", 10).map_err(|e| format!("back does not close the viewer: {e}"))?;
    std::thread::sleep(std::time::Duration::from_millis(600));
    b.wait("location.pathname.endsWith('/meetings/announcements') && document.querySelector('main').innerText.includes('Cleaning rota')", 5)
        .map_err(|e| format!("back left the page: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    Ok(())
}

/// Sheets on a phone behave like the system's: *back* closes them (not the page under them), a
/// form pulled down by its title springs back (what was typed stays), and Cancel leaves no step in
/// the history.
#[test]
fn back_closes_a_sheet_and_a_form_springs_back() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.size_phone(390, 844)?;
    b.call("Emulation.setTouchEmulationEnabled", serde_json::json!({ "enabled": true, "maxTouchPoints": 5 }))?;
    b.go("/app/me/absences")?;
    b.wait("[...document.querySelectorAll('button')].some(e => e.innerText.trim() === 'Add absence')", 10)?;
    b.click("Add absence")?;
    b.wait("!!document.querySelector('[role=dialog] h2') && !!(history.state && history.state.theoLayer)", 10)?;
    // Pull the form down by its title, 200 px.
    let at = b.eval("(() => { const r = document.querySelector('[role=dialog] h2').getBoundingClientRect(); return [r.x + 20, r.y + r.height / 2]; })()")?;
    let (x, y) = (at[0].as_f64().unwrap_or(0.0), at[1].as_f64().unwrap_or(0.0));
    b.call("Input.dispatchTouchEvent", serde_json::json!({ "type": "touchStart", "touchPoints": [{ "x": x, "y": y }] }))?;
    for step in 1..=10 {
        b.call("Input.dispatchTouchEvent", serde_json::json!({ "type": "touchMove", "touchPoints": [{ "x": x, "y": y + 20.0 * step as f64 }] }))?;
    }
    b.call("Input.dispatchTouchEvent", serde_json::json!({ "type": "touchEnd", "touchPoints": [] }))?;
    std::thread::sleep(std::time::Duration::from_millis(500));
    b.wait("!!document.querySelector('[role=dialog] h2')", 2).map_err(|e| format!("a pulled form closed: {e}"))?;
    // Back closes the form and stays on My absences.
    b.eval("history.back(); true")?;
    b.wait("!document.querySelector('[role=dialog]')", 10).map_err(|e| format!("back does not close the sheet: {e}"))?;
    std::thread::sleep(std::time::Duration::from_millis(600));
    b.wait("location.pathname.endsWith('/me/absences')", 5).map_err(|e| format!("back left the page: {e}"))?;
    // Cancel: no step is left behind.
    b.click("Add absence")?;
    b.wait("!!document.querySelector('[role=dialog] h2')", 10)?;
    b.eval("[...document.querySelectorAll('[role=dialog] button')].find(e => e.innerText.trim() === 'Cancel').click(); true")?;
    b.wait("!document.querySelector('[role=dialog]') && !(history.state && history.state.theoLayer)", 10)
        .map_err(|e| format!("Cancel left a history step: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    Ok(())
}

/// My absences: from the shortcuts on the home page, a person adds an absence of their own.
#[test]
fn a_person_adds_their_own_absence() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    b.click("My absences")?;
    b.wait("location.pathname.endsWith('/me/absences')", 10)?;
    b.click("Add absence")?;
    b.wait("document.querySelectorAll('[role=dialog] input[type=date]').length === 2", 10)?;
    b.type_into("[role=dialog] input[type=date]", 0, "2030-05-04")?;
    b.type_into("[role=dialog] input[type=date]", 1, "2030-05-06")?;
    b.eval("[...document.querySelectorAll('[role=dialog] button')].find(e => e.innerText.trim() === 'Save').click(); true")?;
    b.wait("!document.querySelector('[role=dialog]') && /2030/.test(document.querySelector('main').innerText)", 10)
        .map_err(|e| format!("the absence was not added: {e}"))?;
    if !b.errors.is_empty() {
        return Err(format!("JavaScript errors: {:?}", b.errors));
    }
    Ok(())
}
