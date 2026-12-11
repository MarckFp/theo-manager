//! Cleaning schedules (*Departments › Cleaning*, M-05): any number of schedules, each with when
//! it comes and who does it. Who manages them is the page's permission; anyone can take part.
//!
//! - **When:** after the meetings (every week with a meeting), every few weeks on a weekday, or
//!   once a month on the first, second… or last weekday.
//! - **Who:** the field service groups in turn, chosen people in turn (some at a time), or any
//!   publisher in turn. People who are away that day are skipped; a group's members who are away
//!   are shown.
//! - Planners can change one time (another group or other people) or cancel it.
//!
//! Cleaning does not collide with meeting parts, only with absences.

use crate::events::add_days;
use crate::midweek::{meeting_date, monday_of};
use crate::people::{fold, parse_date, Directory};
use theo_i18n::tr;

/// When a cleaning schedule comes.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CleaningWhen {
    /// After the meetings: the midweek and/or weekend meeting (their days from Monday, 0 =
    /// Monday), every week with that meeting.
    AfterMeetings { midweek: Option<u8>, weekend: Option<u8> },
    /// Every `weeks` weeks on `weekday` (0 = Monday), from the schedule's start.
    EveryWeeks { weeks: u8, weekday: u8 },
    /// Every month on the `nth` (1–4; 5 = the last) `weekday` (0 = Monday).
    Monthly { nth: u8, weekday: u8 },
}

impl Default for CleaningWhen {
    fn default() -> Self {
        CleaningWhen::EveryWeeks { weeks: 1, weekday: 5 }
    }
}

/// Who cleans.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CleaningWho {
    /// The field service groups take turns, `each` times in a row.
    Groups { order: Vec<u32>, each: u8 },
    /// These people take turns, `per_time` at a time.
    People { people: Vec<u32>, per_time: u8 },
    /// Every publisher takes a turn, `per_time` at a time.
    Everyone { per_time: u8 },
}

impl Default for CleaningWho {
    fn default() -> Self {
        CleaningWho::Groups { order: Vec::new(), each: 1 }
    }
}

/// A cleaning schedule.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CleaningSchedule {
    pub id: u32,
    pub name: String,
    pub when: CleaningWhen,
    pub who: CleaningWho,
    /// From this day (`YYYY-MM-DD`); turns are counted from here.
    pub start: String,
    /// Until this day, if it ends.
    pub until: Option<String>,
    /// `HH:MM`, if it has a time (after the meetings it has none: right after the meeting).
    pub time: Option<String>,
    pub notes: Option<String>,
}

/// A planner's change of one time: another group or other people, or no cleaning.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CleaningChange {
    pub schedule: u32,
    pub date: String,
    pub group: Option<u32>,
    pub people: Vec<u32>,
    pub cancelled: bool,
}

/// One time of a schedule and who cleans.
#[derive(Clone, Debug, PartialEq)]
pub struct CleaningTime {
    pub schedule: u32,
    pub date: String,
    /// The group that cleans (group schedules), and its members.
    pub group: Option<u32>,
    pub people: Vec<u32>,
    /// People of the group who are away that day.
    pub away: Vec<u32>,
    /// A planner changed this time.
    pub changed: bool,
    pub cancelled: bool,
}

