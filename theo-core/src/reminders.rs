//! Reminders of assignments (*My settings › Reminders*): when to remind a person of each of their
//! assignments, as times of day on this device (`YYYY-MM-DDTHH:MM`, the device's clock). Which
//! reminders a person wants is kept on the device; the app shows them (`theo-app/src/reminders.rs`).

use crate::assignments::Assignment;
use crate::events::add_days;

/// When to remind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reminder {
    /// On the day, at 08:00.
    Morning,
    /// One hour before (only assignments with a time).
    HourBefore,
    /// 24 hours before.
    DayBefore,
    /// 2 days before.
    TwoDaysBefore,
    /// 1 week before.
    WeekBefore,
}

/// The start of an assignment without a time, for reminders counted from it.
const DAY_START: &str = "09:00";
/// The morning reminder's time.
const MORNING: &str = "08:00";

impl Reminder {
    pub const ALL: [Reminder; 5] = [Reminder::Morning, Reminder::HourBefore, Reminder::DayBefore, Reminder::TwoDaysBefore, Reminder::WeekBefore];

    pub fn value(self) -> &'static str {
        match self {
            Reminder::Morning => "morning",
            Reminder::HourBefore => "1h",
            Reminder::DayBefore => "24h",
            Reminder::TwoDaysBefore => "2d",
            Reminder::WeekBefore => "1w",
        }
    }

    pub fn parse(s: &str) -> Option<Reminder> {
        Self::ALL.into_iter().find(|r| r.value() == s)
    }

    pub fn label(self) -> String {
        theo_i18n::tr(match self {
            Reminder::Morning => "settings-reminder-morning",
            Reminder::HourBefore => "settings-reminder-hour",
            Reminder::DayBefore => "settings-reminder-day",
            Reminder::TwoDaysBefore => "settings-reminder-two-days",
            Reminder::WeekBefore => "settings-reminder-week",
        })
    }

    /// When to remind of something starting at `date` `time` (`HH:MM`; `None`: no time).
    fn at(self, date: &str, time: Option<&str>) -> Option<String> {
        let start = time.unwrap_or(DAY_START);
        let (day, hour) = match self {
            Reminder::Morning => (date.to_string(), MORNING.to_string()),
            Reminder::HourBefore => {
                let (h, m) = start.split_once(':')?;
                let minutes = h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()? - 60;
                (add_days(date, minutes.div_euclid(1440))?, format!("{:02}:{:02}", minutes.rem_euclid(1440) / 60, minutes.rem_euclid(60)))
            }
            Reminder::DayBefore => (add_days(date, -1)?, start.to_string()),
            Reminder::TwoDaysBefore => (add_days(date, -2)?, start.to_string()),
            Reminder::WeekBefore => (add_days(date, -7)?, start.to_string()),
        };
        Some(format!("{day}T{hour}"))
    }
}

/// The reminders chosen, as stored (`"morning,24h"`); unknown values are left out.
pub fn parse_list(text: &str) -> Vec<Reminder> {
    Reminder::ALL.into_iter().filter(|r| text.split(',').any(|v| v.trim() == r.value())).collect()
}

pub fn list_text(list: &[Reminder]) -> String {
    list.iter().map(|r| r.value()).collect::<Vec<_>>().join(",")
}

/// One reminder of one assignment: an id (the same every time it is worked out, so it is shown
/// once), when to show it and until when it is still worth showing (the assignment's start).
#[derive(Clone, Debug, PartialEq)]
pub struct Due {
    pub id: String,
    /// `YYYY-MM-DDTHH:MM`.
    pub at: String,
    /// `YYYY-MM-DDTHH:MM`: the assignment starts (no reminder after that).
    pub until: String,
    pub assignment: Assignment,
}

/// The reminders of `assignments` (`chosen` kinds), from `now` (`YYYY-MM-DDTHH:MM`) on, by time.
/// A reminder that would come after the assignment starts (for example the morning one of an
/// assignment at 07:00) is left out.
pub fn plan(assignments: &[Assignment], chosen: &[Reminder], now: &str) -> Vec<Due> {
    let mut out: Vec<Due> = Vec::new();
    for a in assignments {
        let until = format!("{}T{}", a.date, a.time.as_deref().unwrap_or("23:59"));
        if until.as_str() <= now {
            continue;
        }
        let start = format!("{}T{}", a.date, a.time.as_deref().unwrap_or(DAY_START));
        for r in chosen {
            if *r == Reminder::HourBefore && a.time.is_none() {
                continue;
            }
            let Some(at) = r.at(&a.date, a.time.as_deref()) else { continue };
            if at >= start && *r != Reminder::Morning || at > start {
                continue;
            }
            out.push(Due { id: format!("{:?}:{}:{}:{}", a.kind, a.record, a.date, r.value()), at, until: until.clone(), assignment: a.clone() });
        }
    }
    out.sort_by(|a, b| a.at.cmp(&b.at));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assignments::AssignmentKind;

    fn assignment(date: &str, time: Option<&str>) -> Assignment {
        Assignment { kind: AssignmentKind::Duty, record: 7, date: date.into(), time: time.map(str::to_string), detail: "Microphones".into(), extra: Vec::new(), part: None }
    }

    #[test]
    fn reminders_come_at_their_times() {
        let a = assignment("2026-12-10", Some("19:00"));
        let all = plan(&[a], &Reminder::ALL, "2026-12-01T00:00");
        let times: Vec<&str> = all.iter().map(|d| d.at.as_str()).collect();
        assert_eq!(times, ["2026-12-03T19:00", "2026-12-08T19:00", "2026-12-09T19:00", "2026-12-10T08:00", "2026-12-10T18:00"]);
        assert!(all.iter().all(|d| d.until == "2026-12-10T19:00"));
        // Ids stay the same, so a reminder is shown once.
        assert_eq!(plan(&[assignment("2026-12-10", Some("19:00"))], &[Reminder::DayBefore], "2026-12-01T00:00")[0].id, "Duty:7:2026-12-10:24h");
    }

    #[test]
    fn no_time_no_hour_reminder_and_nothing_after_the_start() {
        // Without a time: no "1 hour before"; the others count from 09:00.
        let no_time = plan(&[assignment("2026-12-10", None)], &[Reminder::HourBefore, Reminder::DayBefore], "2026-12-01T00:00");
        assert_eq!(no_time.iter().map(|d| d.at.as_str()).collect::<Vec<_>>(), ["2026-12-09T09:00"]);
        // At 07:00 the morning reminder (08:00) would come too late; 1 hour before crosses midnight.
        let early = plan(&[assignment("2026-12-10", Some("00:30"))], &[Reminder::Morning, Reminder::HourBefore], "2026-12-01T00:00");
        assert_eq!(early.iter().map(|d| d.at.as_str()).collect::<Vec<_>>(), ["2026-12-09T23:30"]);
        // Assignments that started are left out.
        assert!(plan(&[assignment("2026-12-10", Some("19:00"))], &Reminder::ALL, "2026-12-10T19:00").is_empty());
    }

    #[test]
    fn the_choice_is_stored_as_text() {
        let list = parse_list("24h, morning,unknown");
        assert_eq!(list, [Reminder::Morning, Reminder::DayBefore]);
        assert_eq!(list_text(&list), "morning,24h");
    }
}
