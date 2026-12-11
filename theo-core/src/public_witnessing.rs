//! Public witnessing (M-08): shifts at a place and time with the people who take part
//! (shift supervisors, men, women or anyone), weekly presets with availability, filling and
//! assigning a month, sending, and statistics. Same flow as meetings for field service (M-15).
//! Rules: `docs/model/m16-public-witnessing.md`.

use crate::assignments::{AssignmentKind, NoticeKind};
use crate::people::{parse_date, Directory, Gender, Person};
use crate::privileges::Privilege;
use crate::reports::Ym;
use crate::service_meetings::SendStatus;
use std::collections::BTreeSet;
use theo_i18n::tr;

pub use crate::service_meetings::{weekday_label, WEEKDAYS};

/// The kind of place in a shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Role {
    /// Responsible for the people of the shift (when supervisors are switched on).
    Supervisor,
    Man,
    Woman,
    /// Any gender.
    Anyone,
}

impl Role {
    pub const ALL: [Role; 4] = [Role::Supervisor, Role::Man, Role::Woman, Role::Anyone];

    pub fn label(self) -> String {
        tr(match self {
            Role::Supervisor => "service-role-supervisor",
            Role::Man => "common-brother",
            Role::Woman => "common-sister",
            Role::Anyone => "common-publisher",
        })
    }

    /// Short plural, for the number inputs of a shift.
    pub fn short_plural(self) -> String {
        tr(match self {
            Role::Supervisor => "service-role-supervisors-short",
            Role::Man => "service-role-brothers",
            Role::Woman => "service-role-sisters",
            Role::Anyone => "service-role-anyone-short",
        })
    }

    pub fn plural(self) -> String {
        tr(match self {
            Role::Supervisor => "service-role-supervisors",
            Role::Man => "service-role-brothers",
            Role::Woman => "service-role-sisters",
            Role::Anyone => "service-role-anyone",
        })
    }
}

/// How many people of each kind a shift needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Needs {
    pub supervisors: u8,
    pub men: u8,
    pub women: u8,
    pub anyone: u8,
}

impl Needs {
    pub fn get(&self, r: Role) -> u8 {
        match r {
            Role::Supervisor => self.supervisors,
            Role::Man => self.men,
            Role::Woman => self.women,
            Role::Anyone => self.anyone,
        }
    }

    pub fn set(&mut self, r: Role, n: u8) {
        match r {
            Role::Supervisor => self.supervisors = n,
            Role::Man => self.men = n,
            Role::Woman => self.women = n,
            Role::Anyone => self.anyone = n,
        }
    }

    pub fn total(&self) -> u8 {
        self.supervisors + self.men + self.women + self.anyone
    }

    /// "1 supervisor, 1 brother, 1 sister".
    pub fn describe(&self) -> String {
        let parts: Vec<String> = [
            (self.supervisors, "service-needs-supervisors"),
            (self.men, "service-needs-brothers"),
            (self.women, "service-needs-sisters"),
            (self.anyone, "service-needs-anyone"),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, id)| theo_i18n::tr!(id, count = n))
        .collect();
        if parts.is_empty() { tr("common-nobody") } else { parts.join(", ") }
    }

    /// The places of a shift, supervisors first.
    pub fn slots(&self) -> Vec<Slot> {
        Role::ALL.iter().flat_map(|r| (0..self.get(*r)).map(|_| Slot { role: *r, person: None })).collect()
    }
}

/// One place in a shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Slot {
    pub role: Role,
    pub person: Option<u32>,
}

/// Settings of the page: shift supervisors on or off, and who can be one.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WitnessingSettings {
    pub supervisors_on: bool,
    pub supervisors: BTreeSet<u32>,
    /// Assigning together (D-97): filling a month puts partners in the same shift when they can
    /// both take a place in it.
    #[serde(default)]
    pub together_on: bool,
    /// Who may be assigned with whom: pairs (smaller id first). A person may have several
    /// partners (a family of three).
    #[serde(default)]
    pub pairs: BTreeSet<(u32, u32)>,
    /// The pairs of `pairs` that always go together (D-99): when both can take part in a shift,
    /// filling a month puts both in it or neither.
    #[serde(default)]
    pub always: BTreeSet<(u32, u32)>,
    /// People never put in the same shift (D-99), whether assigning together is on or not.
    /// Choosing them by hand shows a warning.
    #[serde(default)]
    pub apart: BTreeSet<(u32, u32)>,
}

/// A pair with the smaller id first.
fn pair(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

/// The other people of `person`'s pairs in `pairs`.
fn others_in(pairs: &BTreeSet<(u32, u32)>, person: u32) -> Vec<u32> {
    pairs.iter().filter_map(|(a, b)| if *a == person { Some(*b) } else if *b == person { Some(*a) } else { None }).collect()
}

/// A weekly shift.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShiftPreset {
    pub id: u32,
    /// 0 = Sunday … 6 = Saturday.
    pub weekday: u8,
    /// `HH:MM`.
    pub start: String,
    pub end: String,
    pub place: String,
    pub needs: Needs,
    /// Who can take part (with the privilege). Nobody until ticked.
    pub available: BTreeSet<u32>,
    pub enabled: bool,
}

impl ShiftPreset {
    pub fn weekday_name(&self) -> String {
        weekday_label(self.weekday % 7)
    }