/// The days of a schedule from its start up to `to` (turns count from the start).
fn days_of(d: &Directory, s: &CleaningSchedule, to: &str) -> Vec<String> {
    let Some(_) = parse_date(&s.start) else { return Vec::new() };
    let end = match &s.until {
        Some(u) if u.as_str() < to => u.clone(),
        _ => to.to_string(),
    };
    let mut out = Vec::new();
    match &s.when {
        CleaningWhen::AfterMeetings { midweek, weekend } => {
            // The congregation's meeting days now (they may have changed since the schedule was
            // made); the schedule's own days if the app has not said yet.
            let now = d.cleaning.meeting_days;
            let midweek = midweek.map(|wd| now.map(|n| n.0).unwrap_or(wd));
            let weekend = weekend.map(|wd| now.map(|n| n.1).unwrap_or(wd));
            let (midweek, weekend) = (&midweek, &weekend);
            let mut monday = monday_of(&s.start);
            while monday.as_str() <= end.as_str() && out.len() < 2_000 {
                for (day, meeting) in [(midweek, crate::duties::Meeting::Midweek), (weekend, crate::duties::Meeting::Weekend)] {
                    if let Some(wd) = day {
                        let date = meeting_date(&monday, i64::from(*wd));
                        if date >= s.start && date <= end && !d.no_duty_meeting(&monday, meeting) {
                            out.push(date);
                        }
                    }
                }
                let Some(next) = add_days(&monday, 7) else { break };
                monday = next;
            }
        }
        CleaningWhen::EveryWeeks { weeks, weekday } => {
            // The first such weekday on or after the start, then every few weeks.
            let start_wd = crate::service_meetings::weekday_of(&s.start).map(|w| (i64::from(w) + 6) % 7).unwrap_or(0);
            let shift = (i64::from(*weekday) - start_wd).rem_euclid(7);
            let mut day = add_days(&s.start, shift).unwrap_or_default();
            while !day.is_empty() && day.as_str() <= end.as_str() && out.len() < 2_000 {
                out.push(day.clone());
                day = add_days(&day, 7 * i64::from((*weeks).max(1))).unwrap_or_default();
            }
        }
        CleaningWhen::Monthly { nth, weekday } => {
            let Some((mut y, mut m, _)) = parse_date(&s.start) else { return out };
            for _ in 0..240 {
                if let Some(date) = nth_weekday(y, m, *nth, *weekday)
                    && date >= s.start
                {
                    if date.as_str() > end.as_str() {
                        break;
                    }
                    out.push(date);
                }
                m += 1;
                if m > 12 {
                    m = 1;
                    y += 1;
                }
            }
        }
    }
    out.sort();
    out
}

/// The `nth` (1–4; 5 = last) `weekday` (0 = Monday) of a month.
fn nth_weekday(y: i32, m: u32, nth: u8, weekday: u8) -> Option<String> {
    let first = format!("{y:04}-{m:02}-01");
    let first_wd = crate::service_meetings::weekday_of(&first).map(|w| (i64::from(w) + 6) % 7)?;
    let offset = (i64::from(weekday) - first_wd).rem_euclid(7);
    let mut day = add_days(&first, offset)?;
    if nth >= 5 {
        // The last: as many weeks on as stay in the month.
        while let Some(next) = add_days(&day, 7).filter(|n| n.get(..7) == first.get(..7)) {
            day = next;
        }
        return Some(day);
    }
    let day = add_days(&day, 7 * i64::from(nth.saturating_sub(1)))?;
    (day.get(..7) == first.get(..7)).then_some(day)
}

impl Directory {
    pub fn cleaning_schedule(&self, id: u32) -> Option<&CleaningSchedule> {
        self.cleaning.schedules.iter().find(|s| s.id == id)
    }

    /// Adds (`s.id` 0) or changes a schedule: a name, a start day, an end not before it, a valid
    /// time, at least one meeting, groups or people that exist (people who moved away are left
    /// out), and at least one at a time.
    pub fn save_cleaning_schedule(&mut self, mut s: CleaningSchedule) -> Result<u32, String> {
        s.name = s.name.trim().to_string();
        if s.name.is_empty() {
            return Err(tr("service-cleaning-error-name"));
        }
        if self.cleaning.schedules.iter().any(|x| x.id != s.id && fold(&x.name) == fold(&s.name)) {
            return Err(tr("service-cleaning-error-name-taken"));
        }
        if parse_date(&s.start).is_none() {
            return Err(tr("service-cleaning-error-start"));
        }
        s.until = s.until.map(|u| u.trim().to_string()).filter(|u| !u.is_empty());
        if s.until.as_ref().is_some_and(|u| parse_date(u).is_none() || *u < s.start) {
            return Err(tr("service-cleaning-error-until"));
        }
        s.time = s.time.map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
        if s.time.as_ref().is_some_and(|t| !crate::service_meetings::valid_time(t)) {
            return Err(tr("service-cleaning-error-time"));
        }
        s.notes = s.notes.map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
        match &mut s.when {
            CleaningWhen::AfterMeetings { midweek, weekend } if midweek.is_none() && weekend.is_none() => return Err(tr("service-cleaning-error-meeting")),
            CleaningWhen::EveryWeeks { weeks, weekday } if *weeks == 0 || *weekday > 6 => return Err(tr("service-cleaning-error-every")),
            CleaningWhen::Monthly { nth, weekday } if !(1..=5).contains(nth) || *weekday > 6 => return Err(tr("service-cleaning-error-every")),
            _ => {}
        }
        let groups: Vec<u32> = self.groups.iter().map(|g| g.id).collect();
        let current = |p: &u32| self.person(*p).is_some_and(|x| x.moved_away.is_none());
        match &mut s.who {
            CleaningWho::Groups { order, each } => {
                order.retain(|g| groups.contains(g));
                if order.is_empty() {
                    return Err(tr("service-cleaning-error-groups"));
                }
                *each = (*each).max(1);
            }
            CleaningWho::People { people, per_time } => {
                people.retain(current);
                if people.is_empty() {
                    return Err(tr("service-cleaning-error-people"));
                }
                *per_time = (*per_time).clamp(1, 20);
            }
            CleaningWho::Everyone { per_time } => *per_time = (*per_time).clamp(1, 20),
        }
        if s.id == 0 {
            s.id = self.cleaning.schedules.iter().map(|x| x.id).max().unwrap_or(0) + 1;
        }
        let id = s.id;
        match self.cleaning.schedules.iter_mut().find(|x| x.id == id) {
            Some(slot) => *slot = s,
            None => self.cleaning.schedules.push(s),
        }
        Ok(id)
    }

