//! Kingdom Hall maintenance (*Departments › Maintenance*, M-05): tasks with dates, grouped in
//! categories and marked with labels, each looked after by several people with the *Maintenance*
//! privilege. The people report from *My assignments* whether they could finish it, with a note:
//! a task stays open until someone reports it done (a repeating task is then due again after its
//! interval). Reports are the people's own data (every member writes them, like their absences).
//!
//! Maintenance does not collide with meeting parts, only with absences on the due day.

use crate::events::add_days;
use crate::people::{fold, parse_date, Directory, Label, LabelColor};
use crate::privileges::Privilege;
use theo_i18n::tr;

/// The categories and labels of maintenance tasks (`maintenance_settings`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MaintenanceSettings {
    pub categories: Vec<Label>,
    pub labels: Vec<Label>,
}

/// What someone who looks after a task reports (`maintenance_reports`): done or not, and a note.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MaintenanceReport {
    pub id: u32,
    pub task: u32,
    pub person: u32,
    /// `YYYY-MM-DD`.
    pub date: String,
    pub done: bool,
    pub note: Option<String>,
}

/// Where a task is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskState {
    /// Open, not due yet (or with no date).
    Open,
    /// Open and its day has passed.
    Overdue,
    /// Done (a one-off task); a repeating task is open again for its next date.
    Done,
}

/// Which of the two lists of [`MaintenanceSettings`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagList {
    Category,
    Label,
}

impl Directory {
    /// When the task was last done: set by a planner, or the latest *done* report.
    pub fn maintenance_last_done(&self, task: u32) -> Option<String> {
        let t = self.maintenance_task(task)?;
        let reported = self.maintenance_reports.iter().filter(|r| r.task == task && r.done).map(|r| r.date.clone()).max();
        t.last_done.clone().into_iter().chain(reported).max()
    }

    /// The task's next date: a repeating task `every_days` after it was last done (or its date
    /// if not done since); a one-off task its date until it is done (then none).
    pub fn maintenance_next(&self, task: u32) -> Option<String> {
        let t = self.maintenance_task(task)?;
        let last = self.maintenance_last_done(task);
        match (t.every_days, last) {
            (Some(n), Some(done)) if t.due.as_ref().is_none_or(|d| done >= *d) => add_days(&done, i64::from(n)),
            (Some(_), _) => t.due.clone(),
            (None, Some(_)) => None,
            (None, None) => t.due.clone(),
        }
    }

    pub fn maintenance_state(&self, task: u32, today: &str) -> TaskState {
        let Some(t) = self.maintenance_task(task) else { return TaskState::Done };
        if t.every_days.is_none() && self.maintenance_last_done(task).is_some() {
            return TaskState::Done;
        }
        match self.maintenance_next(task) {
            Some(d) if d.as_str() < today => TaskState::Overdue,
            _ => TaskState::Open,
        }
    }

    /// The reports of a task, newest first.
    pub fn maintenance_reports_of(&self, task: u32) -> Vec<&MaintenanceReport> {
        let mut v: Vec<&MaintenanceReport> = self.maintenance_reports.iter().filter(|r| r.task == task).collect();
        v.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
        v
    }

    /// A person reports on a task they look after: done or not, with a note (required when not
    /// done, so the others know why it is still open).
    pub fn report_maintenance(&mut self, task: u32, person: u32, date: &str, done: bool, note: &str) -> Result<u32, String> {
        let t = self.maintenance_task(task).ok_or_else(|| tr("service-maintenance-error-gone"))?;
        if !t.people.contains(&person) {
            return Err(tr("service-maintenance-error-not-yours"));
        }
        if parse_date(date).is_none() {
            return Err(tr("service-maintenance-error-date"));
        }
        // The day it was done (or tried): today or before.
        if date > crate::people::today_iso().as_str() {
            return Err(tr("service-maintenance-error-future"));
        }
        let note = Some(note.trim().to_string()).filter(|n| !n.is_empty());
        if !done && note.is_none() {
            return Err(tr("service-maintenance-error-note"));
        }
        let id = self.maintenance_reports.iter().map(|r| r.id).max().unwrap_or(0) + 1;
        self.maintenance_reports.push(MaintenanceReport { id, task, person, date: date.into(), done, note });
        Ok(id)
    }

