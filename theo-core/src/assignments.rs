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
            })
            .collect();
        v.extend(self.shifts.iter().filter_map(|s| s.sent.as_ref().map(|v| (s.id, v))).filter_map(|(id, v)| {
            let slot = v.slots.iter().find(|x| x.person == Some(person))?;
            let role = if slot.role == crate::public_witnessing::Role::Supervisor { format!(" · {}", slot.role.label()) } else { String::new() };
            Some(Assignment {
                kind: AssignmentKind::PublicWitnessing,
                record: id,
                date: v.date.clone(),
                // The time is in the detail ("09:00–11:00"), so it is not shown twice.
                time: None,
                detail: format!("{}–{} · {}{role}", v.start, v.end, v.place),
            })
        }));
        // The midweek meeting: one line per week with what they do.
        v.extend(self.midweek_weeks.iter().filter_map(|w| w.sent.as_ref().map(|s| (w.id, s))).filter(|(_, s)| !s.no_meeting).filter_map(|(id, s)| {
            let roles: Vec<&str> = s.roles.iter().filter(|(p, _)| *p == person).map(|(_, r)| r.as_str()).collect();
            (!roles.is_empty()).then(|| Assignment { kind: AssignmentKind::MidweekMeeting, record: id, date: s.date.clone(), time: None, detail: roles.join(", ") })
        }));
        // The weekend meeting, duties and outgoing talks: one line per sent plan with what they do.
        let sent = |what: AssignmentKind, id: u32, s: &crate::scheduling::SentPlan, time: Option<String>| {
            let roles: Vec<&str> = s.roles.iter().filter(|(p, _)| *p == person).map(|(_, r)| r.as_str()).collect();
            (!s.no_meeting && !roles.is_empty()).then(|| Assignment { kind: what, record: id, date: s.date.clone(), time, detail: roles.join(", ") })
        };
        v.extend(self.weekend_weeks.iter().filter_map(|w| w.sent.as_ref().and_then(|s| sent(AssignmentKind::WeekendMeeting, w.id, s, None))));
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
        v.extend(self.outgoing_talks.iter().filter_map(|t| t.sent.as_ref().and_then(|s| sent(AssignmentKind::OutgoingTalk, t.id, s, t.time.clone()))));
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
                v.push(Assignment { kind: AssignmentKind::CustomTask, record: t.id, date: from, time: schedule.start.clone(), detail });
            }
        }
        // Elderly care: the sent turns the person helps in.
        for t in &self.care_turns {
            let Some(s) = t.sent.as_ref().filter(|s| s.helpers.contains(&person)) else { continue };
            v.push(Assignment { kind: AssignmentKind::ElderlyCare, record: t.id, date: s.date.clone(), time: s.time.clone(), detail: self.care_turn_detail(t.task) });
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
                v.push(Assignment { kind: AssignmentKind::ElderlyCare, record: t.id, date: from, time: schedule.start.clone(), detail });
            }
        }
        // Cleaning: the times the person cleans (not cancelled, not away), same window.
        for t in self.cleaning_times(&first, &last).into_iter().filter(|t| !t.cancelled && t.people.contains(&person) && !t.away.contains(&person)) {
            let Some(s) = self.cleaning_schedule(t.schedule) else { continue };
            let mut detail = s.name.clone();
            if let Some(g) = t.group.and_then(|g| self.groups.iter().find(|x| x.id == g)) {
                detail = format!("{detail} · {}", g.name);
            }
            v.push(Assignment { kind: AssignmentKind::Cleaning, record: s.id, date: t.date, time: s.time.clone(), detail });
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
            v.push(Assignment { kind: AssignmentKind::Maintenance, record: task.id, date, time: None, detail });
        }
        v.sort_by(|a, b| (&a.date, &a.time).cmp(&(&b.date, &b.time)));
        v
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