    pub fn delete_cleaning_schedule(&mut self, id: u32) {
        self.cleaning.schedules.retain(|s| s.id != id);
        self.cleaning.changes.retain(|c| c.schedule != id);
    }

    /// Changes one time: another group, other people, or cancelled. `None` undoes the change.
    pub fn set_cleaning_change(&mut self, schedule: u32, date: &str, change: Option<CleaningChange>) {
        self.cleaning.changes.retain(|c| !(c.schedule == schedule && c.date == date));
        if let Some(mut c) = change {
            c.schedule = schedule;
            c.date = date.into();
            c.people.retain(|p| self.person(*p).is_some_and(|x| x.moved_away.is_none()));
            self.cleaning.changes.push(c);
        }
    }

    /// Everyone who may clean with "any publisher": publishers who did not move away, by name.
    pub fn cleaning_pool(&self) -> Vec<u32> {
        let mut v: Vec<&crate::people::Person> = self.people.iter().filter(|p| p.moved_away.is_none() && p.publisher_type.is_publisher()).collect();
        v.sort_by_cached_key(|p| (fold(&p.last_name), fold(&p.first_name)));
        v.into_iter().map(|p| p.id).collect()
    }

    /// The members of a group (overseer and assistant too).
    fn members_of(&self, group: u32) -> Vec<u32> {
        self.groups.iter().find(|g| g.id == group).map(|g| self.people.iter().filter(|p| g.includes(p.id) && p.moved_away.is_none()).map(|p| p.id).collect()).unwrap_or_default()
    }

    /// The times of the schedules from `from` to `to`, by date, with who cleans: the change of
    /// that time, or the turn. People away that day are skipped (people schedules) or shown
    /// (group schedules).
    pub fn cleaning_times(&self, from: &str, to: &str) -> Vec<CleaningTime> {
        let mut out = Vec::new();
        for s in &self.cleaning.schedules {
            let pool: Vec<u32> = match &s.who {
                CleaningWho::People { people, .. } => people.iter().copied().filter(|p| self.person(*p).is_some_and(|x| x.moved_away.is_none())).collect(),
                CleaningWho::Everyone { .. } => self.cleaning_pool(),
                CleaningWho::Groups { .. } => Vec::new(),
            };
            for (k, date) in days_of(self, s, to).into_iter().enumerate() {
                if date.as_str() < from {
                    continue;
                }
                let change = self.cleaning.changes.iter().find(|c| c.schedule == s.id && c.date == date);
                let (group, people) = match (change, &s.who) {
                    (Some(c), _) if c.group.is_some() || !c.people.is_empty() => (c.group, if c.group.is_some() { c.group.map(|g| self.members_of(g)).unwrap_or_default() } else { c.people.clone() }),
                    (_, CleaningWho::Groups { order, each }) => {
                        let g = order.get((k / usize::from((*each).max(1))) % order.len().max(1)).copied();
                        (g, g.map(|g| self.members_of(g)).unwrap_or_default())
                    }
                    (_, CleaningWho::People { per_time, .. } | CleaningWho::Everyone { per_time }) => (None, self.turn(&pool, k, usize::from(*per_time), &date)),
                };
                let away = if group.is_some() { people.iter().copied().filter(|p| self.is_away(*p, &date)).collect() } else { Vec::new() };
                out.push(CleaningTime { schedule: s.id, date, group, people, away, changed: change.is_some(), cancelled: change.is_some_and(|c| c.cancelled) });
            }
        }
        out.sort_by(|a, b| a.date.cmp(&b.date).then(a.schedule.cmp(&b.schedule)));
        out
    }