    /// People who may look after maintenance tasks: the *Maintenance* privilege, not moved away.
    pub fn maintenance_people(&self) -> Vec<u32> {
        self.people.iter().filter(|p| p.moved_away.is_none() && p.privileges.contains(&Privilege::Maintenance)).map(|p| p.id).collect()
    }

    /// Who of a task's people is away on its next date.
    pub fn maintenance_away(&self, task: u32) -> Vec<u32> {
        let (Some(t), Some(date)) = (self.maintenance_task(task), self.maintenance_next(task)) else { return Vec::new() };
        t.people.iter().copied().filter(|p| self.is_away(*p, &date)).collect()
    }

    // ----- categories and labels -----

    fn tag_list(&self, list: TagList) -> &Vec<Label> {
        match list {
            TagList::Category => &self.maintenance_settings.categories,
            TagList::Label => &self.maintenance_settings.labels,
        }
    }

    pub fn maintenance_tag(&self, list: TagList, id: u32) -> Option<&Label> {
        self.tag_list(list).iter().find(|l| l.id == id)
    }

    /// Adds (`id` None) or renames a category or label; names are unique in their list.
    pub fn save_maintenance_tag(&mut self, list: TagList, id: Option<u32>, name: &str, color: LabelColor) -> Result<u32, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(tr("service-maintenance-error-tag-name"));
        }
        if self.tag_list(list).iter().any(|l| Some(l.id) != id && fold(&l.name) == fold(name)) {
            return Err(tr("service-maintenance-error-tag-taken"));
        }
        let v = match list {
            TagList::Category => &mut self.maintenance_settings.categories,
            TagList::Label => &mut self.maintenance_settings.labels,
        };
        let new_id = id.unwrap_or_else(|| v.iter().map(|l| l.id).max().unwrap_or(0) + 1);
        match v.iter_mut().find(|l| l.id == new_id) {
            Some(l) => {
                l.name = name.into();
                l.color = color;
            }
            None => v.push(Label { id: new_id, name: name.into(), color }),
        }
        Ok(new_id)
    }

    /// Deletes a category or label; tasks lose it.
    pub fn delete_maintenance_tag(&mut self, list: TagList, id: u32) {
        match list {
            TagList::Category => {
                self.maintenance_settings.categories.retain(|l| l.id != id);
                for t in self.maintenance_tasks.iter_mut().filter(|t| t.category == Some(id)) {
                    t.category = None;
                }
            }
            TagList::Label => {
                self.maintenance_settings.labels.retain(|l| l.id != id);
                for t in &mut self.maintenance_tasks {
                    t.labels.retain(|l| *l != id);
                }
            }
        }
    }

    // ----- statistics -----

    /// (category or `None`, open, overdue, done) of all tasks on `today`.
    pub fn maintenance_by_category(&self, today: &str) -> Vec<(Option<u32>, usize, usize, usize)> {
        let mut keys: Vec<Option<u32>> = self.maintenance_settings.categories.iter().map(|c| Some(c.id)).collect();
        keys.push(None);
        keys.into_iter()
            .map(|k| {
                let tasks = self.maintenance_tasks.iter().filter(|t| t.category == k);
                let (mut open, mut overdue, mut done) = (0, 0, 0);
                for t in tasks {
                    match self.maintenance_state(t.id, today) {
                        TaskState::Open => open += 1,
                        TaskState::Overdue => overdue += 1,
                        TaskState::Done => done += 1,
                    }
                }
                (k, open, overdue, done)
            })
            .filter(|(_, o, v, d)| o + v + d > 0)
            .collect()
    }

    /// (person, reports done, reports not done) from `from` to `to`, most done first.
    pub fn maintenance_per_person(&self, from: &str, to: &str) -> Vec<(u32, usize, usize)> {
        let mut count: std::collections::BTreeMap<u32, (usize, usize)> = std::collections::BTreeMap::new();
        for p in self.maintenance_people() {
            count.insert(p, (0, 0));
        }
        for r in self.maintenance_reports.iter().filter(|r| r.date.as_str() >= from && r.date.as_str() <= to) {
            let e = count.entry(r.person).or_default();
            if r.done {
                e.0 += 1;
            } else {
                e.1 += 1;
            }
        }
        let mut v: Vec<(u32, usize, usize)> = count.into_iter().map(|(p, (d, n))| (p, d, n)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::duties::MaintenanceDraft;

    fn setup() -> (Directory, Vec<u32>) {
        let mut d = crate::demo::demo_directory(30);
        d.maintenance_tasks.clear();
        d.maintenance_reports.clear();
        d.maintenance_settings = MaintenanceSettings::default();
        d.absences.clear();
        let ids: Vec<u32> = d.people.iter().filter(|p| p.moved_away.is_none() && p.publisher_type.is_baptised()).map(|p| p.id).take(3).collect();
        for p in &ids {
            d.set_privilege(*p, Privilege::Maintenance, true);
        }
        (d, ids)
    }

    #[test]
    fn a_task_stays_open_until_someone_reports_it_done() {
        let (mut d, people) = setup();
        let id = d.save_maintenance_task(None, &MaintenanceDraft { title: "Fix the door".into(), due: "2026-11-10".into(), people: people.clone(), ..Default::default() }).unwrap_or(0);
        assert_eq!(d.maintenance_state(id, "2026-11-05"), TaskState::Open);
        assert_eq!(d.maintenance_state(id, "2026-11-11"), TaskState::Overdue);
        // Not done: a note is required, and the task stays open.
        assert!(d.report_maintenance(id, people[0], "2026-11-11", false, " ").is_err());
        assert!(d.report_maintenance(id, people[0], "2026-11-11", false, "The part has not arrived").is_ok());
        assert_eq!(d.maintenance_state(id, "2026-11-11"), TaskState::Overdue);
        // Someone not on the task cannot report.
        let other = d.people.iter().find(|p| !people.contains(&p.id)).map(|p| p.id).unwrap_or(0);
        assert!(d.report_maintenance(id, other, "2026-11-12", true, "").is_err());
        // Done: closed.
        assert!(d.report_maintenance(id, people[1], "2026-11-12", true, "").is_ok());
        assert_eq!(d.maintenance_state(id, "2026-11-12"), TaskState::Done);
        // Not in the future.
        assert!(d.report_maintenance(id, people[1], "2999-01-01", true, "").is_err());
        assert_eq!(d.maintenance_reports_of(id).len(), 2);
    }

    #[test]
    fn a_repeating_task_is_due_again_after_it_is_reported_done() {
        let (mut d, people) = setup();
        let id = d.save_maintenance_task(None, &MaintenanceDraft { title: "Filters".into(), every_days: Some(90), due: "2026-12-01".into(), people: people.clone(), ..Default::default() }).unwrap_or(0);
        assert!(d.report_maintenance(id, people[0], "2026-12-03", true, "").is_ok());
        assert_eq!(d.maintenance_next(id).as_deref(), Some("2027-03-03"));
        assert_eq!(d.maintenance_state(id, "2026-12-04"), TaskState::Open);
    }

    #[test]
    fn only_people_with_the_privilege_look_after_tasks() {
        let (mut d, people) = setup();
        let other = d.people.iter().find(|p| !people.contains(&p.id) && p.moved_away.is_none()).map(|p| p.id).unwrap_or(0);
        let id = d.save_maintenance_task(None, &MaintenanceDraft { title: "Roof".into(), people: vec![people[0], other], ..Default::default() }).unwrap_or(0);
        assert_eq!(d.maintenance_task(id).map(|t| t.people.clone()), Some(vec![people[0]]));
    }

    #[test]
    fn categories_and_labels() {
        let (mut d, people) = setup();
        let cat = d.save_maintenance_tag(TagList::Category, None, "Electricity", LabelColor::Yellow).unwrap_or(0);
        let urgent = d.save_maintenance_tag(TagList::Label, None, "Urgent", LabelColor::Red).unwrap_or(0);
        assert!(d.save_maintenance_tag(TagList::Category, None, "electricity", LabelColor::Blue).is_err());
        let id = d.save_maintenance_task(None, &MaintenanceDraft { title: "Lamps".into(), category: Some(cat), labels: vec![urgent, 99], due: "2026-12-01".into(), people, ..Default::default() }).unwrap_or(0);
        assert_eq!(d.maintenance_task(id).map(|t| (t.category, t.labels.clone())), Some((Some(cat), vec![urgent])));
        assert_eq!(d.maintenance_by_category("2026-12-05"), vec![(Some(cat), 0, 1, 0)]);
        d.delete_maintenance_tag(TagList::Label, urgent);
        assert!(d.maintenance_task(id).is_some_and(|t| t.labels.is_empty()));
    }
}
