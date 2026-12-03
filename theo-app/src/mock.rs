//! ⚠️ MOCK helpers and sample data. Replaced by `theo-crypto` (passphrases, zxcvbn) and real
//! module data in later phases. Nothing here is cryptographically secure.

use theo_i18n::tr;
use theo_ui::{ChartPoint, Icon, ListEntry, WidgetLayout};

pub const DEMO_USER: &str = "demo";
pub const DEMO_PASSWORD: &str = "demo-password";
pub const DEMO_CONGREGATION_PASSWORD: &str = "demo";

pub use theo_core::demo::{demo_directory, token};

pub fn default_layout() -> Vec<WidgetLayout> {
    crate::widgets::default_layout()
}

pub fn attendance() -> Vec<ChartPoint> {
    [(6, 92.0), (7, 88.0), (8, 85.0), (9, 96.0), (10, 101.0), (11, 104.0)]
        .into_iter()
        .map(|(m, v)| ChartPoint::new(theo_i18n::month_short(m), v))
        .collect()
}

pub fn publishers_trend() -> Vec<f64> {
    vec![78.0, 79.0, 79.0, 81.0, 80.0, 82.0, 84.0, 84.0]
}

/// A sample day: weekday (0 = Monday) and day of the month, like "Thu 20".
fn day(weekday: usize, d: u32) -> String {
    tr!("dates-weekday-date", weekday = theo_i18n::weekday_short(weekday), date = d.to_string())
}

/// A sample day with its month, like "Thu 4 Dec".
fn day_month(weekday: usize, d: u32, month: u32) -> String {
    tr!("dates-weekday-date", weekday = theo_i18n::weekday_short(weekday), date = tr!("dates-day-month", day = d.to_string(), month = theo_i18n::month_short(month)))
}

pub fn my_assignments() -> Vec<ListEntry> {
    vec![
        entry(Icon::Meetings, tr("account-sample-bible-reading"), tr("common-midweek-meeting"), day(3, 20)),
        entry(Icon::Audio, tr("account-sample-audio-video"), tr("common-weekend-meeting"), day(6, 23)),
        entry(Icon::Users, tr("account-sample-attendant"), tr("common-midweek-meeting"), day_month(3, 4, 12)),
        entry(Icon::PublicTalk, tr("common-prayer"), tr("common-weekend-meeting"), day_month(6, 7, 12)),
    ]
}

pub fn duties() -> Vec<ListEntry> {
    vec![
        entry(Icon::Audio, tr("account-sample-audio-video-short"), "J. Smith · M. Brown".into(), theo_i18n::weekday_short(3)),
        entry(Icon::Users, tr("account-nav-attendants"), "A. Lee · D. Clark".into(), theo_i18n::weekday_short(3)),
        entry(Icon::Globe, tr("account-sample-zoom-host"), "P. Walker".into(), theo_i18n::weekday_short(6)),
    ]
}

fn entry(icon: Icon, title: String, subtitle: String, meta: String) -> ListEntry {
    ListEntry { icon, title, subtitle, meta }
}
