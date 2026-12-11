//! How long a congregation keeps its plans and reports: three years. Older meetings, duties,
//! shifts, reports, attendance, absences and notices are removed by an administrator's app, so a
//! congregation does not grow without end (and stays within the server's limits, schema v6).
//! Territories and their history stay: they are kept as long as the territory.

use crate::people::Directory;
use crate::reports::Ym;

/// Years a congregation keeps what happened.
pub const KEEP_YEARS: i32 = 3;

/// The first day still kept on `today` (`YYYY-MM-DD`): the same day three years earlier.
pub fn cutoff(today: &str) -> Option<String> {
    let (y, m, d) = crate::people::parse_date(today)?;
    // 29 February three years later is not a day: the 28th.
    let d = if m == 2 && d == 29 { 28 } else { d };
    Some(format!("{:04}-{m:02}-{d:02}", y - KEEP_YEARS))
}

impl Directory {
    /// Removes what is older than `cutoff` (`YYYY-MM-DD`). Returns how many things went.
    pub fn forget_before(&mut self, cutoff: &str) -> usize {
        let Some((y, m, _)) = crate::people::parse_date(cutoff) else { return 0 };
        let first: Ym = (y, m);
        let old = |date: &str| !date.is_empty() && date < cutoff;
        let mut n = 0;
        let mut keep = |gone: bool| {
            n += usize::from(gone);
            !gone
        };
        self.midweek_weeks.retain(|w| keep(old(&w.monday)));
        self.weekend_weeks.retain(|w| keep(old(&w.monday)));
        self.duty_meetings.retain(|w| keep(old(&w.monday)));
        self.service_meetings.retain(|x| keep(old(&x.date)));
        self.shifts.retain(|x| keep(old(&x.date)));
        self.outgoing_talks.retain(|x| keep(old(&x.date)));
        self.care_turns.retain(|x| keep(old(&x.date)));
        self.notices.retain(|x| keep(old(&x.date)));
        self.ministry_log.retain(|x| keep(old(&x.date)));
        self.maintenance_reports.retain(|x| keep(old(&x.date)));
        self.absences.retain(|x| keep(old(&x.to)));
        self.own_absences.retain(|x| keep(old(&x.to)));
        self.events.retain(|x| keep(old(if x.to.is_empty() { &x.from } else { &x.to })));
        self.reports.retain(|r| keep(r.month < first));
        self.attendance.retain(|a| keep(a.month < first));
        self.aux_short_months.retain(|ym| keep(*ym < first));
        self.aux_plans.retain(|(_, ym)| keep(*ym < first));
        self.ministry_carried.retain(|(_, ym)| keep(*ym < first));
        for t in &mut self.care_tasks {
            t.visits.retain(|v| keep(old(&v.date)));
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_years_are_kept() {
        assert_eq!(cutoff("2026-12-11").as_deref(), Some("2023-12-11"));
        assert_eq!(cutoff("2028-02-29").as_deref(), Some("2025-02-28"));
        let mut d = crate::demo::demo_directory(12);
        let before = (d.reports.len(), d.midweek_weeks.len());
        // Nothing of the demo is that old.
        assert_eq!(d.forget_before("2020-01-01"), 0);
        // Everything before a day in the future goes.
        let gone = d.forget_before("2100-01-01");
        assert!(gone > 0 && d.reports.is_empty() && d.midweek_weeks.is_empty(), "{before:?} {gone}");
    }
}
