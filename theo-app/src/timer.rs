//! The ministry timer: counts the time of today's ministry (My ministry, and its home widget).
//!
//! It keeps the moment it was started, not a running count, so it goes on counting while the
//! app is closed, and survives restarts. Kept on this device, per user and congregation; nothing
//! of it is shared. "Add to today" adds the counted minutes to today's log and starts again at 0.
//!
//! A timer left running stops by itself after [`MAX_RUN`]. While it has time, the web app shows a
//! notification with *Pause*/*Resume*, *Log* and *Delete* ([`notify`]); the service worker
//! passes a button to the open app ([`listen`]) or opens `/app/me/ministry/timer/<action>`.

use crate::state::AppState;
use dioxus::prelude::*;
use theo_i18n::tr;

/// A running timer stops by itself after this long (seconds): a forgotten timer does not count
/// for days.
pub const MAX_RUN: u64 = 24 * 3600;

/// Bumped on every change of the timer, so whatever shows it reads it again (also changes from
/// the notification).
pub static CHANGES: GlobalSignal<u32> = Signal::global(|| 0);

/// A paused or running timer: seconds counted before, and since when it runs (seconds since
/// 1970), if it runs. `auto_stopped`: it was stopped by itself after [`MAX_RUN`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timer {
    pub banked: u64,
    pub running_since: Option<u64>,
    pub auto_stopped: bool,
}

impl Timer {
    /// The timer at `now`: running for [`MAX_RUN`] or more, it is stopped at that point.
    pub fn settled(self, now: u64) -> Timer {
        match self.running_since {
            Some(since) if now.saturating_sub(since) >= MAX_RUN => Timer { banked: self.banked + MAX_RUN, running_since: None, auto_stopped: true },
            _ => self,
        }
    }

    /// Seconds counted at `now`.
    pub fn seconds(&self, now: u64) -> u64 {
        self.banked + self.running_since.map(|s| now.saturating_sub(s)).unwrap_or(0)
    }

    pub fn running(&self) -> bool {
        self.running_since.is_some()
    }

    pub fn start(self, now: u64) -> Timer {
        if self.running() { self } else { Timer { running_since: Some(now), auto_stopped: false, ..self } }
    }

    pub fn pause(self, now: u64) -> Timer {
        Timer { banked: self.seconds(now), running_since: None, auto_stopped: false }
    }

    fn to_text(self) -> String {
        format!("{} {} {}", self.banked, self.running_since.unwrap_or(0), u8::from(self.auto_stopped))
    }

    fn parse(text: &str) -> Timer {
        let mut parts = text.split_whitespace().map(|p| p.parse::<u64>().unwrap_or(0));
        let banked = parts.next().unwrap_or(0);
        let since = parts.next().unwrap_or(0);
        let auto_stopped = parts.next().unwrap_or(0) == 1;
        Timer { banked, running_since: (since > 0).then_some(since), auto_stopped }
    }
}

/// `1:05:09` (hours, minutes, seconds).
pub fn clock(seconds: u64) -> String {
    format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
}

fn key(state: &AppState) -> Option<String> {
    let user = state.account()?.username;
    let congregation = state.unlocked.peek().clone()?;
    Some(format!("theo-manager.timer.{user}.{congregation}"))
}

/// The timer of the signed-in user in the open congregation (stopped if it ran [`MAX_RUN`]).
pub fn load(state: &AppState) -> Timer {
    let stored = key(state).and_then(|k| crate::platform::device_get(&k)).map(|t| Timer::parse(&t)).unwrap_or_default();
    let now = stored.settled(crate::platform::now_secs());
    if now != stored {
        write(state, now);
        notify(state);
    }
    now
}

fn write(state: &AppState, t: Timer) {
    if let Some(k) = key(state) {
        let text = (t != Timer::default()).then(|| t.to_text());
        crate::platform::device_set(&k, text.as_deref());
    }
}

/// Saves the timer, and shows the change (widgets, notification).
pub fn save(state: &AppState, t: Timer) {
    write(state, t);
    *CHANGES.write() += 1;
    notify(state);
}

/// Starts the timer (if it is not running).
pub fn start(state: &AppState) {
    save(state, load(state).start(crate::platform::now_secs()));
}

pub fn pause(state: &AppState) {
    save(state, load(state).pause(crate::platform::now_secs()));
}

/// Deletes what the timer counted (nothing is added to the log).
pub fn reset(state: &AppState) {
    save(state, Timer::default());
}

/// A button of the notification: "pause", "resume", "log" or "delete". The text for a message,
/// if any.
pub fn act(state: &mut AppState, action: &str) -> Result<Option<String>, String> {
    match action {
        "pause" => pause(state),
        "resume" => start(state),
        "delete" => reset(state),
        "log" => {
            let me = state.me().ok_or_else(|| tr("reports-not-linked-title"))?;
            let minutes = add_to_today(state, me)?;
            return Ok(Some(tr!("reports-timer-added", time = crate::ministry::hm(minutes))));
        }
        _ => {}
    }
    Ok(None)
}

/// The notification's tag: one timer notification at a time.
const TAG: &str = "theo-timer";

