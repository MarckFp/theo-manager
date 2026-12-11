//! Absences (M-01, R-017): who is away when. Schedules will not assign people during
//! an absence (R-012). Rules: `docs/model/m01-people.md`, "Absences".

use crate::people::Directory;
use theo_i18n::tr;

/// One absence of one person (or of the whole congregation), from and to a date (both included).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Absence {
    pub id: u32,
    /// `None`: the whole congregation is away (for example at a convention).
    pub person: Option<u32>,
    /// `YYYY-MM-DD`.
    pub from: String,
    /// `YYYY-MM-DD`, not before `from`.
    pub to: String,
    /// Free notes, shown only when the absence is opened.
    #[serde(alias = "note")]
    pub notes: Option<String>,
    /// The event that created this absence (M-12). It changes with the event, not on its own.
    #[serde(default)]
    pub event: Option<u32>,
    /// Away only from public witnessing and field service meetings (the meetings and other
    /// assignments still count on the person).
    #[serde(default)]
    pub witnessing_only: bool,
}

/// Where an absence is in time, compared with today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Now,
    Upcoming,
    Past,
}

impl When {
    pub fn value(self) -> &'static str {
        match self {
            When::Now => "now",
            When::Upcoming => "upcoming",
            When::Past => "past",
        }
    }
}

impl Absence {
    /// Does this absence cover the person (their own, or one of the whole congregation)?
    pub fn covers(&self, person: u32) -> bool {
        self.person.is_none_or(|p| p == person)
    }

    pub fn when(&self, today: &str) -> When {
        if self.to.as_str() < today {
            When::Past
        } else if self.from.as_str() > today {
            When::Upcoming
        } else {
            When::Now
        }
    }
}

fn valid(d: &str) -> bool {
    crate::people::parse_date(d).is_some() && d.len() == 10
}

impl Directory {
    /// What is wrong with an absence, if anything (empty: it can be saved).
    pub fn absence_errors(&self, person: Option<u32>, from: &str, to: &str) -> Vec<(&'static str, String)> {
        let mut e = Vec::new();
        if person.is_some_and(|p| self.person(p).is_none()) {
            e.push(("person", tr("people-error-person")));
        }
        if !valid(from) {
            e.push(("from", tr("people-error-first-day")));
        }
        if !valid(to) {
            e.push(("to", tr("people-error-last-day")));
        } else if valid(from) && to < from {
            e.push(("to", tr("people-error-last-before-first")));
        }
        e
    }

    /// Adds (`id` = None) or changes an absence. `person` None: the whole congregation.
    pub fn save_absence(&mut self, id: Option<u32>, person: Option<u32>, from: &str, to: &str, notes: &str) -> Result<u32, Vec<(&'static str, String)>> {
        self.save_absence_kind(id, person, from, to, notes, None)
    }

    /// [`Directory::save_absence`], and whether it is only from witnessing (None: as it was; a
    /// new absence counts for everything).
    pub fn save_absence_kind(&mut self, id: Option<u32>, person: Option<u32>, from: &str, to: &str, notes: &str, witnessing_only: Option<bool>) -> Result<u32, Vec<(&'static str, String)>> {
        let e = self.absence_errors(person, from, to);
        if !e.is_empty() {
            return Err(e);
        }
        let notes = Some(notes.trim().to_string()).filter(|n| !n.is_empty());
        let new_id = id.unwrap_or_else(|| self.absences.iter().map(|a| a.id).max().unwrap_or(0) + 1);
        let before = self.absences.iter().find(|x| x.id == new_id);
        let event = before.and_then(|x| x.event);
        let witnessing_only = witnessing_only.unwrap_or_else(|| before.is_some_and(|x| x.witnessing_only));
        let a = Absence { id: new_id, person, from: from.into(), to: to.into(), notes, event, witnessing_only };
        match self.absences.iter_mut().find(|x| x.id == new_id) {
            Some(slot) => *slot = a,
            None => self.absences.push(a),
        }
        Ok(new_id)
    }

