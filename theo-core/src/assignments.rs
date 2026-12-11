//! "My assignments": everything a person is assigned to, and notices when something
//! sent changes for them: meetings for field service (M-15), public witnessing (M-08), the
//! midweek and weekend meetings (M-03, M-04), duties (M-05), outgoing talks (M-06) and custom
//! tasks on set days (each time of the task, for the people who do it).
//! Rules: `docs/model/m15-field-service-meetings.md`, "Notices".

use crate::people::Directory;

/// Where an assignment comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AssignmentKind {
    FieldServiceMeeting,
    PublicWitnessing,
    MidweekMeeting,
    WeekendMeeting,
    /// Audio, video and stage, attendants, microphones (M-05).
    Duty,
    /// A public talk in another congregation (M-06).
    OutgoingTalk,
    /// A custom task on set days (Departments › Custom tasks).
    CustomTask,
    /// A cleaning time (Departments › Cleaning): for the group's members or the people chosen.
    Cleaning,
    /// An open maintenance task the person looks after (Departments › Maintenance).
    Maintenance,
    /// Help for an older or ill one: a ride, a visit (Users › Elderly care).
    ElderlyCare,
}

impl AssignmentKind {
    pub fn label(self) -> String {
        theo_i18n::tr(match self {
            AssignmentKind::FieldServiceMeeting => "common-meeting-for-field-service",
            AssignmentKind::PublicWitnessing => "common-public-witnessing",
            AssignmentKind::MidweekMeeting => "common-midweek-meeting",
            AssignmentKind::WeekendMeeting => "common-weekend-meeting",
            AssignmentKind::Duty => "reports-assignment-duty",
            AssignmentKind::OutgoingTalk => "reports-assignment-outgoing-talk",
            AssignmentKind::CustomTask => "reports-assignment-task",
            AssignmentKind::Cleaning => "reports-assignment-cleaning",
            AssignmentKind::Maintenance => "reports-assignment-maintenance",
            AssignmentKind::ElderlyCare => "reports-assignment-elderly-care",
        })
    }
}

/// One assignment of a person, as everyone sees it (sent).
#[derive(Clone, Debug, PartialEq)]
pub struct Assignment {
    pub kind: AssignmentKind,
    /// The record (for example the meeting), to match its notices.
    pub record: u32,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// `HH:MM`, if it has a time.
    pub time: Option<String>,
    /// Where, or other details.
    pub detail: String,
    /// More about it, one line each: who they do it with, the classroom, the talk's title.
    pub extra: Vec<String>,
    /// The midweek meeting part, so the app can show its title and description (they come from
    /// the workbook on each device).
    pub part: Option<u32>,
}

/// What a notice tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NoticeKind {
    New,
    Changed,
    Cancelled,
}

impl NoticeKind {
    pub fn label(self) -> String {
        theo_i18n::tr(match self {
            NoticeKind::New => "reports-notice-new",
            NoticeKind::Changed => "reports-notice-changed",
            NoticeKind::Cancelled => "reports-notice-cancelled",
        })
    }
}

/// A notice for one person: an assignment of theirs was sent new, changed or cancelled. Only the
/// people concerned get one (for example the conductor of a meeting, not everyone).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Notice {
    pub id: u32,
    pub person: u32,
    pub kind: NoticeKind,
    pub what: AssignmentKind,
    /// The record it is about (for example the meeting), so a newer notice replaces an older one.
    pub record: u32,
    pub date: String,
    pub time: Option<String>,
    pub detail: String,
    pub seen: bool,
}

/// "With Ana Garcia, Paul Walker" (nothing when alone).
fn with_line(names: &[String]) -> Vec<String> {
    if names.is_empty() {
        Vec::new()
    } else {
        vec![theo_i18n::tr!("reports-assignment-with", names = names.join(", "))]
    }
}

impl Directory {
    /// The person's assignments from `today` on, by date and time (only what was sent).
    pub fn my_assignments(&self, person: u32, today: &str) -> Vec<Assignment> {
        self.all_my_assignments(person).into_iter().filter(|a| a.date.as_str() >= today).collect()
    }

