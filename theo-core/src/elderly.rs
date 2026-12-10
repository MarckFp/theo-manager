//! Elderly care (*Users › Elderly care*, `docs/model/m14-elderly-care.md`): help for older or ill
//! ones of the congregation. Each task is one kind of help for one person (a ride to the meetings,
//! a care visit, or a kind the congregation adds), who gives it, when, and a short history of the
//! visits and rides that took place.
//!
//! Two kinds are built in (Transport and Care visit): their names follow the language until a
//! planner renames them. The congregation adds its own kinds.

use crate::people::{fold, parse_date, Directory};
use crate::tasks::TaskSchedule;
use theo_i18n::tr;

/// The kinds of help every congregation starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BuiltInCare {
    /// A ride from home to the Kingdom Hall and back.
    Transport,
    /// A visit to cheer up an older or ill one.
    Visit,
}

impl BuiltInCare {
    pub const ALL: [BuiltInCare; 2] = [BuiltInCare::Transport, BuiltInCare::Visit];

    pub fn label(self) -> String {
        match self {
            BuiltInCare::Transport => tr("users-care-kind-transport"),
            BuiltInCare::Visit => tr("users-care-kind-visit"),
        }
    }

    /// Its id in [`Directory::care_kinds`]: 1 and 2 (the congregation's own kinds come after).
    pub fn id(self) -> u32 {
        match self {
            BuiltInCare::Transport => 1,
            BuiltInCare::Visit => 2,
        }
    }
}

/// A kind of help.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CareKind {
    pub id: u32,
    /// Empty for a built-in kind that was not renamed: its name follows the language.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub built_in: Option<BuiltInCare>,
}

impl CareKind {
    /// The name to show.
    pub fn label(&self) -> String {
        match (self.name.trim(), self.built_in) {
            ("", Some(b)) => b.label(),
            (name, _) => name.to_string(),
        }
    }
}

/// A visit or ride that took place (the history of a task).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CareVisit {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Who gave the help.
    #[serde(default)]
    pub by: Option<u32>,
    #[serde(default)]
    pub note: Option<String>,
}

/// One kind of help for one person.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CareTask {
    pub id: u32,
    /// A [`CareKind`] id.
    pub kind: u32,
    /// The person who is helped.
    pub person: u32,
    /// Who helps (people with the Elderly care privilege are proposed first).
    #[serde(default)]
    pub helpers: Vec<u32>,
    /// When; `None`: whenever it is needed.
    #[serde(default)]
    pub schedule: Option<TaskSchedule>,
    /// Short practical notes (address, what to bring). Not health details (R-020).
    #[serde(default)]
    pub notes: Option<String>,
    /// The visits and rides that took place, oldest first.
    #[serde(default)]
    pub visits: Vec<CareVisit>,
}

impl CareTask {
    /// The newest visit or ride.
    pub fn last_visit(&self) -> Option<&CareVisit> {
        self.visits.iter().max_by(|a, b| a.date.cmp(&b.date))
    }
}

/// What the task dialog saves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CareTaskDraft {
    pub kind: u32,
    pub person: u32,
    pub helpers: Vec<u32>,
    pub schedule: Option<TaskSchedule>,
    pub notes: String,
}

impl Directory {
    /// Every kind of help: the built-in ones (also before anything was saved), then the
    /// congregation's own, by name.
    pub fn care_kind_list(&self) -> Vec<CareKind> {
        let mut out: Vec<CareKind> = BuiltInCare::ALL
            .iter()
            .filter_map(|b| match self.care_kinds.iter().find(|k| k.built_in == Some(*b)) {
                Some(k) => Some(k.clone()),
                // Removed by the congregation: a stored list without it.
                None if !self.care_kinds.is_empty() => None,
                None => Some(CareKind { id: b.id(), name: String::new(), built_in: Some(*b) }),
            })
            .collect();
        let mut own: Vec<CareKind> = self.care_kinds.iter().filter(|k| k.built_in.is_none()).cloned().collect();
        own.sort_by_cached_key(|k| fold(&k.name));
        out.extend(own);
        out
    }

    pub fn care_kind(&self, id: u32) -> Option<CareKind> {
        self.care_kind_list().into_iter().find(|k| k.id == id)
    }