    pub fn delete_absence(&mut self, id: u32) {
        self.absences.retain(|a| a.id != id);
    }

    /// Is the person away on that day (their own absence or one of the whole congregation)?
    /// Absences only from witnessing do not count here ([`Directory::is_away_from_witnessing`]).
    pub fn is_away(&self, person: u32, day: &str) -> bool {
        self.all_absences().any(|a| !a.witnessing_only && a.covers(person) && a.from.as_str() <= day && day <= a.to.as_str())
    }

    /// Is the person away from public witnessing and field service meetings on that day (any
    /// absence, also one only from witnessing)?
    pub fn is_away_from_witnessing(&self, person: u32, day: &str) -> bool {
        self.all_absences().any(|a| a.covers(person) && a.from.as_str() <= day && day <= a.to.as_str())
    }

    /// Every absence: the congregation's and the ones people added themselves.
    pub fn all_absences(&self) -> impl Iterator<Item = &Absence> {
        self.absences.iter().chain(self.own_absences.iter())
    }

    /// The absences of one person, with whether they added it themselves (they may change and
    /// delete those), by first day.
    pub fn my_absences(&self, person: u32) -> Vec<(bool, &Absence)> {
        let mut v: Vec<(bool, &Absence)> = self
            .absences
            .iter()
            .filter(|a| a.person == Some(person))
            .map(|a| (false, a))
            .chain(self.own_absences.iter().filter(|a| a.person == Some(person)).map(|a| (true, a)))
            .collect();
        v.sort_by(|a, b| a.1.from.cmp(&b.1.from));
        v
    }

    /// Adds (`id` None) or changes an absence a person adds for themselves. Its id is unique
    /// without reading the others' (person × 100 000 + their own count), so two people adding one
    /// at the same time never clash.
    pub fn save_own_absence(&mut self, person: u32, id: Option<u32>, from: &str, to: &str, notes: &str) -> Result<u32, Vec<(&'static str, String)>> {
        self.save_own_absence_kind(person, id, from, to, notes, None)
    }

    /// [`Directory::save_own_absence`], and whether it is only from witnessing (None: as it was).
    pub fn save_own_absence_kind(&mut self, person: u32, id: Option<u32>, from: &str, to: &str, notes: &str, witnessing_only: Option<bool>) -> Result<u32, Vec<(&'static str, String)>> {
        let e = self.absence_errors(Some(person), from, to);
        if !e.is_empty() {
            return Err(e);
        }
        if id.is_some_and(|i| !self.own_absences.iter().any(|a| a.id == i && a.person == Some(person))) {
            return Err(vec![("from", tr("people-error-absence-not-yours"))]);
        }
        let base = person.saturating_mul(100_000);
        let new_id = id.unwrap_or_else(|| self.own_absences.iter().filter(|a| a.person == Some(person)).map(|a| a.id).max().unwrap_or(base) + 1);
        let notes = Some(notes.trim().to_string()).filter(|n| !n.is_empty());
        let witnessing_only = witnessing_only.unwrap_or_else(|| self.own_absences.iter().any(|x| x.id == new_id && x.witnessing_only));
        let a = Absence { id: new_id, person: Some(person), from: from.into(), to: to.into(), notes, event: None, witnessing_only };
        match self.own_absences.iter_mut().find(|x| x.id == new_id) {
            Some(slot) => *slot = a,
            None => self.own_absences.push(a),
        }
        Ok(new_id)
    }

    /// Deletes an absence the person added themselves (nothing if it is not theirs).
    pub fn delete_own_absence(&mut self, person: u32, id: u32) {
        self.own_absences.retain(|a| !(a.id == id && a.person == Some(person)));
    }

    /// The other current members of the person's family.
    pub fn family_others(&self, person: u32) -> Vec<u32> {
        self.family_of(person)
            .map(|f| {
                f.members.iter().copied().filter(|m| *m != person && self.person(*m).is_some_and(|p| p.moved_away.is_none())).collect()
            })
            .unwrap_or_default()
    }