    /// All the person's assignments, past and future, by date and time (only what was sent).
    pub fn all_my_assignments(&self, person: u32) -> Vec<Assignment> {
        let mut v: Vec<Assignment> = self
            .service_meetings
            .iter()
            .filter_map(|m| m.sent.as_ref().map(|s| (m.id, s)))
            .filter(|(_, s)| s.conductor == Some(person))
            .map(|(id, s)| Assignment {
                kind: AssignmentKind::FieldServiceMeeting,
                record: id,
                date: s.date.clone(),
                time: Some(s.time.clone()),
                detail: s.place.clone(),
                extra: Vec::new(),
                part: None,
            })
            .collect();
        v.extend(self.shifts.iter().filter_map(|s| s.sent.as_ref().map(|v| (s.id, v))).filter_map(|(id, v)| {
            let slot = v.slots.iter().find(|x| x.person == Some(person))?;
            let role = if slot.role == crate::public_witnessing::Role::Supervisor { format!(" · {}", slot.role.label()) } else { String::new() };
            let others: Vec<String> = v.slots.iter().filter_map(|x| x.person).filter(|p| *p != person).map(|p| self.full_name(p)).collect();
            Some(Assignment {
                kind: AssignmentKind::PublicWitnessing,
                record: id,
                date: v.date.clone(),
                // The time is in the detail ("09:00–11:00"), so it is not shown twice.
                time: None,
                detail: format!("{}–{} · {}{role}", v.start, v.end, v.place),
                extra: with_line(&others),
                part: None,
            })
        }));
        // The midweek meeting: one line per thing they do, with who they do it with.
        for w in &self.midweek_weeks {
            let Some(s) = w.sent.as_ref().filter(|s| !s.no_meeting) else { continue };
            v.extend(self.midweek_assignments(w, s, person));
        }
        // The weekend meeting, duties and outgoing talks: one line per sent plan with what they do.
        let sent = |what: AssignmentKind, id: u32, s: &crate::scheduling::SentPlan, time: Option<String>| {
            let roles: Vec<&str> = s.roles.iter().filter(|(p, _)| *p == person).map(|(_, r)| r.as_str()).collect();
            (!s.no_meeting && !roles.is_empty()).then(|| Assignment { kind: what, record: id, date: s.date.clone(), time, detail: roles.join(", "), extra: Vec::new(), part: None })
        };
        v.extend(self.weekend_weeks.iter().filter_map(|w| {
            let mut a = w.sent.as_ref().and_then(|s| sent(AssignmentKind::WeekendMeeting, w.id, s, None))?;
            // The speaker: the talk's title.
            if w.sent.as_ref().is_some_and(|s| s.places.iter().any(|(k, p)| k == "speaker" && *p == person)) {
                a.extra.extend(w.talk.and_then(|n| self.talk_title(n)).map(|t| format!("“{t}”")));
            }
            Some(a)
        }));
        // Duties: each department sends its own; older meetings were sent all together.
        for m in &self.duty_meetings {
            let plans: Vec<(u32, &crate::scheduling::SentPlan)> = if m.sent_by.is_empty() {
                m.sent.iter().map(|s| (m.id, s)).collect()
            } else {
                m.sent_by.iter().map(|(d, s)| (m.record(*d), s)).collect()
            };
            v.extend(plans.into_iter().filter_map(|(record, s)| sent(AssignmentKind::Duty, record, s, None)).map(|mut a| {
                a.detail = format!("{} · {}", m.meeting.label(), a.detail);
                a
            }));
        }
        v.extend(self.outgoing_talks.iter().filter_map(|t| {
            let mut a = t.sent.as_ref().and_then(|s| sent(AssignmentKind::OutgoingTalk, t.id, s, t.time.clone()))?;
            // The talk's title and where to go.
            a.extra.extend(t.talk.and_then(|n| self.talk_title(n)).map(|x| format!("“{x}”")));
            a.extra.extend(self.other_congregation(t.congregation).and_then(|c| c.address.clone()).filter(|x| !x.trim().is_empty()));
            Some(a)
        }));
        // Custom tasks on set days: each time from a year ago to half a year ahead (a repeat may
        // have no end).
        let today = crate::people::today_iso();
        let (first, last) = (crate::events::add_days(&today, -365).unwrap_or_default(), crate::events::add_days(&today, 183).unwrap_or_default());
        for t in self.custom_tasks.iter().filter(|t| t.people.contains(&person)) {
            let Some(schedule) = &t.schedule else { continue };
            for (from, to) in schedule.times_between(&first, &last) {
                let mut detail = t.name.clone();
                if let (Some(a), Some(b)) = (&schedule.start, &schedule.end) {
                    detail = format!("{a}–{b} · {detail}");
                }
                if to != from {
                    detail = format!("{detail} · {}", theo_i18n::tr!("reports-assignment-until", date = to.as_str()));
                }
                // The start hour orders the day; the detail shows both hours.
                v.push(Assignment { kind: AssignmentKind::CustomTask, record: t.id, date: from, time: schedule.start.clone(), detail, extra: Vec::new(), part: None });
            }
        }
        // Elderly care: the sent turns the person helps in.
        for t in &self.care_turns {
            let Some(s) = t.sent.as_ref().filter(|s| s.helpers.contains(&person)) else { continue };
            let others: Vec<String> = s.helpers.iter().filter(|p| **p != person).map(|p| self.full_name(*p)).collect();
            v.push(Assignment { kind: AssignmentKind::ElderlyCare, record: t.id, date: s.date.clone(), time: s.time.clone(), detail: self.care_turn_detail(t.task), extra: with_line(&others), part: None });
        }
        // Elderly care of an older version (set days, before the turns), same window.
        for t in self.care_tasks.iter().filter(|t| t.helpers.contains(&person) && t.days.is_empty()) {
            let Some(schedule) = &t.schedule else { continue };
            let kind = self.care_kind(t.kind).map(|k| k.label()).unwrap_or_default();
            let helped = self.person(t.person).map(|p| format!("{} {}", p.first_name, p.last_name)).unwrap_or_default();
            for (from, _) in schedule.times_between(&first, &last) {
                let mut detail = format!("{kind} · {helped}");
                if let (Some(a), Some(b)) = (&schedule.start, &schedule.end) {
                    detail = format!("{a}–{b} · {detail}");
                }
                v.push(Assignment { kind: AssignmentKind::ElderlyCare, record: t.id, date: from, time: schedule.start.clone(), detail, extra: Vec::new(), part: None });
            }
        }
        // Cleaning: the times the person cleans (not cancelled, not away), same window.
        for t in self.cleaning_times(&first, &last).into_iter().filter(|t| !t.cancelled && t.people.contains(&person) && !t.away.contains(&person)) {
            let Some(s) = self.cleaning_schedule(t.schedule) else { continue };
            let mut detail = s.name.clone();
            if let Some(g) = t.group.and_then(|g| self.groups.iter().find(|x| x.id == g)) {
                detail = format!("{detail} · {}", g.name);
            }
            v.push(Assignment { kind: AssignmentKind::Cleaning, record: s.id, date: t.date, time: s.time.clone(), detail, extra: Vec::new(), part: None });
        }
        // Maintenance: the open tasks the person looks after, on their date (an overdue task
        // stays on today, so it is not lost among past assignments).
        for task in self.maintenance_tasks.iter().filter(|t| t.people.contains(&person)) {
            if self.maintenance_state(task.id, &today) == crate::maintenance::TaskState::Done {
                continue;
            }
            let next = self.maintenance_next(task.id);
            let overdue = next.as_deref().is_some_and(|d| d < today.as_str());
            let date = match &next {
                Some(d) if !overdue => d.clone(),
                _ => today.clone(),
            };
            let detail = if overdue {
                theo_i18n::tr!("reports-assignment-overdue", title = task.title.as_str(), date = next.clone().unwrap_or_default())
            } else {
                task.title.clone()
            };
            v.push(Assignment { kind: AssignmentKind::Maintenance, record: task.id, date, time: None, detail, extra: Vec::new(), part: None });
        }
        v.sort_by(|a, b| (&a.date, &a.time).cmp(&(&b.date, &b.time)));
        v
    }