/// Shows, changes or closes the timer's notification (web app with a service worker; the
/// browser asks for permission the first time). Nothing elsewhere.
pub fn notify(state: &AppState) {
    let t = load_quiet(state);
    let now = crate::platform::now_secs();
    let seconds = t.seconds(now);
    let script = if seconds == 0 && !t.running() {
        format!("const r = await (navigator.serviceWorker ? navigator.serviceWorker.getRegistration() : null); if (r) (await r.getNotifications({{ tag: {TAG:?} }})).forEach((n) => n.close()); return true;")
    } else {
        let body = if t.running() {
            tr!("reports-timer-notification-running", time = clock(seconds))
        } else if t.auto_stopped {
            tr!("reports-timer-notification-auto", time = clock(seconds))
        } else {
            tr!("reports-timer-notification-paused", time = clock(seconds))
        };
        // Chrome shows two buttons: the most used first (the notification itself opens the app).
        let first = if t.running() { ("pause", tr("reports-timer-pause")) } else { ("resume", tr("reports-timer-resume")) };
        let actions: Vec<serde_json::Value> = [first, ("log", tr("reports-timer-log")), ("delete", tr("reports-timer-delete"))]
            .iter()
            .map(|(a, title)| serde_json::json!({ "action": a, "title": title }))
            .collect();
        let options = serde_json::json!({
            "tag": TAG,
            "body": body,
            "actions": actions,
            "silent": true,
            "renotify": false,
            "requireInteraction": true,
            "timestamp": t.running_since.map(|s| s * 1000),
        });
        let title = serde_json::Value::from(tr("reports-timer"));
        format!(
            "if (!('serviceWorker' in navigator) || !('Notification' in window)) return false;
             if (Notification.permission === 'default') await Notification.requestPermission();
             if (Notification.permission !== 'granted') return false;
             const r = await navigator.serviceWorker.getRegistration();
             if (!r) return false;
             await r.showNotification({title}, {options});
             return true;"
        )
    };
    dioxus::core::spawn_forever(async move {
        let _ = document::eval(&script).await;
    });
}

/// The stored timer without stopping it (for [`notify`], called from [`load`]).
fn load_quiet(state: &AppState) -> Timer {
    key(state).and_then(|k| crate::platform::device_get(&k)).map(|t| Timer::parse(&t)).unwrap_or_default()
}

/// Receives the notification's buttons while the app is open (the service worker sends them
/// here). Call once, in the signed-in layout.
pub fn listen(mut state: AppState) {
    spawn(async move {
        let mut page = document::eval(
            // One listener at a time: the layout mounts again after every lock and unlock.
            "if (navigator.serviceWorker) {
               if (window.theoTimerListener) navigator.serviceWorker.removeEventListener('message', window.theoTimerListener);
               window.theoTimerListener = (e) => { if (e.data && typeof e.data.theoTimer === 'string') dioxus.send(e.data.theoTimer); };
               navigator.serviceWorker.addEventListener('message', window.theoTimerListener);
             }
             await new Promise(() => {});",
        );
        while let Ok(action) = page.recv::<String>().await {
            if let Err(e) = act(&mut state, &action) {
                dioxus::logger::tracing::warn!("the timer notification's {action} failed: {e}");
            }
        }
    });
}

/// Adds the counted whole minutes to today's log of `person` and starts again at 0. Returns the
/// minutes added.
pub fn add_to_today(state: &mut AppState, person: u32) -> Result<u32, String> {
    let minutes = (load(state).seconds(crate::platform::now_secs()) / 60) as u32;
    if minutes > 0 {
        let today = crate::people::today_iso();
        let day = state.directory().ministry_day(person, &today).cloned();
        let (m, c, s, n) = day.map(|d| (d.minutes, d.credit_minutes, d.studies, d.note.unwrap_or_default())).unwrap_or_default();
        state.update_directory(|d| d.save_ministry_day(person, &today, m + minutes, c, s, &n))?;
    }
    reset(state);
    Ok(minutes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_while_running_and_keeps_what_was_counted() {
        let t = Timer::default().start(1_000);
        assert_eq!(t.seconds(1_065), 65);
        let t = t.pause(1_065);
        assert_eq!(t.seconds(9_999), 65);
        let t = t.start(2_000);
        assert_eq!(t.seconds(2_010), 75);
        assert_eq!(Timer::parse(&t.to_text()), t);
        assert_eq!(clock(3_909), "1:05:09");
    }

    #[test]
    fn a_forgotten_timer_stops_after_a_day() {
        let t = Timer { banked: 600, running_since: Some(1_000), auto_stopped: false };
        assert_eq!(t.settled(1_000 + MAX_RUN - 1), t);
        let stopped = t.settled(1_000 + MAX_RUN + 5_000);
        assert_eq!(stopped, Timer { banked: 600 + MAX_RUN, running_since: None, auto_stopped: true });
        assert_eq!(Timer::parse(&stopped.to_text()), stopped);
        // Started again, it is no longer "stopped by itself".
        assert!(!stopped.start(2_000_000).auto_stopped);
        // Older texts (two numbers) still read.
        assert_eq!(Timer::parse("60 0"), Timer { banked: 60, running_since: None, auto_stopped: false });
    }
}