    /// Adds (`id` None) or renames a kind of help. An empty name gives a built-in kind its own
    /// name back.
    pub fn save_care_kind(&mut self, id: Option<u32>, name: &str) -> Result<u32, String> {
        let name = name.trim();
        let built_in = id.and_then(|i| self.care_kind(i)).and_then(|k| k.built_in);
        if name.is_empty() && built_in.is_none() {
            return Err(tr("users-care-kind-error-name"));
        }
        let taken = self.care_kind_list().iter().any(|k| Some(k.id) != id && !name.is_empty() && fold(&k.label()) == fold(name));
        if taken {
            return Err(tr("users-care-kind-error-taken"));
        }
        // From now on the list is stored (with the built-in kinds that are still there).
        self.care_kinds = self.care_kind_list();
        let new_id = id.unwrap_or_else(|| self.care_kinds.iter().map(|k| k.id).max().unwrap_or(0).max(2) + 1);
        // A built-in kind keeps following the language while its name is the built-in one.
        let stored = match built_in {
            Some(b) if name.is_empty() || fold(name) == fold(&b.label()) => String::new(),
            _ => name.to_string(),
        };
        match self.care_kinds.iter_mut().find(|k| k.id == new_id) {
            Some(k) => k.name = stored,
            None => self.care_kinds.push(CareKind { id: new_id, name: stored, built_in: None }),
        }
        Ok(new_id)
    }

    /// Removes a kind of help that no task uses.
    pub fn delete_care_kind(&mut self, id: u32) -> Result<(), String> {
        if self.care_tasks.iter().any(|t| t.kind == id) {
            return Err(tr("users-care-kind-error-used"));
        }
        self.care_kinds = self.care_kind_list();
        self.care_kinds.retain(|k| k.id != id);
        Ok(())
    }

    pub fn care_task(&self, id: u32) -> Option<&CareTask> {
        self.care_tasks.iter().find(|t| t.id == id)
    }

    /// Adds (`id` None) or changes a task. One task per person and kind of help.
    pub fn save_care_task(&mut self, id: Option<u32>, draft: CareTaskDraft) -> Result<u32, String> {
        if self.care_kind(draft.kind).is_none() {
            return Err(tr("users-care-error-kind"));
        }
        if self.person(draft.person).is_none_or(|p| p.moved_away.is_some()) {
            return Err(tr("users-care-error-person"));
        }
        if self.care_tasks.iter().any(|t| Some(t.id) != id && t.person == draft.person && t.kind == draft.kind) {
            return Err(tr("users-care-error-taken"));
        }
        let schedule = draft.schedule.map(crate::tasks::checked).transpose()?;
        let helpers: Vec<u32> = draft.helpers.into_iter().filter(|p| *p != draft.person && self.person(*p).is_some_and(|x| x.moved_away.is_none())).collect();
        let notes = Some(draft.notes.trim().to_string()).filter(|n| !n.is_empty());
        let new_id = id.unwrap_or_else(|| self.care_tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1);
        let visits = self.care_task(new_id).map(|t| t.visits.clone()).unwrap_or_default();
        let task = CareTask { id: new_id, kind: draft.kind, person: draft.person, helpers, schedule, notes, visits };
        match self.care_tasks.iter_mut().find(|t| t.id == new_id) {
            Some(slot) => *slot = task,
            None => self.care_tasks.push(task),
        }
        Ok(new_id)
    }

    pub fn delete_care_task(&mut self, id: u32) {
        self.care_tasks.retain(|t| t.id != id);
    }

    /// Records a visit or ride that took place (not in the future).
    pub fn record_care_visit(&mut self, task: u32, date: &str, by: Option<u32>, note: &str, today: &str) -> Result<(), String> {
        if parse_date(date).is_none() {
            return Err(tr("users-care-error-date"));
        }
        if date > today {
            return Err(tr("users-care-error-future"));
        }
        let note = Some(note.trim().to_string()).filter(|n| !n.is_empty());
        let t = self.care_tasks.iter_mut().find(|t| t.id == task).ok_or_else(|| tr("users-care-error-task"))?;
        t.visits.push(CareVisit { date: date.to_string(), by, note });
        t.visits.sort_by(|a, b| a.date.cmp(&b.date));
        Ok(())
    }

    /// Removes visit number `index` (in date order) of a task.
    pub fn delete_care_visit(&mut self, task: u32, index: usize) {
        if let Some(t) = self.care_tasks.iter_mut().find(|t| t.id == task)
            && index < t.visits.len()
        {
            t.visits.remove(index);
        }
    }