    /// "Ana Garcia": a name as everyone of the congregation knows it.
    fn full_name(&self, person: u32) -> String {
        self.person(person).map(|p| format!("{} {}", p.first_name, p.last_name)).unwrap_or_default()
    }

    /// What one person does in a sent midweek week: a line per place, with who they share the
    /// part with and the classroom.
    fn midweek_assignments(&self, w: &crate::midweek::MidweekWeek, s: &crate::midweek::MwSent, person: u32) -> Vec<Assignment> {
        use crate::midweek::{role_from_key, MwRole, PartKind};
        let one = |detail: String, extra: Vec<String>, part: Option<u32>| Assignment { kind: AssignmentKind::MidweekMeeting, record: w.id, date: s.date.clone(), time: None, detail, extra, part };
        // Sent before the places were kept: one line with the roles, as before.
        if s.places.is_empty() {
            let roles: Vec<&str> = s.roles.iter().filter(|(p, _)| *p == person).map(|(_, r)| r.as_str()).collect();
            return if roles.is_empty() { Vec::new() } else { vec![one(roles.join(", "), Vec::new(), None)] };
        }
        let at = |key: String| s.places.iter().find(|(k, _)| *k == key).map(|(_, p)| *p);
        let mut out = Vec::new();
        for (key, _) in s.places.iter().filter(|(_, p)| *p == person) {
            let Some(role) = role_from_key(key) else { continue };
            let label = w.role_label(role);
            let (id, partner) = match role {
                MwRole::Main(id) => (Some(id), at(format!("assistant:{id}"))),
                MwRole::Assistant(id) => (Some(id), at(format!("main:{id}"))),
                MwRole::AuxMain(id) => (Some(id), at(format!("aux-assistant:{id}"))),
                MwRole::AuxAssistant(id) => (Some(id), at(format!("aux:{id}"))),
                _ => (None, None),
            };
            let mut extra = Vec::new();
            let part = id.and_then(|id| w.part(id));
            if let Some(p) = partner {
                let name = self.full_name(p);
                extra.push(match (role, part.map(|x| x.kind)) {
                    (MwRole::Main(_), Some(PartKind::BibleStudy)) => theo_i18n::tr!("reports-assignment-reader", name = name),
                    (MwRole::Assistant(_), Some(PartKind::BibleStudy)) => theo_i18n::tr!("reports-assignment-conductor", name = name),
                    (MwRole::Main(_) | MwRole::AuxMain(_), _) => theo_i18n::tr!("reports-assignment-assistant", name = name),
                    _ => theo_i18n::tr!("reports-assignment-student", name = name),
                });
            }
            // With an auxiliary classroom, say which hall (the auxiliary one is in the label).
            if matches!(role, MwRole::Main(_) | MwRole::Assistant(_)) && w.aux_on && part.is_some_and(|p| p.kind.in_aux_classroom()) {
                extra.push(theo_i18n::tr("reports-assignment-main-hall"));
            }
            out.push(one(label, extra, id));
        }
        out
    }