    /// "Every Monday 09:00–11:00".
    pub fn label(&self) -> String {
        theo_i18n::tr!("service-shift-preset-label", weekday = self.weekday_name(), start = self.start.as_str(), end = self.end.as_str())
    }
}

/// What a shift looks like to everyone: the version last sent.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShiftVersion {
    pub date: String,
    pub start: String,
    pub end: String,
    pub place: String,
    pub slots: Vec<Slot>,
}

impl ShiftVersion {
    pub fn people(&self) -> Vec<u32> {
        self.slots.iter().filter_map(|s| s.person).collect()
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Shift {
    pub id: u32,
    pub date: String,
    pub start: String,
    pub end: String,
    pub place: String,
    pub preset: Option<u32>,
    pub slots: Vec<Slot>,
    pub sent: Option<ShiftVersion>,
    pub removed: bool,
}

impl Shift {
    pub fn current(&self) -> ShiftVersion {
        ShiftVersion { date: self.date.clone(), start: self.start.clone(), end: self.end.clone(), place: self.place.clone(), slots: self.slots.clone() }
    }

    pub fn status(&self) -> SendStatus {
        match &self.sent {
            None => SendStatus::NotSent,
            Some(_) if self.removed => SendStatus::Removed,
            Some(v) if *v == self.current() => SendStatus::Sent,
            Some(_) => SendStatus::Changed,
        }
    }

    /// Has someone in a supervisor place.
    pub fn has_supervisor(&self) -> bool {
        self.slots.iter().any(|s| s.role == Role::Supervisor && s.person.is_some())
    }

    /// (filled, places).
    pub fn filled(&self) -> (usize, usize) {
        (self.slots.iter().filter(|s| s.person.is_some()).count(), self.slots.len())
    }
}

/// Can someone take a place in a shift?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    Available,
    /// Has the privilege but is not ticked for this preset.
    NotForThisSlot,
    /// Already in another shift that day (or in this one).
    BusyThatDay,
    Away,
    /// The place is for a supervisor and they are not one.
    NotSupervisor,
    /// The place is for a brother (or a sister).
    WrongGender,
    NoPrivilege,
}

impl Fit {
    pub fn label(self) -> String {
        tr(match self {
            Fit::Available => "service-fit-available",
            Fit::NotForThisSlot => "service-fit-not-at-this-time",
            Fit::BusyThatDay => "service-fit-already-has-shift",
            Fit::Away => "service-fit-away",
            Fit::NotSupervisor => "service-fit-not-supervisor",
            Fit::WrongGender => "service-fit-other-gender",
            Fit::NoPrivilege => "service-fit-no-privilege",
        })
    }
}

/// The shift form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShiftDraft {
    pub date: String,
    pub start: String,
    pub end: String,
    pub place: String,
    pub preset: Option<u32>,
    pub slots: Vec<Slot>,
}

/// What filling or assigning did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShiftFill {
    pub added: usize,
    /// Places given a person.
    pub assigned: usize,
    /// Places left empty because nobody fitted.
    pub empty: usize,
    pub skipped_days: Vec<String>,
}

/// One row of the statistics per person.
#[derive(Clone, Debug, PartialEq)]
pub struct PersonShifts {
    pub person: u32,
    pub shifts: usize,
    pub as_supervisor: usize,
}

fn day_number(iso: &str) -> Option<i64> {
    parse_date(iso).map(crate::prefs::days_from_ymd)
}

fn week_of(iso: &str) -> i64 {
    day_number(iso).map(|z| (z + 3).div_euclid(7)).unwrap_or(0)
}

fn valid_time(t: &str) -> bool {
    let Some((h, m)) = t.split_once(':') else { return false };
    h.len() == 2 && m.len() == 2 && h.parse::<u32>().is_ok_and(|h| h < 24) && m.parse::<u32>().is_ok_and(|m| m < 60)
}

fn month_of(iso: &str) -> Option<Ym> {
    parse_date(iso).map(|(y, m, _)| (y, m))
}

fn validate_times(start: &str, end: &str, place: &str) -> Vec<(&'static str, String)> {
    let mut e = Vec::new();
    if !valid_time(start) {
        e.push(("start", tr("service-error-start")));
    }
    if !valid_time(end) {
        e.push(("end", tr("service-error-end")));
    } else if valid_time(start) && end <= start {
        e.push(("end", tr("service-error-end-after-start")));
    }
    if place.trim().is_empty() {
        e.push(("place", tr("service-error-place")));
    }
    e
}

/// Resizes the places of a shift to `needs`, keeping the people already chosen where they fit.
pub fn resize_slots(slots: &[Slot], needs: Needs) -> Vec<Slot> {
    Role::ALL
        .iter()
        .flat_map(|r| {
            let mut mine: Vec<Slot> = slots.iter().copied().filter(|s| s.role == *r).collect();
            mine.sort_by_key(|s| s.person.is_none());
            mine.resize(needs.get(*r) as usize, Slot { role: *r, person: None });
            mine
        })
        .collect()
}

impl Directory {
    // ----- settings and presets -----

