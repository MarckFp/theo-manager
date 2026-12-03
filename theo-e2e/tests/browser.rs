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
    b.wait("document.querySelectorAll('form input').length >= 2", 90)?;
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
#[test]
fn every_page_opens_with_its_texts() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    open_demo(&mut b, &url)?;
    let pages = [
        "/app",
        "/app/me",
        "/app/me/ministry",
        "/app/me/assignments",
        "/app/settings",
        "/app/users/all",
        "/app/users/all/new",
        "/app/users/all/3",
        "/app/users/privileges",
        "/app/users/absences",
        "/app/users/permissions",
        "/app/users/moved-away",
        "/app/meetings/midweek",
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
    Ok(())
}

/// A new account on this device creates a Local congregation (stored in the browser) and adds
/// a person to it.
#[test]
fn a_local_account_creates_a_congregation() -> Result<(), String> {
    let Some(url) = site() else { return Ok(()) };
    let url = url?;
    let mut b = Browser::launch("en-US")?;
    b.open(&format!("{url}/signup"))?;
    b.wait("document.querySelectorAll('form input').length >= 4", 90)?;
    let n = b.eval("document.querySelectorAll('form input').length")?.as_u64().unwrap_or(4) as usize;
    let first = n - 4;
    b.type_into("form input", first, "Lena Local")?;
    b.type_into("form input", first + 1, "lena-local")?;
    b.type_into("form input", first + 2, "correct-horse-battery-staple-91")?;
    b.type_into("form input", first + 3, "correct-horse-battery-staple-91")?;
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
    first.wait("document.querySelectorAll('form input').length >= 4", 90)?;
    first.click("Cloud")?;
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
    second.wait("document.querySelectorAll('form input').length >= 2", 90)?;
    second.click("Cloud")?;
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

    // 2. A new account on another device creates its congregation from that file.
    let mut b = Browser::launch("en-US")?;
    b.open(&format!("{url}/signup"))?;
    b.wait("document.querySelectorAll('form input').length >= 4", 90)?;
    let n = b.eval("document.querySelectorAll('form input').length")?.as_u64().unwrap_or(4) as usize;
    let first = n - 4;
    b.type_into("form input", first, "Ivo Import")?;
    b.type_into("form input", first + 1, "ivo-import")?;
    b.type_into("form input", first + 2, "correct-horse-battery-staple-91")?;
    b.type_into("form input", first + 3, "correct-horse-battery-staple-91")?;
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