    /// The person's notices that are not seen yet, newest first.
    pub fn my_notices(&self, person: u32) -> Vec<&Notice> {
        let mut v: Vec<&Notice> = self.notices.iter().filter(|n| n.person == person && !n.seen).collect();
        v.sort_by_key(|n| std::cmp::Reverse(n.id));
        v
    }

    pub fn mark_notices_seen(&mut self, person: u32) {
        for n in self.notices.iter_mut().filter(|n| n.person == person) {
            n.seen = true;
        }
    }

    /// Adds a notice, replacing an unseen one of the same person about the same record.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn notify(&mut self, person: u32, kind: NoticeKind, what: AssignmentKind, record: u32, date: &str, time: Option<String>, detail: String) {
        let same = |n: &Notice| n.person == person && n.what == what && n.record == record && !n.seen;
        let earlier = self.notices.iter().find(|n| same(n)).map(|n| n.kind);
        // New then changed before they looked: still new to them. New then cancelled: nothing to say.
        let kind = match (earlier, kind) {
            (Some(NoticeKind::New), NoticeKind::Changed) => NoticeKind::New,
            (Some(NoticeKind::New), NoticeKind::Cancelled) => {
                self.notices.retain(|n| !same(n));
                return;
            }
            (_, k) => k,
        };
        self.notices.retain(|n| !same(n));
        let id = self.notices.iter().map(|n| n.id).max().unwrap_or(0) + 1;
        self.notices.push(Notice { id, person, kind, what, record, date: date.into(), time, detail, seen: false });
    }
}

#[cfg(test)]
mod tests {
    /// A student part of the demo, sent: the student sees the part with their assistant, and the
    /// assistant sees it with the student.
    #[test]
    fn a_midweek_part_says_who_it_is_with() {
        let d = crate::demo::demo_directory(12);
        let found = d.midweek_weeks.iter().find_map(|w| {
            let s = w.sent.as_ref()?;
            let (key, assistant) = s.places.iter().find(|(k, _)| k.starts_with("assistant:"))?;
            let id = key.trim_start_matches("assistant:");
            let main = s.places.iter().find(|(k, _)| *k == format!("main:{id}"))?.1;
            Some((w.id, id.parse::<u32>().ok()?, main, *assistant))
        });
        let Some((week, part, main, assistant)) = found else { panic!("the demo has no sent part with an assistant") };
        let name = |p: u32| d.person(p).map(|x| format!("{} {}", x.first_name, x.last_name)).unwrap_or_default();
        let of = |p: u32| d.all_my_assignments(p).into_iter().find(|a| a.record == week && a.part == Some(part));
        let student = of(main).map(|a| a.extra).unwrap_or_default();
        assert!(student.iter().any(|l| l.contains(&name(assistant))), "{student:?}");
        let helper = of(assistant).map(|a| a.extra).unwrap_or_default();
        assert!(helper.iter().any(|l| l.contains(&name(main))), "{helper:?}");
    }
}