    /// People with the privilege "Public witnessing", by name.
    pub fn witnesses(&self) -> Vec<&Person> {
        let mut v: Vec<&Person> =
            self.people.iter().filter(|p| p.moved_away.is_none() && p.privileges.contains(&Privilege::PublicWitnessing)).collect();
        v.sort_by_cached_key(|p| crate::people::fold(&format!("{} {}", p.first_name, p.last_name)));
        v
    }

    pub fn shift_preset(&self, id: u32) -> Option<&ShiftPreset> {
        self.shift_presets.iter().find(|p| p.id == id)
    }

    pub fn shift_presets_sorted(&self, first_weekday: u8) -> Vec<&ShiftPreset> {
        let mut v: Vec<&ShiftPreset> = self.shift_presets.iter().collect();
        v.sort_by_key(|p| ((p.weekday + 7 - first_weekday) % 7, p.start.clone(), p.place.clone()));
        v
    }

    #[allow(clippy::too_many_arguments)]
    pub fn save_shift_preset(
        &mut self,
        id: Option<u32>,
        weekday: u8,
        start: &str,
        end: &str,
        place: &str,
        needs: Needs,
        available: BTreeSet<u32>,
        enabled: bool,
    ) -> Result<u32, Vec<(&'static str, String)>> {
        let mut e = validate_times(start, end, place);
        if weekday > 6 {
            e.push(("weekday", tr("service-error-choose-day")));
        }
        let needs = if self.witnessing.supervisors_on { needs } else { Needs { supervisors: 0, ..needs } };
        if needs.total() == 0 {
            e.push(("needs", tr("service-error-shift-needs-someone")));
        }
        if !e.is_empty() {
            return Err(e);
        }
        let new_id = id.unwrap_or_else(|| self.shift_presets.iter().map(|p| p.id).max().unwrap_or(0) + 1);
        let p = ShiftPreset { id: new_id, weekday, start: start.into(), end: end.into(), place: place.trim().into(), needs, available, enabled };
        match self.shift_presets.iter_mut().find(|x| x.id == new_id) {
            Some(slot) => *slot = p,
            None => self.shift_presets.push(p),
        }
        Ok(new_id)
    }

    pub fn set_shift_preset_enabled(&mut self, id: u32, enabled: bool) {
        if let Some(p) = self.shift_presets.iter_mut().find(|p| p.id == id) {
            p.enabled = enabled;
        }
    }

    pub fn delete_shift_preset(&mut self, id: u32) {
        self.shift_presets.retain(|p| p.id != id);
        for s in self.shifts.iter_mut().filter(|s| s.preset == Some(id)) {
            s.preset = None;
        }
    }

    /// Switches shift supervisors on or off. Off: the places for supervisors are removed from the
    /// presets (shifts already made keep theirs until they are changed).
    pub fn set_supervisors_on(&mut self, on: bool) {
        self.witnessing.supervisors_on = on;
        if !on {
            for p in self.shift_presets.iter_mut() {
                p.needs.supervisors = 0;
            }
        }
    }

    pub fn set_supervisors(&mut self, people: BTreeSet<u32>) {
        self.witnessing.supervisors = people;
    }

    // ----- who fits -----

    /// The people `person` may be assigned with.
    pub fn partners_of(&self, person: u32) -> Vec<u32> {
        others_in(&self.witnessing.pairs, person)
    }

    /// The partners `person` always goes with when both can (a part of [`Self::partners_of`]).
    pub fn always_with(&self, person: u32) -> Vec<u32> {
        others_in(&self.witnessing.always, person)
    }

    /// The people `person` is never put in a shift with.
    pub fn apart_from(&self, person: u32) -> Vec<u32> {
        others_in(&self.witnessing.apart, person)
    }

    /// Sets the partners of `person` (they become each other's partners), and which of them
    /// always go with `person` (the others: when possible). A partner is no longer kept apart.
    pub fn set_partners(&mut self, person: u32, partners: &BTreeSet<u32>, always: &BTreeSet<u32>) {
        let w = &mut self.witnessing;
        w.pairs.retain(|(a, b)| *a != person && *b != person);
        w.always.retain(|(a, b)| *a != person && *b != person);
        for p in partners.iter().filter(|p| **p != person) {
            w.pairs.insert(pair(person, *p));
            w.apart.remove(&pair(person, *p));
            if always.contains(p) {
                w.always.insert(pair(person, *p));
            }
        }
    }

    /// Sets who `person` is never put in a shift with. They stop being partners.
    pub fn set_apart(&mut self, person: u32, apart: &BTreeSet<u32>) {
        let w = &mut self.witnessing;
        w.apart.retain(|(a, b)| *a != person && *b != person);
        for p in apart.iter().filter(|p| **p != person) {
            w.apart.insert(pair(person, *p));
            w.pairs.remove(&pair(person, *p));
            w.always.remove(&pair(person, *p));
        }
    }

    /// The pairs of `people` that should not be in the same shift.
    pub fn apart_in(&self, people: &[u32]) -> Vec<(u32, u32)> {
        self.witnessing.apart.iter().copied().filter(|(a, b)| people.contains(a) && people.contains(b)).collect()
    }

