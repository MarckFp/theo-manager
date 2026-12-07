//! Reminders of my assignments (*My settings › Reminders*, model in `theo_core::reminders`).
//!
//! Which reminders a user wants is kept on this device (each device asks for its own permission
//! to notify). While the app is open it works out the reminders every minute and shows the ones
//! that are due ([`run`]); opened later, it shows what came due meanwhile, as long as the
//! assignment has not started (and for 12 hours at most). It also leaves the list to the service
//! worker, which shows due reminders when the browser wakes it with the app closed (*periodic
//! background sync*: only the installed web app in Chrome and Edge, at times the browser chooses).
//! That list is on this device only, readable without the congregation's key: the kind, day,
//! time and details of the user's own assignments.

pub use theo_core::reminders::*;

use crate::state::AppState;
use dioxus::prelude::*;
use theo_i18n::tr;

fn key(state: &AppState) -> Option<String> {
    state.account().map(|a| format!("theo-manager.reminders.{}", a.username))
}

/// The reminders the signed-in user chose on this device.
pub fn chosen(state: &AppState) -> Vec<Reminder> {
    key(state).and_then(|k| crate::platform::device_get(&k)).map(|t| parse_list(&t)).unwrap_or_default()
}

/// Keeps the choice and works out the reminders again. Turning the first one on asks for the
/// permission to notify (call it from a click).
pub fn set_chosen(state: &AppState, list: &[Reminder]) {
    if let Some(k) = key(state) {
        let text = list_text(list);
        crate::platform::device_set(&k, (!text.is_empty()).then_some(text.as_str()));
    }
    if !list.is_empty() {
        dioxus::dioxus_core::spawn_forever(async {
            let _ = document::eval("if ('Notification' in window && Notification.permission === 'default') await Notification.requestPermission(); return true;").await;
        });
    }
    refresh(state);
}

/// The page's side: keeps the list for the service worker (Cache Storage), shows the due
/// reminders that were not shown yet, and asks the browser to wake the service worker now and
/// then. `{plan}` is the list as JSON. The service worker has the same steps
/// (`scripts/web-postbuild.py`).
const DELIVER: &str = r#"
if (typeof caches === 'undefined') return false;
const plan = {plan};
const cache = await caches.open('theo-reminders');
const old = await cache.match('/__theo-reminders');
const shown = new Set(old ? ((await old.json()).shown || []) : []);
const now = Date.now();
const reg = navigator.serviceWorker ? await navigator.serviceWorker.getRegistration() : null;
const allowed = typeof Notification !== 'undefined' && Notification.permission === 'granted';
for (const e of plan) {
  const at = new Date(e.at).getTime(), until = new Date(e.until).getTime();
  if (allowed && at <= now && now < until && now - at < 12 * 3600 * 1000 && !shown.has(e.id)) {
    shown.add(e.id);
    const options = { tag: 'theo-reminder-' + e.id, body: e.body, timestamp: at };
    if (reg) await reg.showNotification(e.title, options); else new Notification(e.title, options);
  }
}
const keep = [...shown].filter((id) => plan.some((e) => e.id === id));
await cache.put('/__theo-reminders', new Response(JSON.stringify({ entries: plan, shown: keep })));
if (reg && 'periodicSync' in reg) {
  try {
    if (plan.length === 0) await reg.periodicSync.unregister('theo-reminders');
    else if ((await navigator.permissions.query({ name: 'periodic-background-sync' })).state === 'granted')
      await reg.periodicSync.register('theo-reminders', { minInterval: 3600 * 1000 });
  } catch (e) {}
}
return true;
"#;

/// Works out the user's reminders, keeps them for the service worker and shows the due ones.
pub fn refresh(state: &AppState) {
    let plan = match (state.me(), chosen(state)) {
        (Some(me), list) if !list.is_empty() => {
            let prefs = state.preferences();
            let today = crate::people::today_iso();
            let assignments = state.directory().my_assignments(me, &today);
            theo_core::reminders::plan(&assignments, &list, &format!("{today}T00:00"))
                .into_iter()
                .map(|d| {
                    let a = &d.assignment;
                    let mut when = crate::people::parse_date(&a.date).map(|ymd| prefs.format_date(ymd)).unwrap_or_else(|| a.date.clone());
                    if let Some(t) = &a.time {
                        when = format!("{when} · {}", prefs.format_hhmm(t));
                    }
                    serde_json::json!({
                        "id": d.id,
                        "at": d.at,
                        "until": d.until,
                        "title": tr!("settings-reminder-title", what = a.kind.label()),
                        "body": format!("{when} · {}", a.detail),
                    })
                })
                .collect::<Vec<_>>()
        }
        _ => Vec::new(),
    };
    let script = DELIVER.replace("{plan}", &serde_json::Value::from(plan).to_string());
    dioxus::dioxus_core::spawn_forever(async move {
        let _ = document::eval(&script).await;
    });
}

/// Every minute while the app is open (the signed-in layout): due reminders show.
pub fn run(state: AppState) {
    spawn(async move {
        loop {
            refresh(&state);
            theo_ui::sleep(std::time::Duration::from_secs(60)).await;
        }
    });
}