    /// `n` people of `pool` for turn `k`: from position `k * n` on, skipping people away that day.
    fn turn(&self, pool: &[u32], k: usize, n: usize, date: &str) -> Vec<u32> {
        if pool.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let start = k * n;
        for i in 0..pool.len() {
            let p = pool[(start + i) % pool.len()];
            if !self.is_away(p, date) {
                out.push(p);
            }
            if out.len() == n.min(pool.len()) {
                break;
            }
        }
        out
    }

    /// (person, times cleaned) from `from` to `to`, most first (cancelled times not counted).
    pub fn cleaning_per_person(&self, from: &str, to: &str) -> Vec<(u32, usize)> {
        let mut count: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
        for t in self.cleaning_times(from, to).into_iter().filter(|t| !t.cancelled) {
            for p in t.people.iter().filter(|p| !t.away.contains(p)) {
                *count.entry(*p).or_default() += 1;
            }
        }
        let mut v: Vec<(u32, usize)> = count.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }

    /// (group, times) from `from` to `to`, for group schedules.
    pub fn cleaning_per_group(&self, from: &str, to: &str) -> Vec<(u32, usize)> {
        let mut count: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
        for t in self.cleaning_times(from, to).into_iter().filter(|t| !t.cancelled) {
            if let Some(g) = t.group {
                *count.entry(g).or_default() += 1;
            }
        }
        count.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Directory {
        let mut d = crate::demo::demo_directory(30);
        d.cleaning = Default::default();
        d.absences.clear();
        d.midweek_weeks.clear();
        d.weekend_weeks.clear();
        d
    }

    fn schedule(name: &str, when: CleaningWhen, who: CleaningWho, start: &str) -> CleaningSchedule {
        CleaningSchedule { name: name.into(), when, who, start: start.into(), ..Default::default() }
    }

    #[test]
    fn days_follow_the_schedule() {
        let mut d = setup();
        let groups: Vec<u32> = d.groups.iter().map(|g| g.id).collect();
        // After the meetings (Thursday and Sunday), every week.
        let after = d.save_cleaning_schedule(schedule("After the meetings", CleaningWhen::AfterMeetings { midweek: Some(3), weekend: Some(6) }, CleaningWho::Groups { order: groups.clone(), each: 1 }, "2026-12-01")).unwrap_or(0);
        // Every second Monday from 7 December.
        let fortnight = d.save_cleaning_schedule(schedule("Windows", CleaningWhen::EveryWeeks { weeks: 2, weekday: 0 }, CleaningWho::Everyone { per_time: 3 }, "2026-12-07")).unwrap_or(0);
        // Every first Tuesday.
        let monthly = d.save_cleaning_schedule(schedule("Deep cleaning", CleaningWhen::Monthly { nth: 1, weekday: 1 }, CleaningWho::Everyone { per_time: 4 }, "2026-12-01")).unwrap_or(0);
        // The last Friday.
        let last = d.save_cleaning_schedule(schedule("Garden", CleaningWhen::Monthly { nth: 5, weekday: 4 }, CleaningWho::Everyone { per_time: 2 }, "2026-12-01")).unwrap_or(0);
        let times = d.cleaning_times("2026-12-01", "2027-01-31");
        let days = |id: u32| times.iter().filter(|t| t.schedule == id).map(|t| t.date.as_str()).collect::<Vec<_>>();
        assert_eq!(&days(after)[..4], ["2026-12-03", "2026-12-06", "2026-12-10", "2026-12-13"]);
        assert_eq!(days(fortnight), ["2026-12-07", "2026-12-21", "2027-01-04", "2027-01-18"]);
        assert_eq!(days(monthly), ["2026-12-01", "2027-01-05"]);
        assert_eq!(days(last), ["2026-12-25", "2027-01-29"]);
        // Groups take turns; the second time is the next group.
        let first_two: Vec<Option<u32>> = times.iter().filter(|t| t.schedule == after).take(2).map(|t| t.group).collect();
        if groups.len() > 1 {
            assert_eq!(first_two, [Some(groups[0]), Some(groups[1])]);
        }
    }

    #[test]
    fn after_the_meetings_follows_the_meeting_days() {
        let mut d = setup();
        let groups: Vec<u32> = d.groups.iter().map(|g| g.id).collect();
        let id = d.save_cleaning_schedule(schedule("After", CleaningWhen::AfterMeetings { midweek: Some(3), weekend: Some(6) }, CleaningWho::Groups { order: groups, each: 1 }, "2026-12-07")).unwrap_or(0);
        let days = |d: &Directory| d.cleaning_times("2026-12-07", "2026-12-13").iter().filter(|t| t.schedule == id).map(|t| t.date.clone()).collect::<Vec<_>>();
        assert_eq!(days(&d), ["2026-12-10", "2026-12-13"]);
        // The congregation moves its meetings to Tuesday and Saturday.
        d.cleaning.meeting_days = Some((1, 5));
        assert_eq!(days(&d), ["2026-12-08", "2026-12-12"]);
    }

    #[test]
    fn people_take_turns_and_absences_are_skipped() {
        let mut d = setup();
        let people: Vec<u32> = d.cleaning_pool().into_iter().take(4).collect();
        let id = d.save_cleaning_schedule(schedule("Toilets", CleaningWhen::EveryWeeks { weeks: 1, weekday: 5 }, CleaningWho::People { people: people.clone(), per_time: 2 }, "2026-12-05")).unwrap_or(0);
        let times = d.cleaning_times("2026-12-05", "2026-12-12");
        assert_eq!(times[0].people, people[..2]);
        assert_eq!(times[1].people, people[2..4]);
        // The first person is away the first Saturday: the next one cleans.
        d.absences.push(crate::absences::Absence { id: 1, person: Some(people[0]), from: "2026-12-05".into(), to: "2026-12-05".into(), notes: None, event: None, witnessing_only: false });
        let again = d.cleaning_times("2026-12-05", "2026-12-05");
        assert_eq!(again[0].people, people[1..3]);
        // A change of one time: other people, then undone.
        d.set_cleaning_change(id, "2026-12-05", Some(CleaningChange { people: vec![people[3]], ..Default::default() }));
        assert_eq!(d.cleaning_times("2026-12-05", "2026-12-05")[0].people, [people[3]]);
        assert!(d.cleaning_times("2026-12-05", "2026-12-05")[0].changed);
        d.set_cleaning_change(id, "2026-12-05", None);
        assert!(!d.cleaning_times("2026-12-05", "2026-12-05")[0].changed);
        // Counted per person.
        assert!(d.cleaning_per_person("2026-12-05", "2026-12-31").iter().all(|(_, n)| *n > 0));
    }

    #[test]
    fn schedules_are_checked() {
        let mut d = setup();
        assert!(d.save_cleaning_schedule(schedule(" ", CleaningWhen::default(), CleaningWho::Everyone { per_time: 1 }, "2026-12-01")).is_err());
        assert!(d.save_cleaning_schedule(schedule("x", CleaningWhen::AfterMeetings { midweek: None, weekend: None }, CleaningWho::Everyone { per_time: 1 }, "2026-12-01")).is_err());
        assert!(d.save_cleaning_schedule(schedule("x", CleaningWhen::default(), CleaningWho::Groups { order: vec![999], each: 1 }, "2026-12-01")).is_err());
        assert!(d.save_cleaning_schedule(schedule("x", CleaningWhen::default(), CleaningWho::Everyone { per_time: 1 }, "soon")).is_err());
        assert!(d.save_cleaning_schedule(schedule("x", CleaningWhen::Monthly { nth: 6, weekday: 0 }, CleaningWho::Everyone { per_time: 1 }, "2026-12-01")).is_err());
        assert!(d.save_cleaning_schedule(schedule("x", CleaningWhen::default(), CleaningWho::Everyone { per_time: 1 }, "2026-12-01")).is_ok());
        assert!(d.save_cleaning_schedule(schedule("X", CleaningWhen::default(), CleaningWho::Everyone { per_time: 1 }, "2026-12-01")).is_err(), "names are unique");
    }
}