    /// Makes partners of the witnesses of each family. Returns how many pairs are new.
    pub fn pair_families(&mut self) -> usize {
        let witnesses: BTreeSet<u32> = self.witnesses().iter().map(|p| p.id).collect();
        let mut new = 0;
        for f in self.families.clone() {
            let members: Vec<u32> = f.members.iter().copied().filter(|m| witnesses.contains(m)).collect();
            for (i, a) in members.iter().enumerate() {
                for b in members.iter().skip(i + 1) {
                    if self.witnessing.apart.contains(&pair(*a, *b)) {
                        continue;
                    }
                    new += usize::from(self.witnessing.pairs.insert(pair(*a, *b)));
                }
            }
        }
        new
    }

    pub fn set_together_on(&mut self, on: bool) {
        self.witnessing.together_on = on;
    }

    /// Whether `person` can take a place of `role` in a shift on `date` (from `preset`), not
    /// counting the shift `shift` itself.
    pub fn shift_fit(&self, person: u32, role: Role, date: &str, preset: Option<u32>, shift: Option<u32>) -> Fit {
        let Some(p) = self.person(person) else { return Fit::NoPrivilege };
        if self.is_away_from_witnessing(person, date) {
            return Fit::Away;
        }
        match role {
            Role::Man if p.gender != Gender::Male => return Fit::WrongGender,
            Role::Woman if p.gender != Gender::Female => return Fit::WrongGender,
            Role::Supervisor if !self.witnessing.supervisors.contains(&person) => return Fit::NotSupervisor,
            _ => {}
        }
        if !p.privileges.contains(&Privilege::PublicWitnessing) {
            return Fit::NoPrivilege;
        }
        if preset.and_then(|id| self.shift_preset(id)).is_some_and(|s| !s.available.contains(&person)) {
            return Fit::NotForThisSlot;
        }
        if self.shifts.iter().any(|s| Some(s.id) != shift && !s.removed && s.date == date && s.slots.iter().any(|x| x.person == Some(person))) {
            return Fit::BusyThatDay;
        }
        Fit::Available
    }

    // ----- shifts -----

    pub fn shift(&self, id: u32) -> Option<&Shift> {
        self.shifts.iter().find(|s| s.id == id)
    }

    pub fn shifts_in(&self, ym: Ym) -> Vec<&Shift> {
        let mut v: Vec<&Shift> = self.shifts.iter().filter(|s| month_of(&s.date) == Some(ym)).collect();
        v.sort_by(|a, b| (&a.date, &a.start, &a.place).cmp(&(&b.date, &b.start, &b.place)));
        v
    }

    pub fn sent_shifts_in(&self, ym: Ym) -> Vec<(u32, ShiftVersion)> {
        let mut v: Vec<(u32, ShiftVersion)> =
            self.shifts.iter().filter_map(|s| s.sent.clone().map(|v| (s.id, v))).filter(|(_, v)| month_of(&v.date) == Some(ym)).collect();
        v.sort_by(|a, b| (&a.1.date, &a.1.start, &a.1.place).cmp(&(&b.1.date, &b.1.start, &b.1.place)));
        v
    }

    pub fn save_shift(&mut self, id: Option<u32>, d: &ShiftDraft) -> Result<u32, Vec<(&'static str, String)>> {
        let mut e = validate_times(&d.start, &d.end, &d.place);
        if day_number(&d.date).is_none() || d.date.len() != 10 {
            e.insert(0, ("date", tr("service-error-date")));
        }
        if d.slots.is_empty() {
            e.push(("slots", tr("service-error-add-person")));
        }
        let mut seen = BTreeSet::new();
        if d.slots.iter().filter_map(|s| s.person).any(|p| !seen.insert(p)) {
            e.push(("slots", tr("service-error-person-twice")));
        }
        if !e.is_empty() {
            return Err(e);
        }
        let new_id = id.unwrap_or_else(|| self.shifts.iter().map(|s| s.id).max().unwrap_or(0) + 1);
        let preset = d.preset.filter(|p| self.shift_preset(*p).is_some());
        match self.shifts.iter_mut().find(|s| s.id == new_id) {
            Some(s) => {
                s.date = d.date.clone();
                s.start = d.start.clone();
                s.end = d.end.clone();
                s.place = d.place.trim().into();
                s.preset = preset;
                s.slots = d.slots.clone();
                s.removed = false;
            }
            None => self.shifts.push(Shift {
                id: new_id,
                date: d.date.clone(),
                start: d.start.clone(),
                end: d.end.clone(),
                place: d.place.trim().into(),
                preset,
                slots: d.slots.clone(),
                sent: None,
                removed: false,
            }),
        }
        Ok(new_id)
    }

    pub fn delete_shift(&mut self, id: u32) {
        if let Some(s) = self.shifts.iter_mut().find(|s| s.id == id)
            && s.sent.is_some()
        {
            s.removed = true;
            return;
        }
        self.shifts.retain(|s| s.id != id);
    }

    pub fn keep_shift(&mut self, id: u32) {
        if let Some(s) = self.shifts.iter_mut().find(|s| s.id == id) {
            s.removed = false;
        }
    }

