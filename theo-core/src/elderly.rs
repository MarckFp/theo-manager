//! Elderly care (*Users › Elderly care*, `docs/model/m14-elderly-care.md`): help for older or ill
//! ones of the congregation. Each task is one kind of help for one person (a ride to the meetings,
//! a care visit, or a kind the congregation adds), who gives it, when, and a short history of the
//! visits and rides that took place.
//!
//! Two kinds are built in (Transport and Care visit): their names follow the language until a
//! planner renames them. The congregation adds its own kinds.
//!
//! **Turns** (like the departments): every kind of help has the people who may give it; a task
//! says on which weekdays the help is needed and how many help each time. *Fill month* makes a
//! turn for every such day (not when the person helped or the whole congregation is away) and
//! gives each turn helpers in rotation, skipping people who are away or already help someone
//! that day. Planners change any turn, then send: helpers see their turns in *My assignments*.

use crate::people::{fold, parse_date, Directory};
use crate::reports::Ym;
use crate::service_meetings::SendStatus;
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
    /// Who may give this kind of help (the turns are filled from them).
    #[serde(default)]
    pub helpers: Vec<u32>,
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
    /// Who may help this person. Empty: everyone who gives this kind of help.
    #[serde(default)]
    pub helpers: Vec<u32>,
    /// Set days of an older version (before the turns). Kept for the helpers' assignments.
    #[serde(default)]
    pub schedule: Option<TaskSchedule>,
    /// The weekdays the help is needed (0 = Sunday … 6 = Saturday). Empty: whenever it is needed
    /// (no turns).
    #[serde(default)]
    pub days: Vec<u8>,
    /// The time (`HH:MM`), if there is one.
    #[serde(default)]
    pub time: Option<String>,
    /// How many help each time.
    #[serde(default = "one")]
    pub per_turn: u8,
    /// Short practical notes (address, what to bring). Not health details (R-020).
    #[serde(default)]
    pub notes: Option<String>,
    /// The visits and rides that took place, oldest first.
    #[serde(default)]
    pub visits: Vec<CareVisit>,
}

fn one() -> u8 {
    1
}

/// A turn as everyone sees it once sent.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CareTurnVersion {
    pub date: String,
    #[serde(default)]
    pub time: Option<String>,
    #[serde(default)]
    pub helpers: Vec<u32>,
}

/// One day of a task: who helps that day.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CareTurn {
    pub id: u32,
    /// A [`CareTask`] id.
    pub task: u32,
    /// `YYYY-MM-DD`.
    pub date: String,
    #[serde(default)]
    pub time: Option<String>,
    #[serde(default)]
    pub helpers: Vec<u32>,
    /// What everyone sees (the version sent last).
    #[serde(default)]
    pub sent: Option<CareTurnVersion>,
    /// Deleted after it was sent: everyone sees it until the next send.
    #[serde(default)]
    pub removed: bool,
}

impl CareTurn {
    pub fn current(&self) -> CareTurnVersion {
        CareTurnVersion { date: self.date.clone(), time: self.time.clone(), helpers: self.helpers.clone() }
    }

    pub fn status(&self) -> SendStatus {
        match &self.sent {
            None => SendStatus::NotSent,
            Some(_) if self.removed => SendStatus::Removed,
            Some(v) if *v == self.current() => SendStatus::Sent,
            Some(_) => SendStatus::Changed,
        }
    }
}

/// Can someone help in a turn?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CareFit {
    Available,
    /// Has an absence that day.
    Away,
    /// Already helps in another turn that day.
    BusyThatDay,
    /// Not among the people who may give this help.
    NotListed,
}

impl CareFit {
    pub fn label(self) -> String {
        tr(match self {
            CareFit::Available => "service-fit-available",
            CareFit::Away => "service-fit-away",
            CareFit::BusyThatDay => "users-care-fit-busy",
            CareFit::NotListed => "users-care-fit-not-listed",
        })
    }
}

/// What *Fill month* did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CareFillReport {
    pub added: usize,
    /// Helpers given.
    pub assigned: usize,
    /// Places left without a helper because nobody was available.
    pub left: usize,
}

