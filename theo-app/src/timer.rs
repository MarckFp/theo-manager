//! The ministry timer: counts the time of today's ministry (My ministry, and its home widget).
//!
//! It keeps the moment it was started, not a running count, so it goes on counting while the
//! app is closed, and survives restarts. Kept on this device, per user and congregation; nothing
//! of it is shared. "Add to today" adds the counted minutes to today's log and starts again at 0.

use crate::state::AppState;
use dioxus::prelude::ReadableExt;

/// A paused or running timer: seconds counted before, and since when it runs (seconds since
/// 1970), if it runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timer {
    pub banked: u64,
    pub running_since: Option<u64>,
}

impl Timer {
    /// Seconds counted at `now`.
    pub fn seconds(&self, now: u64) -> u64 {
        self.banked + self.running_since.map(|s| now.saturating_sub(s)).unwrap_or(0)
    }

    pub fn running(&self) -> bool {
        self.running_since.is_some()
    }

    pub fn start(self, now: u64) -> Timer {
        if self.running() { self } else { Timer { running_since: Some(now), ..self } }
    }

    pub fn pause(self, now: u64) -> Timer {
        Timer { banked: self.seconds(now), running_since: None }
    }

    fn to_text(self) -> String {
        format!("{} {}", self.banked, self.running_since.unwrap_or(0))
    }

    fn parse(text: &str) -> Timer {
        let mut parts = text.split_whitespace().map(|p| p.parse::<u64>().unwrap_or(0));
        let banked = parts.next().unwrap_or(0);
        let since = parts.next().unwrap_or(0);
        Timer { banked, running_since: (since > 0).then_some(since) }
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

/// The timer of the signed-in user in the open congregation.
pub fn load(state: &AppState) -> Timer {
    key(state).and_then(|k| crate::platform::device_get(&k)).map(|t| Timer::parse(&t)).unwrap_or_default()
}

pub fn save(state: &AppState, t: Timer) {
    if let Some(k) = key(state) {
        let text = (t != Timer::default()).then(|| t.to_text());
        crate::platform::device_set(&k, text.as_deref());
    }
}

/// Starts the timer (if it is not running).
pub fn start(state: &AppState) {
    save(state, load(state).start(crate::platform::now_secs()));
}

pub fn pause(state: &AppState) {
    save(state, load(state).pause(crate::platform::now_secs()));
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
    save(state, Timer::default());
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
}