    /// Adds a shift for every switched-on preset on every matching day of the month without one
    /// (same day, start and place), except days when the whole congregation is away. With
    /// `assign`, then fills the empty places of the month.
    pub fn fill_shift_month(&mut self, ym: Ym, assign: bool) -> ShiftFill {
        let mut r = ShiftFill::default();
        let first = crate::prefs::days_from_ymd((ym.0, ym.1, 1));
        let next = crate::reports::shift(ym, 1);
        let last = crate::prefs::days_from_ymd((next.0, next.1, 1)) - 1;
        let presets: Vec<ShiftPreset> = self.shift_presets.iter().filter(|p| p.enabled).cloned().collect();
        for z in first..=last {
            let (y, m, d) = crate::prefs::ymd_from_days(z);
            let date = format!("{y:04}-{m:02}-{d:02}");
            let weekday = (z + 4).rem_euclid(7) as u8;
            let todays: Vec<&ShiftPreset> = presets.iter().filter(|p| p.weekday == weekday).collect();
            if todays.is_empty() {
                continue;
            }
            if self.congregation_away(&date) {
                r.skipped_days.push(date);
                continue;
            }
            for p in todays {
                let exists = self.shifts.iter().any(|s| !s.removed && s.date == date && s.start == p.start && s.place.eq_ignore_ascii_case(&p.place));
                if exists {
                    continue;
                }
                let draft = ShiftDraft { date: date.clone(), start: p.start.clone(), end: p.end.clone(), place: p.place.clone(), preset: Some(p.id), slots: p.needs.slots() };
                if self.save_shift(None, &draft).is_ok() {
                    r.added += 1;
                }
            }
        }
        if assign {
            let (a, e) = self.assign_shifts(ym);
            r.assigned = a;
            r.empty = e;
        }
        r
    }

    /// Fills every empty place of the month's shifts, keeping the people already chosen:
    /// supervisors first, then brothers, sisters and anyone. Only people who fit (privilege, no
    /// absence, available for the preset, no other shift that day, the right gender, a
    /// supervisor for supervisor places). Among them: the fewest shifts that week, then (with
    /// *assign together* on) someone whose partner is already in the shift, then someone who
    /// would not leave out a partner who could come too, then the fewest that month, then someone
    /// whose partner could take another place of the shift, then the longest since or until their
    /// nearest other shift, then by name.
    /// Returns (places filled, places left empty).
    pub fn assign_shifts(&mut self, ym: Ym) -> (usize, usize) {
        let ids: Vec<u32> = self.shifts_in(ym).iter().filter(|s| !s.removed).map(|s| s.id).collect();
        let witnesses: Vec<u32> = self.witnesses().iter().map(|p| p.id).collect();
        let (mut filled, mut left) = (0, 0);
        for id in ids {
            let Some(s) = self.shift(id).cloned() else { continue };
            let mut order: Vec<usize> = (0..s.slots.len()).collect();
            order.sort_by_key(|i| s.slots[*i].role);
            for i in order {
                let Some(shift) = self.shift(id).cloned() else { continue };
                let slot = shift.slots[i];
                if slot.person.is_some() {
                    continue;
                }
                let week = week_of(&shift.date);
                let today = day_number(&shift.date).unwrap_or(0);
                let month: Vec<&Shift> = self.shifts_in(ym).into_iter().filter(|x| !x.removed).collect();
                let together = self.witnessing.together_on;
                // Another empty place of this shift that `p` could take.
                let other_place = |p: u32| {
                    shift.slots.iter().enumerate().any(|(j, x)| j != i && x.person.is_none() && !shift.slots.iter().any(|y| y.person == Some(p)) && self.shift_fit(p, x.role, &shift.date, shift.preset, Some(id)) == Fit::Available)
                };
                let inside = |p: u32| shift.slots.iter().any(|x| x.person == Some(p));
                // Whether `p` could come to this shift (a place of their kind, nobody kept apart).
                let could_come = |p: u32| {
                    !inside(p) && !self.apart_from(p).into_iter().any(inside) && shift.slots.iter().any(|x| self.shift_fit(p, x.role, &shift.date, shift.preset, Some(id)) == Fit::Available)
                };
                let best = witnesses
                    .iter()
                    .copied()
                    .filter(|c| !inside(*c))
                    .filter(|c| !self.apart_from(*c).into_iter().any(inside))
                    // Someone who always goes with a partner that could come too needs a place left for them.
                    .filter(|c| !together || self.always_with(*c).into_iter().all(|p| inside(p) || !could_come(p) || other_place(p)))
                    .filter(|c| self.shift_fit(*c, slot.role, &shift.date, shift.preset, Some(id)) == Fit::Available)
                    .min_by_key(|c| {
                        let mine: Vec<&&Shift> = month.iter().filter(|x| x.slots.iter().any(|y| y.person == Some(*c))).collect();
                        let same_week = mine.iter().filter(|x| week_of(&x.date) == week).count();
                        let gap = self
                            .shifts
                            .iter()
                            .filter(|x| !x.removed && x.id != id && x.slots.iter().any(|y| y.person == Some(*c)))
                            .filter_map(|x| day_number(&x.date))
                            .map(|d| (d - today).abs())
                            .min()
                            .unwrap_or(i64::MAX / 2);
                        let name = self.person(*c).map(|p| crate::people::fold(&format!("{} {}", p.first_name, p.last_name))).unwrap_or_default();
                        let partners = if together { self.partners_of(*c) } else { Vec::new() };
                        let joins = partners.iter().any(|p| shift.slots.iter().any(|x| x.person == Some(*p)));
                        let pair = partners.iter().any(|p| other_place(*p));
                        // Taking the last place would leave out a partner who could come too.
                        let splits = !joins && !pair && partners.iter().any(|p| !shift.slots.iter().any(|x| x.person == Some(*p)) && shift.slots.iter().any(|x| self.shift_fit(*p, x.role, &shift.date, shift.preset, Some(id)) == Fit::Available));
                        (same_week, !joins, splits, mine.len(), !pair, std::cmp::Reverse(gap), name)
                    });
                match best {
                    Some(c) => {
                        if let Some(x) = self.shifts.iter_mut().find(|x| x.id == id) {
                            x.slots[i].person = Some(c);
                        }
                        filled += 1;
                        if together {
                            filled += self.place_always_with(id, c);
                        }
                    }
                    None => left += 1,
                }
            }
        }
        (filled, left)
    }