fn month_of(iso: &str) -> Option<Ym> {
    parse_date(iso).map(|(y, m, _)| (y, m))
}

fn day_number(iso: &str) -> Option<i64> {
    parse_date(iso).map(crate::prefs::days_from_ymd)
}

/// The figures of the Statistics tab.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CareStats {
    /// Sent turns.
    pub turns: usize,
    /// Sent turns with fewer helpers than the help asks for.
    pub short: usize,
    /// Visits and rides recorded on the help.
    pub visits: usize,
    /// Turns per helper, most first; everyone who may help is there, with 0 too.
    pub per_helper: Vec<(u32, usize)>,
    /// Turns per kind of help, most first.
    pub per_kind: Vec<(u32, usize)>,
    /// Turns per person helped, most first.
    pub per_helped: Vec<(u32, usize)>,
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
    pub days: Vec<u8>,
    pub time: String,
    pub per_turn: u8,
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
                None => Some(CareKind { id: b.id(), name: String::new(), built_in: Some(*b), helpers: Vec::new() }),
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
            None => self.care_kinds.push(CareKind { id: new_id, name: stored, built_in: None, helpers: Vec::new() }),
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
        let time = Some(draft.time.trim().to_string()).filter(|t| !t.is_empty());
        if time.as_deref().is_some_and(|t| !crate::service_meetings::valid_time(t)) {
            return Err(tr("service-error-time"));
        }
        let mut days: Vec<u8> = draft.days.into_iter().filter(|d| *d < 7).collect();
        days.sort_unstable();
        days.dedup();
        let per_turn = draft.per_turn.clamp(1, 9);
        let new_id = id.unwrap_or_else(|| self.care_tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1);
        let visits = self.care_task(new_id).map(|t| t.visits.clone()).unwrap_or_default();
        let task = CareTask { id: new_id, kind: draft.kind, person: draft.person, helpers, schedule, notes, visits, days, time, per_turn };
        match self.care_tasks.iter_mut().find(|t| t.id == new_id) {
            Some(slot) => *slot = task,
            None => self.care_tasks.push(task),
        }
        Ok(new_id)
    }

    /// Deletes a task and its turns.
    pub fn delete_care_task(&mut self, id: u32) {
        self.care_tasks.retain(|t| t.id != id);
        self.care_turns.retain(|t| t.task != id);
    }

    /// Who may give a kind of help.
    pub fn set_care_kind_helpers(&mut self, kind: u32, helpers: Vec<u32>) {
        self.care_kinds = self.care_kind_list();
        let helpers: Vec<u32> = helpers.into_iter().filter(|p| self.person(*p).is_some_and(|x| x.moved_away.is_none())).collect();
        if let Some(k) = self.care_kinds.iter_mut().find(|k| k.id == kind) {
            k.helpers = helpers;
        }
    }

    /// Who may help in a task: its own list, else everyone who gives its kind of help (never the
    /// person helped, never someone who moved away).
    pub fn care_eligible(&self, task: &CareTask) -> Vec<u32> {
        let list = if task.helpers.is_empty() { self.care_kind(task.kind).map(|k| k.helpers).unwrap_or_default() } else { task.helpers.clone() };
        list.into_iter().filter(|p| *p != task.person && self.person(*p).is_some_and(|x| x.moved_away.is_none())).collect()
    }

    // ----- turns -----

    pub fn care_turn(&self, id: u32) -> Option<&CareTurn> {
        self.care_turns.iter().find(|t| t.id == id)
    }

    /// The turns of a month as planners see them (removed ones too), by date and time.
    pub fn care_turns_in(&self, ym: Ym) -> Vec<&CareTurn> {
        let mut v: Vec<&CareTurn> = self.care_turns.iter().filter(|t| month_of(&t.date) == Some(ym)).collect();
        v.sort_by(|a, b| (&a.date, &a.time, a.task).cmp(&(&b.date, &b.time, b.task)));
        v
    }

    /// Whether `person` can help in `turn` on its day.
    pub fn care_fit(&self, person: u32, turn: &CareTurn) -> CareFit {
        if self.is_away(person, &turn.date) {
            return CareFit::Away;
        }
        if self.care_turns.iter().any(|t| t.id != turn.id && !t.removed && t.date == turn.date && t.helpers.contains(&person)) {
            return CareFit::BusyThatDay;
        }
        let listed = self.care_task(turn.task).is_some_and(|t| self.care_eligible(t).contains(&person));
        if !listed {
            return CareFit::NotListed;
        }
        CareFit::Available
    }

    /// Adds a turn by hand (or changes its day, time and helpers).
    pub fn save_care_turn(&mut self, id: Option<u32>, task: u32, date: &str, time: &str, helpers: Vec<u32>) -> Result<u32, String> {
        let Some(t) = self.care_task(task).cloned() else { return Err(tr("users-care-error-task")) };
        if parse_date(date).is_none() || date.len() != 10 {
            return Err(tr("users-care-error-date"));
        }
        let time = Some(time.trim().to_string()).filter(|t| !t.is_empty());
        if time.as_deref().is_some_and(|t| !crate::service_meetings::valid_time(t)) {
            return Err(tr("service-error-time"));
        }
        let mut seen = std::collections::BTreeSet::new();
        let helpers: Vec<u32> = helpers.into_iter().filter(|p| *p != t.person && self.person(*p).is_some() && seen.insert(*p)).collect();
        let new_id = id.unwrap_or_else(|| self.care_turns.iter().map(|t| t.id).max().unwrap_or(0) + 1);
        match self.care_turns.iter_mut().find(|x| x.id == new_id) {
            Some(x) => {
                x.task = task;
                x.date = date.to_string();
                x.time = time;
                x.helpers = helpers;
                x.removed = false;
            }
            None => self.care_turns.push(CareTurn { id: new_id, task, date: date.to_string(), time, helpers, sent: None, removed: false }),
        }
        Ok(new_id)
    }

    /// Deletes a turn. A sent turn stays visible to everyone until the next send.
    pub fn delete_care_turn(&mut self, id: u32) {
        if let Some(t) = self.care_turns.iter_mut().find(|t| t.id == id)
            && t.sent.is_some()
        {
            t.removed = true;
            return;
        }
        self.care_turns.retain(|t| t.id != id);
    }

    /// Undoes a delete that was not sent yet.
    pub fn keep_care_turn(&mut self, id: u32) {
        if let Some(t) = self.care_turns.iter_mut().find(|t| t.id == id) {
            t.removed = false;
        }
    }

    /// Adds a turn for every task on each of its weekdays in the month that has none yet, except
    /// days the person helped or the whole congregation is away. With `assign`, then gives every
    /// turn of the month the helpers it still needs (see [`Directory::assign_care_month`]).
    pub fn fill_care_month(&mut self, ym: Ym, assign: bool) -> CareFillReport {
        let mut report = CareFillReport::default();
        let first = crate::prefs::days_from_ymd((ym.0, ym.1, 1));
        let next = crate::reports::shift(ym, 1);
        let last = crate::prefs::days_from_ymd((next.0, next.1, 1)) - 1;
        let tasks: Vec<CareTask> = self.care_tasks.iter().filter(|t| !t.days.is_empty()).cloned().collect();
        for z in first..=last {
            let (y, m, d) = crate::prefs::ymd_from_days(z);
            let date = format!("{y:04}-{m:02}-{d:02}");
            let weekday = (z + 4).rem_euclid(7) as u8;
            for t in tasks.iter().filter(|t| t.days.contains(&weekday)) {
                if self.is_away(t.person, &date) || self.care_turns.iter().any(|x| x.task == t.id && x.date == date && !x.removed) {
                    continue;
                }
                let time = t.time.clone().unwrap_or_default();
                if self.save_care_turn(None, t.id, &date, &time, Vec::new()).is_ok() {
                    report.added += 1;
                }
            }
        }
        if assign {
            let (assigned, left) = self.assign_care_month(ym);
            report.assigned = assigned;
            report.left = left;
        }
        report
    }

    /// Gives every turn of the month the helpers it still needs, keeping those already chosen.
    /// Only people who may give that help, who are not away and do not help in another turn that
    /// day. Among them: the fewest turns that month, then the longest since their nearest turn,
    /// then by name. Returns (helpers given, places left empty).
    pub fn assign_care_month(&mut self, ym: Ym) -> (usize, usize) {
        let targets: Vec<u32> = self.care_turns_in(ym).iter().filter(|t| !t.removed).map(|t| t.id).collect();
        let (mut assigned, mut left) = (0, 0);
        for id in targets {
            let Some(turn) = self.care_turn(id).cloned() else { continue };
            let Some(task) = self.care_task(turn.task).cloned() else { continue };
            let wanted = usize::from(task.per_turn.max(1));
            let mut helpers = turn.helpers.clone();
            while helpers.len() < wanted {
                let probe = CareTurn { helpers: helpers.clone(), ..turn.clone() };
                let today = day_number(&turn.date).unwrap_or(0);
                let best = self
                    .care_eligible(&task)
                    .into_iter()
                    .filter(|p| !helpers.contains(p) && self.care_fit(*p, &probe) == CareFit::Available)
                    .min_by_key(|p| {
                        let mine: Vec<&CareTurn> = self.care_turns.iter().filter(|x| !x.removed && x.id != id && x.helpers.contains(p)).collect();
                        let month = mine.iter().filter(|x| month_of(&x.date) == Some(ym)).count();
                        let gap = mine.iter().filter_map(|x| day_number(&x.date)).map(|d| (d - today).abs()).min().unwrap_or(i64::MAX / 2);
                        let name = self.person(*p).map(|x| fold(&format!("{} {}", x.first_name, x.last_name))).unwrap_or_default();
                        (month, std::cmp::Reverse(gap), name)
                    });
                match best {
                    Some(p) => {
                        helpers.push(p);
                        if let Some(x) = self.care_turns.iter_mut().find(|x| x.id == id) {
                            x.helpers = helpers.clone();
                        }
                        assigned += 1;
                    }
                    None => {
                        left += wanted - helpers.len();
                        break;
                    }
                }
            }
        }
        (assigned, left)
    }

    /// Takes the helpers out of every turn of the month (the turns stay).
    pub fn unassign_care_month(&mut self, ym: Ym) {
        for t in self.care_turns.iter_mut().filter(|t| month_of(&t.date) == Some(ym)) {
            t.helpers.clear();
        }
    }

    /// Deletes every turn of the month (sent ones stay visible until the next send).
    pub fn clear_care_month(&mut self, ym: Ym) {
        let ids: Vec<u32> = self.care_turns_in(ym).iter().map(|t| t.id).collect();
        for id in ids {
            self.delete_care_turn(id);
        }
    }

    /// Changes of the month that everyone does not see yet.
    pub fn unsent_care_changes(&self, ym: Ym) -> Vec<(u32, SendStatus)> {
        self.care_turns_in(ym).iter().map(|t| (t.id, t.status())).filter(|(_, s)| *s != SendStatus::Sent).collect()
    }

    /// "Transport · Anna Weber": what a helper sees.
    pub fn care_turn_detail(&self, task: u32) -> String {
        let Some(t) = self.care_task(task) else { return String::new() };
        let kind = self.care_kind(t.kind).map(|k| k.label()).unwrap_or_default();
        let helped = self.person(t.person).map(crate::people::Person::known_name).unwrap_or_default();
        format!("{kind} · {helped}")
    }

    /// Sends the month: everyone sees the turns as they are now; removed ones disappear. Only the
    /// helpers concerned get a notice (new, changed or cancelled).
    pub fn send_care_month(&mut self, ym: Ym) -> usize {
        use crate::assignments::{AssignmentKind, NoticeKind};
        let ids: Vec<u32> = self.unsent_care_changes(ym).iter().map(|(id, _)| *id).collect();
        for id in &ids {
            let Some(t) = self.care_turn(*id).cloned() else { continue };
            let detail = self.care_turn_detail(t.task);
            let now = t.current();
            let before: Option<CareTurnVersion> = t.sent.clone();
            let notify = |d: &mut Directory, p: u32, k: NoticeKind, v: &CareTurnVersion| d.notify(p, k, AssignmentKind::ElderlyCare, t.id, &v.date, v.time.clone(), detail.clone());
            match (&before, t.removed) {
                (Some(b), true) => {
                    for p in &b.helpers {
                        notify(self, *p, NoticeKind::Cancelled, b);
                    }
                }
                (Some(b), false) => {
                    for p in &b.helpers {
                        if !now.helpers.contains(p) {
                            notify(self, *p, NoticeKind::Cancelled, b);
                        }
                    }
                    for p in &now.helpers {
                        notify(self, *p, if b.helpers.contains(p) { NoticeKind::Changed } else { NoticeKind::New }, &now);
                    }
                }
                (None, _) => {
                    for p in &now.helpers {
                        notify(self, *p, NoticeKind::New, &now);
                    }
                }
            }
            if t.removed {
                self.care_turns.retain(|x| x.id != t.id);
            } else if let Some(x) = self.care_turns.iter_mut().find(|x| x.id == t.id) {
                x.sent = Some(now);
            }
        }
        ids.len()
    }

    /// Sent turns per helper between two dates (both included), most first.
    pub fn care_turns_per_helper(&self, from: &str, to: &str) -> Vec<(u32, usize)> {
        let mut counts: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
        for v in self.care_turns.iter().filter_map(|t| t.sent.as_ref()).filter(|v| v.date.as_str() >= from && v.date.as_str() <= to) {
            for p in &v.helpers {
                *counts.entry(*p).or_default() += 1;
            }
        }
        let mut rows: Vec<(u32, usize)> = counts.into_iter().collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.1));
        rows
    }

    /// Everyone who may help: the helpers of every kind and every task, still in the congregation.
    pub fn care_helper_pool(&self) -> Vec<u32> {
        let mut all: std::collections::BTreeSet<u32> = self.care_kind_list().into_iter().flat_map(|k| k.helpers).collect();
        all.extend(self.care_tasks.iter().flat_map(|t| t.helpers.iter().copied()));
        all.into_iter().filter(|p| self.person(*p).is_some_and(|x| x.moved_away.is_none())).collect()
    }

    /// The figures of the sent turns and the recorded visits between two dates (both included).
    pub fn care_stats(&self, from: &str, to: &str) -> CareStats {
        use std::collections::BTreeMap;
        let within = |d: &str| d >= from && d <= to;
        let mut helpers: BTreeMap<u32, usize> = self.care_helper_pool().into_iter().map(|p| (p, 0)).collect();
        let mut kinds: BTreeMap<u32, usize> = BTreeMap::new();
        let mut helped: BTreeMap<u32, usize> = BTreeMap::new();
        let mut stats = CareStats::default();
        for t in &self.care_turns {
            let Some(v) = t.sent.as_ref().filter(|v| within(&v.date)) else { continue };
            let Some(task) = self.care_task(t.task) else { continue };
            stats.turns += 1;
            if v.helpers.len() < usize::from(task.per_turn.max(1)) {
                stats.short += 1;
            }
            for p in &v.helpers {
                *helpers.entry(*p).or_default() += 1;
            }
            *kinds.entry(task.kind).or_default() += 1;
            *helped.entry(task.person).or_default() += 1;
        }
        stats.visits = self.care_tasks.iter().flat_map(|t| &t.visits).filter(|v| within(&v.date)).count();
        let most_first = |m: BTreeMap<u32, usize>| {
            let mut rows: Vec<(u32, usize)> = m.into_iter().collect();
            rows.sort_by_key(|r| std::cmp::Reverse(r.1));
            rows
        };
        stats.per_helper = most_first(helpers);
        stats.per_kind = most_first(kinds);
        stats.per_helped = most_first(helped);
        stats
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
        let gone: Vec<u32> = self.care_tasks.iter().filter(|t| t.person == person).map(|t| t.id).collect();
        self.care_tasks.retain(|t| t.person != person);
        self.care_turns.retain(|t| !gone.contains(&t.task));
        for t in &mut self.care_turns {
            t.helpers.retain(|p| *p != person);
            if let Some(v) = &mut t.sent {
                v.helpers.retain(|p| *p != person);
            }
        }
        for k in &mut self.care_kinds {
            k.helpers.retain(|p| *p != person);
        }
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
        let draft = CareTaskDraft { kind: 1, person: ids[0], helpers: vec![ids[1]], schedule: Some(schedule), ..CareTaskDraft::default() };
        let id = d.save_care_task(None, draft).unwrap_or(0);
        let mine = d.my_assignments(ids[1], &today);
        assert!(mine.iter().any(|a| a.kind == crate::assignments::AssignmentKind::ElderlyCare && a.record == id && a.date == today));
        assert!(d.my_assignments(ids[0], &today).iter().all(|a| a.kind != crate::assignments::AssignmentKind::ElderlyCare));
    }

    /// Helpers A, B, C and D take E to the meetings every Friday and Sunday.
    #[test]
    fn turns_are_filled_in_rotation_around_absences_and_sent() {
        let mut d = crate::demo::demo_directory(12);
        d.absences.clear();
        d.care_turns.clear();
        let ids: Vec<u32> = d.people.iter().filter(|p| p.moved_away.is_none()).map(|p| p.id).take(6).collect();
        let (e, helpers) = (ids[0], vec![ids[1], ids[2], ids[3], ids[4]]);
        d.set_care_kind_helpers(1, helpers.clone());
        assert_eq!(d.care_kind(1).map(|k| k.helpers), Some(helpers.clone()));
        let task = d.save_care_task(None, CareTaskDraft { kind: 1, person: e, days: vec![5, 0, 9], time: "09:30".into(), per_turn: 1, ..CareTaskDraft::default() }).unwrap_or(0);
        assert_eq!(d.care_task(task).map(|t| t.days.clone()), Some(vec![0, 5]), "Sunday and Friday; not an unknown day");
        assert!(d.save_care_task(Some(task), CareTaskDraft { kind: 1, person: e, time: "9h".into(), ..CareTaskDraft::default() }).is_err());

        // B is away the first Friday of January 2027 (the 1st); E is away on Sunday the 10th.
        d.absences.push(crate::absences::Absence { id: 1, person: Some(helpers[1]), from: "2027-01-01".into(), to: "2027-01-01".into(), notes: None, event: None, witnessing_only: false });
        d.absences.push(crate::absences::Absence { id: 2, person: Some(e), from: "2027-01-10".into(), to: "2027-01-10".into(), notes: None, event: None, witnessing_only: false });
        let report = d.fill_care_month((2027, 1), true);
        // Fridays 1, 8, 15, 22, 29 and Sundays 3, 17, 24, 31 (not the 10th).
        assert_eq!(report.added, 9);
        assert_eq!((report.assigned, report.left), (9, 0));
        let turns: Vec<CareTurn> = d.care_turns_in((2027, 1)).into_iter().cloned().collect();
        assert!(turns.iter().all(|t| t.time.as_deref() == Some("09:30") && t.helpers.len() == 1));
        assert!(turns.iter().all(|t| t.date != "2027-01-10"));
        let first = turns.iter().find(|t| t.date == "2027-01-01").map(|t| t.helpers.clone()).unwrap_or_default();
        assert!(!first.contains(&helpers[1]), "not the helper who is away");
        // Rotation: nobody has more than one turn more than another.
        let counts: Vec<usize> = helpers.iter().map(|h| turns.iter().filter(|t| t.helpers.contains(h)).count()).collect();
        assert!(counts.iter().max().unwrap_or(&0) - counts.iter().min().unwrap_or(&0) <= 1, "{counts:?}");
        // Filling again adds nothing.
        assert_eq!(d.fill_care_month((2027, 1), true).added, 0);

        // Sending: helpers see their turns and get a notice.
        assert_eq!(d.send_care_month((2027, 1)), 9);
        assert!(d.unsent_care_changes((2027, 1)).is_empty());
        let a = d.all_my_assignments(first[0]);
        assert!(a.iter().any(|x| x.kind == crate::assignments::AssignmentKind::ElderlyCare && x.date == "2027-01-01" && x.time.as_deref() == Some("09:30")));
        assert!(d.notices.iter().any(|n| n.person == first[0] && n.what == crate::assignments::AssignmentKind::ElderlyCare));

        // A sent turn deleted stays visible until the next send.
        let id = turns.first().map(|t| t.id).unwrap_or(0);
        d.delete_care_turn(id);
        assert_eq!(d.care_turn(id).map(|t| t.status()), Some(SendStatus::Removed));
        d.send_care_month((2027, 1));
        assert!(d.care_turn(id).is_none());

        // Deleting the task removes its turns.
        d.delete_care_task(task);
        assert!(d.care_turns.is_empty());
    }

    #[test]
    fn a_task_can_have_its_own_helpers() {
        let mut d = crate::demo::demo_directory(12);
        let ids: Vec<u32> = d.people.iter().filter(|p| p.moved_away.is_none()).map(|p| p.id).take(4).collect();
        d.set_care_kind_helpers(2, vec![ids[1], ids[2], ids[0]]);
        let task = d.save_care_task(None, CareTaskDraft { kind: 2, person: ids[0], ..CareTaskDraft::default() }).unwrap_or(0);
        let t = d.care_task(task).cloned().unwrap_or_else(empty_task);
        assert_eq!(d.care_eligible(&t), vec![ids[1], ids[2]], "the kind's helpers, not the person helped");
        let own = d.save_care_task(Some(task), CareTaskDraft { kind: 2, person: ids[0], helpers: vec![ids[3]], ..CareTaskDraft::default() }).unwrap_or(0);
        let t = d.care_task(own).cloned().unwrap_or_else(empty_task);
        assert_eq!(d.care_eligible(&t), vec![ids[3]]);
        let turn = d.save_care_turn(None, own, "2027-02-02", "", vec![ids[1]]).unwrap_or(0);
        let tr = d.care_turn(turn).cloned();
        assert_eq!(tr.as_ref().map(|t| d.care_fit(ids[1], t)), Some(CareFit::NotListed));
        assert_eq!(tr.as_ref().map(|t| d.care_fit(ids[3], t)), Some(CareFit::Available));
    }

    #[test]
    fn statistics_count_sent_turns_and_list_every_helper() {
        let mut d = crate::demo::demo_directory(12);
        d.absences.clear();
        d.care_turns.clear();
        d.care_tasks.clear();
        let ids: Vec<u32> = d.people.iter().filter(|p| p.moved_away.is_none()).map(|p| p.id).take(4).collect();
        d.set_care_kind_helpers(1, vec![ids[1], ids[2], ids[3]]);
        let task = d.save_care_task(None, CareTaskDraft { kind: 1, person: ids[0], days: vec![5], per_turn: 1, ..CareTaskDraft::default() }).unwrap_or(0);
        // Two sent turns in January (one with a helper, one without), one not sent.
        let a = d.save_care_turn(None, task, "2027-01-01", "", vec![ids[1]]).unwrap_or(0);
        let b = d.save_care_turn(None, task, "2027-01-08", "", Vec::new()).unwrap_or(0);
        d.send_care_month((2027, 1));
        assert!(d.care_turn(a).is_some() && d.care_turn(b).is_some());
        assert!(d.save_care_turn(None, task, "2027-01-15", "", vec![ids[2]]).is_ok());
        assert!(d.record_care_visit(task, "2027-01-02", Some(ids[1]), "", "2027-02-01").is_ok());

        let s = d.care_stats("2027-01-01", "2027-01-31");
        assert_eq!((s.turns, s.short, s.visits), (2, 1, 1));
        assert_eq!(s.per_helper.first(), Some(&(ids[1], 1)));
        assert_eq!(s.per_helper.len(), 3, "helpers without a turn are listed too");
        assert_eq!(s.per_kind, vec![(1, 2)]);
        assert_eq!(s.per_helped, vec![(ids[0], 2)]);
        assert_eq!(d.care_stats("2027-02-01", "2027-02-28").turns, 0);
    }

    fn empty_task() -> CareTask {
        CareTask { id: 0, kind: 0, person: 0, helpers: Vec::new(), schedule: None, notes: None, visits: Vec::new(), days: Vec::new(), time: None, per_turn: 1 }
    }
}