    /// The same absence (same days) of other family members: (absence id, person).
    pub fn family_matches(&self, absence: u32) -> Vec<(u32, u32)> {
        let Some(a) = self.absences.iter().find(|a| a.id == absence) else { return Vec::new() };
        let Some(person) = a.person else { return Vec::new() };
        let others = self.family_others(person);
        self.absences
            .iter()
            // Absences of an event change with the event, not here.
            .filter(|b| b.id != a.id && b.event.is_none() && b.from == a.from && b.to == a.to)
            .filter_map(|b| b.person.filter(|p| others.contains(p)).map(|p| (b.id, p)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_add_and_delete_their_own_absences() {
        let mut d = crate::demo::demo_directory(14);
        d.absences.clear();
        let a = d.save_own_absence(3, None, "2027-02-01", "2027-02-03", "").unwrap_or(0);
        let b = d.save_own_absence(5, None, "2027-02-01", "2027-02-01", "").unwrap_or(0);
        assert_ne!(a, b);
        assert!(d.is_away(3, "2027-02-02") && !d.is_away(3, "2027-02-04"));
        // Not someone else's.
        assert!(d.save_own_absence(5, Some(a), "2027-02-01", "2027-02-05", "").is_err());
        d.delete_own_absence(5, a);
        assert_eq!(d.my_absences(3).len(), 1);
        d.delete_own_absence(3, a);
        assert!(d.my_absences(3).is_empty() && d.my_absences(5).len() == 1);
    }

    #[test]
    fn absences_are_checked_and_found() {
        let mut d = crate::demo::demo_directory(14);
        d.absences.clear();
        assert!(d.save_absence(None, Some(3), "2026-12-10", "2026-12-01", "").is_err());
        let id = d.save_absence(None, Some(3), "2026-12-01", "2026-12-10", " Holiday ").unwrap_or(0);
        assert!(d.is_away(3, "2026-12-05") && !d.is_away(3, "2026-12-11"));
        assert_eq!(d.absences.iter().find(|a| a.id == id).and_then(|a| a.notes.clone()), Some("Holiday".into()));
        // The whole congregation.
        assert!(d.save_absence(None, None, "2027-01-08", "2027-01-10", "Convention").is_ok());
        assert!(d.is_away(5, "2027-01-09") && d.is_away(3, "2027-01-10"));
        // Only from witnessing: the other schedules still count on the person.
        let w = d.save_absence_kind(None, Some(4), "2027-03-01", "2027-03-02", "", Some(true)).unwrap_or(0);
        assert!(!d.is_away(4, "2027-03-01") && d.is_away_from_witnessing(4, "2027-03-01"));
        assert!(d.is_away_from_witnessing(3, "2026-12-05"));
        // Saving it again without saying keeps it so.
        d.save_absence(Some(w), Some(4), "2027-03-01", "2027-03-03", "").ok();
        assert!(d.absences.iter().any(|a| a.id == w && a.witnessing_only));
        let a = d.absences.iter().find(|a| a.id == id).cloned();
        assert!(a.is_some_and(|a| a.when("2026-11-18") == When::Upcoming));
    }

    #[test]
    fn family_absences_are_found() {
        let mut d = crate::demo::demo_directory(40);
        d.absences.clear();
        let Some(f) = d.families.iter().find(|f| f.members.len() >= 2).cloned() else { return };
        let (a, b) = (f.members[0], f.members[1]);
        assert!(d.family_others(a).contains(&b));
        let first = d.save_absence(None, Some(a), "2027-02-01", "2027-02-03", "").unwrap_or(0);
        let second = d.save_absence(None, Some(b), "2027-02-01", "2027-02-03", "").unwrap_or(0);
        d.save_absence(None, Some(b), "2027-03-01", "2027-03-03", "").ok();
        assert_eq!(d.family_matches(first), vec![(second, b)]);
    }
}