    /// Puts in shift `id` the partners who always go with `person` (and theirs), each in the first
    /// empty place they can take. Returns how many were placed.
    fn place_always_with(&mut self, id: u32, person: u32) -> usize {
        let mut placed = 0;
        let mut queue = vec![person];
        while let Some(c) = queue.pop() {
            for p in self.always_with(c) {
                let Some(shift) = self.shift(id).cloned() else { return placed };
                let inside = |q: u32| shift.slots.iter().any(|x| x.person == Some(q));
                if inside(p) || self.apart_from(p).into_iter().any(inside) {
                    continue;
                }
                let mut order: Vec<usize> = (0..shift.slots.len()).collect();
                order.sort_by_key(|j| shift.slots[*j].role);
                let place = order.into_iter().find(|j| shift.slots[*j].person.is_none() && self.shift_fit(p, shift.slots[*j].role, &shift.date, shift.preset, Some(id)) == Fit::Available);
                if let (Some(j), Some(x)) = (place, self.shifts.iter_mut().find(|x| x.id == id)) {
                    x.slots[j].person = Some(p);
                    placed += 1;
                    queue.push(p);
                }
            }
        }
        placed
    }

    pub fn clear_shift_month(&mut self, ym: Ym) {
        let ids: Vec<u32> = self.shifts_in(ym).iter().map(|s| s.id).collect();
        for id in ids {
            self.delete_shift(id);
        }
    }

    pub fn unsent_shift_changes(&self, ym: Ym) -> Vec<(u32, SendStatus)> {
        self.shifts_in(ym).iter().map(|s| (s.id, s.status())).filter(|(_, s)| *s != SendStatus::Sent).collect()
    }

    /// Sends the month. Only the people concerned get a notice: added to a shift (new), removed
    /// from it (cancelled), or still in it when its time or place changed (changed).
    pub fn send_shift_month(&mut self, ym: Ym) -> usize {
        let ids: Vec<u32> = self.unsent_shift_changes(ym).iter().map(|(id, _)| *id).collect();
        for id in &ids {
            let Some(s) = self.shift(*id).cloned() else { continue };
            let now = s.current();
            let before = s.sent.clone();
            let after: BTreeSet<u32> = if s.removed { BTreeSet::new() } else { now.people().into_iter().collect() };
            let was: BTreeSet<u32> = before.as_ref().map(|b| b.people().into_iter().collect()).unwrap_or_default();
            let moved = before.as_ref().is_some_and(|b| (&b.date, &b.start, &b.end, &b.place) != (&now.date, &now.start, &now.end, &now.place));
            let detail = |v: &ShiftVersion| format!("{}–{} · {}", v.start, v.end, v.place);
            for p in after.difference(&was) {
                self.notify(*p, NoticeKind::New, AssignmentKind::PublicWitnessing, s.id, &now.date, None, detail(&now));
            }
            if let Some(b) = &before {
                for p in was.difference(&after) {
                    self.notify(*p, NoticeKind::Cancelled, AssignmentKind::PublicWitnessing, s.id, &b.date, None, detail(b));
                }
                if moved {
                    for p in after.intersection(&was) {
                        self.notify(*p, NoticeKind::Changed, AssignmentKind::PublicWitnessing, s.id, &now.date, None, detail(&now));
                    }
                }
            }
            if s.removed {
                self.shifts.retain(|x| x.id != *id);
            } else if let Some(x) = self.shifts.iter_mut().find(|x| x.id == *id) {
                x.sent = Some(x.current());
            }
        }
        ids.len()
    }

    // ----- statistics -----

    /// Shifts per person with the privilege between `from` and `to` (dates, both included),
    /// counting shifts that were sent. Most first, then by name; people with none are included.
    pub fn shifts_per_person(&self, from: &str, to: &str) -> Vec<PersonShifts> {
        let sent: Vec<&ShiftVersion> = self.shifts.iter().filter_map(|s| s.sent.as_ref()).filter(|v| v.date.as_str() >= from && v.date.as_str() <= to).collect();
        let mut rows: Vec<PersonShifts> = self
            .witnesses()
            .iter()
            .map(|p| PersonShifts {
                person: p.id,
                shifts: sent.iter().filter(|v| v.people().contains(&p.id)).count(),
                as_supervisor: sent.iter().filter(|v| v.slots.iter().any(|s| s.role == Role::Supervisor && s.person == Some(p.id))).count(),
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.shifts));
        rows
    }

