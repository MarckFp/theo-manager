//! Custom tasks (Departments › Custom tasks): any task the congregation needs that
//! has no page of its own, with the people who do it, and optionally when: one day or several,
//! from one hour to another, once or repeated (every week, two weeks, month or year).

use crate::events::add_days;
use crate::people::{fold, parse_date, Directory};
use crate::territories::add_months;
use theo_i18n::tr;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CustomTask {
    pub id: u32,
    pub name: String,
    pub description: Option<String>,
    /// People who do this task.
    pub people: Vec<u32>,
    /// When it is done; `None`: no dates (whenever needed).
    #[serde(default)]
    pub schedule: Option<TaskSchedule>,
}

/// How often a task comes back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Repeat {
    #[default]
    Never,
    Weekly,
    EveryTwoWeeks,
    Monthly,
    Yearly,
}

impl Repeat {
    pub const ALL: [Repeat; 5] = [Repeat::Never, Repeat::Weekly, Repeat::EveryTwoWeeks, Repeat::Monthly, Repeat::Yearly];

    pub fn value(self) -> &'static str {
        match self {
            Repeat::Never => "never",
            Repeat::Weekly => "weekly",
            Repeat::EveryTwoWeeks => "every-two-weeks",
            Repeat::Monthly => "monthly",
            Repeat::Yearly => "yearly",
        }
    }

    pub fn parse(s: &str) -> Repeat {
        Self::ALL.into_iter().find(|r| r.value() == s).unwrap_or_default()
    }

    pub fn label(self) -> String {
        match self {
            Repeat::Never => tr("territories-tasks-repeat-never"),
            Repeat::Weekly => tr("territories-tasks-repeat-weekly"),
            Repeat::EveryTwoWeeks => tr("territories-tasks-repeat-every-two-weeks"),
            Repeat::Monthly => tr("territories-tasks-repeat-monthly"),
            Repeat::Yearly => tr("territories-tasks-repeat-yearly"),
        }
    }

    /// The first day of time number `n` (0 = the first time).
    fn shift(self, from: &str, n: i64) -> Option<String> {
        match self {
            Repeat::Never => (n == 0).then(|| from.to_string()),
            Repeat::Weekly => add_days(from, 7 * n),
            Repeat::EveryTwoWeeks => add_days(from, 14 * n),
            Repeat::Monthly => add_months(from, i32::try_from(n).ok()?),
            Repeat::Yearly => add_months(from, i32::try_from(n.checked_mul(12)?).ok()?),
        }
    }
}

/// When a task is done: from the first to the last day (the same day for one day), optionally
/// from one hour to another, once or repeated until a day (or with no end).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TaskSchedule {
    /// `YYYY-MM-DD`.
    pub from: String,
    /// `YYYY-MM-DD`, not before `from`.
    pub to: String,
    /// `HH:MM`, with `end`, or neither.
    pub start: Option<String>,
    pub end: Option<String>,
    pub repeat: Repeat,
    /// Last day it can start again (`YYYY-MM-DD`); `None`: no end.
    pub until: Option<String>,
}

impl TaskSchedule {
    /// The time going on on `today` or the next one: its first and last day. `None` when every
    /// time is over.
    pub fn next(&self, today: &str) -> Option<(String, String)> {
        let length = crate::events::days_between(&self.from, &self.to)?.max(0);
        // Weeks: jump close to today first (no long loops for an old start).
        let first = match self.repeat {
            Repeat::Weekly | Repeat::EveryTwoWeeks => {
                let period = if self.repeat == Repeat::Weekly { 7 } else { 14 };
                ((crate::events::days_between(&self.from, today)? - length) / period - 1).max(0)
            }
            _ => 0,
        };
        for n in first..first + 2_000 {
            let start = self.repeat.shift(&self.from, n)?;
            if self.until.as_deref().is_some_and(|u| start.as_str() > u) {
                return None;
            }
            let end = add_days(&start, length)?;
            if end.as_str() >= today {
                return Some((start, end));
            }
        }
        None
    }
}

impl TaskSchedule {
    /// Every time (first and last day) that overlaps `from`..=`to`.
    pub fn times_between(&self, from: &str, to: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let mut day = from.to_string();
        while let Some((start, end)) = self.next(&day) {
            if start.as_str() > to || out.len() > 400 {
                break;
            }
            let Some(after) = add_days(&end, 1) else { break };
            out.push((start, end));
            day = after;
        }
        out
    }
}