    /// A person leaves the data: their tasks go, and they stop helping and being named.
    pub(crate) fn drop_from_care(&mut self, person: u32) {
        self.care_tasks.retain(|t| t.person != person);
        for t in &mut self.care_tasks {
            t.helpers.retain(|p| *p != person);
            for v in &mut t.visits {
                if v.by == Some(person) {
                    v.by = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transport_and_visits_are_there_from_the_start() {
        let d = Directory::default();
        let kinds = d.care_kind_list();
        assert_eq!(kinds.iter().map(|k| k.built_in).collect::<Vec<_>>(), vec![Some(BuiltInCare::Transport), Some(BuiltInCare::Visit)]);
        assert!(kinds.iter().all(|k| k.name.is_empty()));
    }

    #[test]
    fn kinds_can_be_added_renamed_and_removed() {
        let mut d = crate::demo::demo_directory(10);
        assert!(d.save_care_kind(None, " ").is_err());
        let shop = d.save_care_kind(None, "Shopping").unwrap_or(0);
        assert!(shop > 2);
        assert!(d.save_care_kind(None, "shopping").is_err());
        // A built-in kind renamed, then back to its own name.
        assert!(d.save_care_kind(Some(1), "Rides").is_ok());
        assert_eq!(d.care_kind(1).map(|k| k.label()).as_deref(), Some("Rides"));
        assert!(d.save_care_kind(Some(1), "").is_ok());
        assert_eq!(d.care_kind(1).map(|k| k.name), Some(String::new()));
        // A kind in use stays.
        let person = d.people.first().map(|p| p.id).unwrap_or(0);
        let task = d.save_care_task(None, CareTaskDraft { kind: shop, person, ..CareTaskDraft::default() }).unwrap_or(0);
        assert!(d.delete_care_kind(shop).is_err());
        d.delete_care_task(task);
        assert!(d.delete_care_kind(shop).is_ok());
        assert!(d.delete_care_kind(2).is_ok());
        assert!(d.care_kind_list().iter().all(|k| k.id != 2), "a removed built-in kind stays removed");
    }

    #[test]
    fn tasks_have_one_kind_per_person_and_a_history() {
        let mut d = crate::demo::demo_directory(10);
        let ids: Vec<u32> = d.people.iter().map(|p| p.id).take(3).collect();
        let (elder, helper, other) = (ids[0], ids[1], ids[2]);
        let draft = CareTaskDraft { kind: 1, person: elder, helpers: vec![helper, elder, 999], ..CareTaskDraft::default() };
        let id = d.save_care_task(None, draft.clone()).unwrap_or(0);
        assert_eq!(d.care_task(id).map(|t| t.helpers.clone()), Some(vec![helper]), "not the person helped, not unknown people");
        assert!(d.save_care_task(None, draft).is_err(), "one transport per person");
        assert!(d.save_care_task(None, CareTaskDraft { kind: 2, person: elder, ..CareTaskDraft::default() }).is_ok());
        assert!(d.save_care_task(None, CareTaskDraft { kind: 99, person: other, ..CareTaskDraft::default() }).is_err());

        assert!(d.record_care_visit(id, "2026-12-20", Some(helper), "", "2026-12-10").is_err(), "not in the future");
        assert!(d.record_care_visit(id, "2026-12-01", Some(helper), " Fine ", "2026-12-10").is_ok());
        assert!(d.record_care_visit(id, "2026-11-01", None, "", "2026-12-10").is_ok());
        assert_eq!(d.care_task(id).and_then(|t| t.last_visit()).map(|v| v.date.clone()).as_deref(), Some("2026-12-01"));
        // Saving the task again keeps its history.
        assert!(d.save_care_task(Some(id), CareTaskDraft { kind: 1, person: elder, ..CareTaskDraft::default() }).is_ok());
        assert_eq!(d.care_task(id).map(|t| t.visits.len()), Some(2));

        // The helper leaves: they stop helping and are no longer named in the history.
        d.drop_from_care(helper);
        assert!(d.care_task(id).is_some_and(|t| t.helpers.is_empty() && t.visits.iter().all(|v| v.by.is_none())));
        d.drop_from_care(elder);
        assert!(d.care_tasks.iter().all(|t| t.person != elder));
    }

    #[test]
    fn helpers_see_the_times_in_my_assignments() {
        let mut d = crate::demo::demo_directory(10);
        let ids: Vec<u32> = d.people.iter().map(|p| p.id).take(2).collect();
        let today = crate::people::today_iso();
        let schedule = TaskSchedule { from: today.clone(), to: today.clone(), repeat: crate::tasks::Repeat::Weekly, ..TaskSchedule::default() };
        let draft = CareTaskDraft { kind: 1, person: ids[0], helpers: vec![ids[1]], schedule: Some(schedule), notes: String::new() };
        let id = d.save_care_task(None, draft).unwrap_or(0);
        let mine = d.my_assignments(ids[1], &today);
        assert!(mine.iter().any(|a| a.kind == crate::assignments::AssignmentKind::ElderlyCare && a.record == id && a.date == today));
        assert!(d.my_assignments(ids[0], &today).iter().all(|a| a.kind != crate::assignments::AssignmentKind::ElderlyCare));
    }
}