    /// Sent shifts between two dates, and their places (filled, total).
    pub fn shift_totals(&self, from: &str, to: &str) -> (usize, usize, usize) {
        let sent: Vec<&ShiftVersion> = self.shifts.iter().filter_map(|s| s.sent.as_ref()).filter(|v| v.date.as_str() >= from && v.date.as_str() <= to).collect();
        let places: usize = sent.iter().map(|v| v.slots.len()).sum();
        let filled: usize = sent.iter().map(|v| v.people().len()).sum();
        (sent.len(), filled, places)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Witnesses: men 2, 3 and women 4, 5 (by setting genders); 2 can supervise.
    fn setup() -> Directory {
        let mut d = crate::demo::demo_directory(10);
        d.shift_presets.clear();
        d.shifts.clear();
        d.absences.clear();
        d.notices.clear();
        for p in d.people.iter_mut() {
            p.privileges.remove(&Privilege::PublicWitnessing);
            match p.id {
                2 | 3 => {
                    p.gender = Gender::Male;
                    p.privileges.insert(Privilege::PublicWitnessing);
                }
                4 | 5 => {
                    p.gender = Gender::Female;
                    p.privileges.insert(Privilege::PublicWitnessing);
                }
                _ => {}
            }
        }
        d.set_supervisors_on(true);
        d.set_supervisors([2].into_iter().collect());
        let all: BTreeSet<u32> = [2, 3, 4, 5].into_iter().collect();
        // Mondays (5 in November 2026): 1 supervisor, 1 sister, 1 anyone.
        let needs = Needs { supervisors: 1, men: 0, women: 1, anyone: 1 };
        assert!(d.save_shift_preset(None, 1, "09:00", "11:00", "Market square", needs, all, true).is_ok());
        d
    }

    #[test]
    fn needs_make_places() {
        let n = Needs { supervisors: 1, men: 1, women: 1, anyone: 0 };
        assert_eq!(n.describe(), "1 supervisor, 1 brother, 1 sister");
        assert_eq!(n.slots().iter().map(|s| s.role).collect::<Vec<_>>(), vec![Role::Supervisor, Role::Man, Role::Woman]);
        let slots = vec![Slot { role: Role::Man, person: None }, Slot { role: Role::Man, person: Some(7) }];
        let resized = resize_slots(&slots, Needs { men: 1, women: 1, ..Default::default() });
        assert_eq!(resized, vec![Slot { role: Role::Man, person: Some(7) }, Slot { role: Role::Woman, person: None }]);
    }

    #[test]
    fn assignment_respects_roles_and_rules() {
        let mut d = setup();
        d.save_absence(None, Some(4), "2026-11-02", "2026-11-02", "").ok();
        let r = d.fill_shift_month((2026, 11), true);
        assert_eq!(r.added, 5);
        for s in d.shifts_in((2026, 11)) {
            for slot in &s.slots {
                let Some(p) = slot.person else { continue };
                match slot.role {
                    Role::Supervisor => assert_eq!(p, 2),
                    Role::Woman => assert!([4, 5].contains(&p)),
                    _ => {}
                }
                assert!(!(p == 4 && s.date == "2026-11-02"), "away");
            }
            let people = s.current().people();
            let unique: BTreeSet<u32> = people.iter().copied().collect();
            assert_eq!(people.len(), unique.len(), "nobody twice in a shift");
        }
        assert_eq!(r.assigned + r.empty, 15);
        // Without supervisors switched on, presets lose their supervisor places.
        d.set_supervisors_on(false);
        assert_eq!(d.shift_presets[0].needs.supervisors, 0);
    }

    /// 3 and 4 are partners. On Mondays both can come: they are in the same shift (or both
    /// out). On Tuesdays only 3 can, and 4 is never there.
    #[test]
    fn partners_are_assigned_together_when_they_can() {
        let mut d = setup();
        d.set_supervisors_on(false);
        let all: BTreeSet<u32> = [2, 3, 4, 5].into_iter().collect();
        let monday = d.shift_presets[0].clone();
        let needs = Needs { anyone: 2, ..Default::default() };
        d.save_shift_preset(Some(monday.id), 1, "09:00", "11:00", "Market square", needs, all.clone(), true).ok();
        let without_four: BTreeSet<u32> = [2, 3, 5].into_iter().collect();
        d.save_shift_preset(None, 2, "09:00", "11:00", "Station", needs, without_four, true).ok();
        d.set_partners(3, &[4].into_iter().collect(), &BTreeSet::new());
        assert_eq!(d.partners_of(4), vec![3]);
        d.set_together_on(true);
        d.fill_shift_month((2026, 11), true);
        let shifts = d.shifts_in((2026, 11));
        let with = |s: &&Shift, p: u32| s.slots.iter().any(|x| x.person == Some(p));
        for s in shifts.iter().filter(|s| s.preset == Some(monday.id)) {
            assert_eq!(with(s, 3), with(s, 4), "3 and 4 apart on {}", s.date);
        }
        assert!(shifts.iter().filter(|s| s.preset != Some(monday.id)).all(|s| !with(s, 4)));
        assert!(shifts.iter().any(|s| with(s, 3) && with(s, 4)), "3 and 4 never together");
        // Families: the pairs are made once.
        d.pair_families();
        assert_eq!(d.pair_families(), 0);
    }

    /// 2 and 3 are kept apart: never in the same shift, even when they are the only ones who can
    /// come. Making them partners undoes it.
    #[test]
    fn people_kept_apart_are_never_together() {
        let mut d = setup();
        d.set_supervisors_on(false);
        let monday = d.shift_presets[0].clone();
        let two: BTreeSet<u32> = [2, 3].into_iter().collect();
        d.save_shift_preset(Some(monday.id), 1, "09:00", "11:00", "Market square", Needs { anyone: 2, ..Default::default() }, two, true).ok();
        d.set_apart(2, &[3].into_iter().collect());
        assert_eq!(d.apart_from(3), vec![2]);
        assert_eq!(d.apart_in(&[2, 3, 4]), vec![(2, 3)]);
        let r = d.fill_shift_month((2026, 11), true);
        assert_eq!((r.assigned, r.empty), (5, 5));
        for s in d.shifts_in((2026, 11)) {
            assert!(d.apart_in(&s.current().people()).is_empty(), "together on {}", s.date);
        }
        d.set_partners(3, &[2].into_iter().collect(), &BTreeSet::new());
        assert!(d.apart_from(2).is_empty());
    }

    /// 3 and 4 always go together. With one place they can both take, neither goes (when
    /// possible would send one); with two, both go. When 4 is away, 3 goes alone.
    #[test]
    fn partners_who_always_go_together() {
        let mut d = setup();
        d.set_supervisors_on(false);
        let monday = d.shift_presets[0].clone();
        let pair: BTreeSet<u32> = [3, 4].into_iter().collect();
        d.save_shift_preset(Some(monday.id), 1, "09:00", "11:00", "Market square", Needs { anyone: 1, ..Default::default() }, pair.clone(), true).ok();
        d.set_partners(3, &[4].into_iter().collect(), &[4].into_iter().collect());
        assert_eq!(d.always_with(4), vec![3]);
        d.set_together_on(true);
        d.save_absence(None, Some(4), "2026-11-02", "2026-11-02", "").ok();
        d.fill_shift_month((2026, 11), true);
        for s in d.shifts_in((2026, 11)) {
            let people = s.current().people();
            if s.date == "2026-11-02" {
                assert_eq!(people, vec![3], "4 is away: 3 goes alone");
            } else {
                assert!(people.is_empty(), "one place: neither goes on {}", s.date);
            }
        }
        d.clear_shift_month((2026, 11));
        d.save_shift_preset(Some(monday.id), 1, "09:00", "11:00", "Market square", Needs { anyone: 2, ..Default::default() }, pair, true).ok();
        d.fill_shift_month((2026, 11), true);
        for s in d.shifts_in((2026, 11)).iter().filter(|s| s.date != "2026-11-02") {
            assert_eq!(s.current().people().len(), 2, "both on {}", s.date);
        }
        // Only when possible: one place, one of them goes.
        d.set_partners(3, &[4].into_iter().collect(), &BTreeSet::new());
        assert!(d.always_with(3).is_empty());
    }

    #[test]
    fn nobody_fits_leaves_places_empty() {
        let mut d = setup();
        let p = d.shift_presets[0].clone();
        d.save_shift_preset(Some(p.id), p.weekday, &p.start, &p.end, &p.place, p.needs, BTreeSet::new(), true).ok();
        let r = d.fill_shift_month((2026, 11), true);
        assert_eq!((r.assigned, r.empty), (0, 15));
    }

    #[test]
    fn sending_notifies_only_the_people_concerned() {
        let mut d = setup();
        d.fill_shift_month((2026, 11), true);
        d.send_shift_month((2026, 11));
        let s = d.shifts_in((2026, 11))[0].clone();
        let people = s.current().people();
        assert!(people.iter().all(|p| d.my_notices(*p).iter().any(|n| n.record == s.id && n.kind == NoticeKind::New)));
        for p in [2, 3, 4, 5] {
            d.mark_notices_seen(p);
        }
        // Swap one person out: they hear "cancelled", the new one "new", the others nothing.
        let out = people[people.len() - 1];
        let into = [2, 3, 4, 5].into_iter().find(|p| !people.contains(p)).unwrap_or(0);
        let mut slots = s.slots.clone();
        if let Some(x) = slots.iter_mut().find(|x| x.person == Some(out)) {
            x.person = Some(into);
        }
        let draft = ShiftDraft { date: s.date.clone(), start: s.start.clone(), end: s.end.clone(), place: s.place.clone(), preset: s.preset, slots };
        assert!(d.save_shift(Some(s.id), &draft).is_ok());
        d.send_shift_month((2026, 11));
        assert_eq!(d.my_notices(out).iter().map(|n| n.kind).collect::<Vec<_>>(), vec![NoticeKind::Cancelled]);
        assert_eq!(d.my_notices(into).iter().filter(|n| n.record == s.id).map(|n| n.kind).collect::<Vec<_>>(), vec![NoticeKind::New]);
        let stayed = people.iter().find(|p| **p != out).copied().unwrap_or(0);
        assert!(d.my_notices(stayed).iter().all(|n| n.record != s.id));
        // Statistics count sent shifts.
        let (shifts, filled, places) = d.shift_totals("2026-11-01", "2026-11-30");
        assert_eq!((shifts, places), (5, 15));
        assert!(filled <= places);
        assert_eq!(d.shifts_per_person("2026-11-01", "2026-11-30").len(), 4);
    }
}