fn valid_time(t: &str) -> bool {
    let Some((h, m)) = t.split_once(':') else { return false };
    h.len() == 2 && m.len() == 2 && h.parse::<u32>().is_ok_and(|h| h < 24) && m.parse::<u32>().is_ok_and(|m| m < 60)
}

/// Checks a schedule as typed and tidies it (no last day: the first day; empty hours: none).
pub(crate) fn checked(mut s: TaskSchedule) -> Result<TaskSchedule, String> {
    if parse_date(&s.from).is_none() {
        return Err(tr("territories-tasks-error-first-day"));
    }
    if s.to.trim().is_empty() {
        s.to = s.from.clone();
    }
    if parse_date(&s.to).is_none() || s.to < s.from {
        return Err(tr("territories-tasks-error-last-day"));
    }
    let start = s.start.take().map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
    let end = s.end.take().map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
    match (&start, &end) {
        (None, None) => {}
        (Some(a), Some(b)) if valid_time(a) && valid_time(b) && (s.from != s.to || a < b) => {}
        _ => return Err(tr("territories-tasks-error-hours")),
    }
    s.start = start;
    s.end = end;
    s.until = s.until.take().map(|u| u.trim().to_string()).filter(|u| !u.is_empty());
    if s.repeat == Repeat::Never {
        s.until = None;
    }
    if let Some(u) = &s.until
        && (parse_date(u).is_none() || u < &s.from)
    {
        return Err(tr("territories-tasks-error-until"));
    }
    Ok(s)
}

impl Directory {
    pub fn custom_task(&self, id: u32) -> Option<&CustomTask> {
        self.custom_tasks.iter().find(|t| t.id == id)
    }

    /// Adds (`id` = None) or changes a task. Names are unique; a schedule must make sense.
    pub fn save_custom_task(&mut self, id: Option<u32>, name: &str, description: &str, people: Vec<u32>, schedule: Option<TaskSchedule>) -> Result<u32, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(tr("territories-tasks-error-name"));
        }
        if self.custom_tasks.iter().any(|t| Some(t.id) != id && fold(&t.name) == fold(name)) {
            return Err(tr("territories-tasks-error-taken"));
        }
        let schedule = schedule.map(checked).transpose()?;
        let people: Vec<u32> = people.into_iter().filter(|p| self.person(*p).is_some_and(|x| x.moved_away.is_none())).collect();
        let description = Some(description.trim().to_string()).filter(|d| !d.is_empty());
        let new_id = id.unwrap_or_else(|| self.custom_tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1);
        let t = CustomTask { id: new_id, name: name.into(), description, people, schedule };
        match self.custom_tasks.iter_mut().find(|x| x.id == new_id) {
            Some(slot) => *slot = t,
            None => self.custom_tasks.push(t),
        }
        Ok(new_id)
    }

    pub fn delete_custom_task(&mut self, id: u32) {
        self.custom_tasks.retain(|t| t.id != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_names_are_required_and_unique() {
        let mut d = crate::demo::demo_directory(14);
        assert!(d.save_custom_task(None, " ", "", vec![], None).is_err());
        let id = d.save_custom_task(None, "Window cleaning", "Twice a year", vec![1, 3, 999], None).unwrap_or(0);
        assert_eq!(d.custom_task(id).map(|t| t.people.clone()), Some(vec![1, 3]));
        assert!(d.save_custom_task(None, "window CLEANING", "", vec![], None).is_err());
    }

    fn schedule(from: &str, to: &str, repeat: Repeat) -> TaskSchedule {
        TaskSchedule { from: from.into(), to: to.into(), repeat, ..TaskSchedule::default() }
    }

    #[test]
    fn schedules_are_checked_and_tidied() {
        let mut d = crate::demo::demo_directory(14);
        let mut s = schedule("2026-12-12", "", Repeat::Never);
        s.until = Some("2027-01-01".into());
        let id = d.save_custom_task(None, "Cleaning", "", vec![], Some(s)).unwrap_or(0);
        let saved = d.custom_task(id).and_then(|t| t.schedule.clone()).unwrap_or_default();
        assert_eq!(saved.to, "2026-12-12", "no last day: one day");
        assert_eq!(saved.until, None, "no end date without repeating");
        // Last day before the first, hours missing one end or backwards on one day.
        assert!(d.save_custom_task(Some(id), "Cleaning", "", vec![], Some(schedule("2026-12-12", "2026-12-10", Repeat::Never))).is_err());
        let mut half = schedule("2026-12-12", "", Repeat::Never);
        half.start = Some("10:00".into());
        assert!(d.save_custom_task(Some(id), "Cleaning", "", vec![], Some(half)).is_err());
        let mut backwards = schedule("2026-12-12", "", Repeat::Weekly);
        backwards.start = Some("12:00".into());
        backwards.end = Some("10:00".into());
        assert!(d.save_custom_task(Some(id), "Cleaning", "", vec![], Some(backwards)).is_err());
        // Overnight over two days is fine.
        let mut night = schedule("2026-12-12", "2026-12-13", Repeat::Never);
        night.start = Some("22:00".into());
        night.end = Some("02:00".into());
        assert!(d.save_custom_task(Some(id), "Cleaning", "", vec![], Some(night)).is_ok());
    }

    #[test]
    fn times_in_a_range_and_in_my_assignments() {
        let weekly = schedule("2026-12-05", "2026-12-05", Repeat::Weekly);
        let days: Vec<String> = weekly.times_between("2026-12-01", "2026-12-31").into_iter().map(|t| t.0).collect();
        assert_eq!(days, ["2026-12-05", "2026-12-12", "2026-12-19", "2026-12-26"]);
        let mut d = crate::demo::demo_directory(14);
        let today = crate::people::today_iso();
        let mut s = schedule(&today, &today, Repeat::Weekly);
        s.start = Some("10:00".into());
        s.end = Some("12:00".into());
        let id = d.save_custom_task(None, "Hall cleaning", "", vec![3], Some(s)).unwrap_or(0);
        let mine = d.my_assignments(3, &today);
        let first = mine.iter().find(|a| a.kind == crate::assignments::AssignmentKind::CustomTask && a.record == id);
        assert_eq!(first.map(|a| (a.date.as_str(), a.time.as_deref(), a.detail.as_str())), Some((today.as_str(), Some("10:00"), "10:00–12:00 · Hall cleaning")));
        assert!(mine.iter().filter(|a| a.record == id && a.kind == crate::assignments::AssignmentKind::CustomTask).count() >= 20, "half a year of weeks");
        assert!(d.my_assignments(4, &today).iter().all(|a| a.kind != crate::assignments::AssignmentKind::CustomTask || a.record != id));
    }

    #[test]
    fn the_next_time_follows_the_repeat() {
        // Once: until it is over.
        let once = schedule("2026-12-12", "2026-12-13", Repeat::Never);
        assert_eq!(once.next("2026-12-13"), Some(("2026-12-12".into(), "2026-12-13".into())));
        assert_eq!(once.next("2026-12-14"), None);
        // Every week (a Saturday): the coming Saturday, also from a start long ago.
        let weekly = schedule("2020-01-04", "2020-01-04", Repeat::Weekly);
        assert_eq!(weekly.next("2026-12-07").map(|n| n.0), Some("2026-12-12".into()));
        assert_eq!(weekly.next("2026-12-12").map(|n| n.0), Some("2026-12-12".into()));
        // Every two weeks keeps its rhythm.
        let fortnight = schedule("2026-12-05", "2026-12-05", Repeat::EveryTwoWeeks);
        assert_eq!(fortnight.next("2026-12-07").map(|n| n.0), Some("2026-12-19".into()));
        // Every month on the 31st: the month's last day when shorter.
        let monthly = schedule("2026-01-31", "2026-01-31", Repeat::Monthly);
        assert_eq!(monthly.next("2026-02-01").map(|n| n.0), Some("2026-02-28".into()));
        // Every year, until a day.
        let mut yearly = schedule("2025-04-01", "2025-04-02", Repeat::Yearly);
        yearly.until = Some("2026-12-31".into());
        assert_eq!(yearly.next("2026-01-01").map(|n| n.0), Some("2026-04-01".into()));
        assert_eq!(yearly.next("2026-05-01"), None);
    }
}
