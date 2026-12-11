//! `/app/me/assignments`: everything assigned to me, as a timeline (from the home widget).
//! Rules: `docs/model/m15-field-service-meetings.md`, "Notices and My assignments".

use crate::assignments::AssignmentStyle as _;
use crate::assignments::{Assignment, NoticeKind};
use crate::people::parse_date;
use crate::reports::month_label;
use crate::service_meetings::{weekday_of, WEEKDAYS};
use crate::state::use_app_state;
use crate::Route;
use dioxus::prelude::*;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_i18n::tr;

fn notice_tag(k: NoticeKind) -> Tag {
    let tag = Tag::new(k.label(), match k {
        NoticeKind::New => Tone::Info,
        NoticeKind::Changed => Tone::Warning,
        NoticeKind::Cancelled => Tone::Error,
    });
    tag.with_icon(match k {
        NoticeKind::New => Icon::Sparkles,
        NoticeKind::Changed => Icon::Edit,
        NoticeKind::Cancelled => Icon::Close,
    })
}

/// `/app/me/assignments`
#[component]
pub fn MyAssignmentsPage() -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let mut tab = use_signal(|| "upcoming".to_string());
    let mut reporting = use_signal(|| None::<u32>);
    let back = (tr("common-home"), EventHandler::new(move |_| { navigator.push(Route::Dashboard {}); }));
    let Some(me) = state.me() else {
        return rsx! {
            Page { title: tr("common-my-assignments"), back,
                EmptyState { icon: Icon::Assignment, title: tr("reports-not-linked-title"), description: tr("reports-not-linked-description") }
            }
        };
    };
    let dir = state.directory();
    let today = crate::people::today_iso();
    let notices = dir.my_notices(me);
    let all = dir.all_my_assignments(me);
    let (upcoming, mut past): (Vec<Assignment>, Vec<Assignment>) = all.into_iter().partition(|a| a.date.as_str() >= today.as_str());
    past.reverse();
    let (n_up, n_past) = (upcoming.len(), past.len());
    let showing_past = tab() == "past";
    let list = if showing_past { past } else { upcoming };
    let when = |a: &Assignment| {
        let time = a.time.as_ref().map(|t| prefs.format_hhmm(t));
        [time, Some(a.detail.clone())].into_iter().flatten().collect::<Vec<_>>().join(" · ")
    };
    // A midweek part: its title and description (the planner's, else the workbook's on this
    // device), then who it is with.
    let details = |a: &Assignment| {
        let mut lines = Vec::new();
        if let Some((w, p)) = a.part.and_then(|id| dir.midweek_weeks.iter().find(|w| w.id == a.record).and_then(|w| w.part(id).map(|p| (w, p)))) {
            let (title, description) = super::midweek::part_text(p, super::midweek::content_of(&state, w).as_ref());
            if title != p.kind.label() {
                lines.push(title);
            }
            if !description.is_empty() {
                lines.push(description);
            }
        }
        lines.extend(a.extra.iter().cloned());
        lines
    };
    let items: Vec<TimelineItem> = list
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let (y, m, d) = parse_date(&a.date).unwrap_or((0, 0, 0));
            // `weekday_of` counts from Sunday (as `WEEKDAYS`); the short names count from Monday.
            let weekday = weekday_of(&a.date).filter(|w| (*w as usize) < WEEKDAYS.len()).map(|w| theo_i18n::weekday_short((w as usize + 6) % 7)).unwrap_or_default();
            TimelineItem {
                id: format!("{}-{}", a.record, a.date),
                group: month_label((y, m)),
                day: d.to_string(),
                weekday,
                title: a.kind.label(),
                subtitle: when(a),
                details: details(a),
                icon: a.kind.icon(),
                accent: Some(a.kind.accent()),
                tag: notices.iter().find(|n| n.what == a.kind && n.record == a.record && n.kind != NoticeKind::Cancelled).map(|n| notice_tag(n.kind)),
                muted: showing_past,
                highlight: !showing_past && i == 0,
            }
        })
        .collect();
    // Cancelled assignments are no longer in the list: their notices say so.
    let cancelled: Vec<ListEntry> = notices
        .iter()
        .filter(|n| n.kind == NoticeKind::Cancelled)
        .map(|n| {
            let day = parse_date(&n.date).map(|d| prefs.format_date(d)).unwrap_or_else(|| n.date.clone());
            ListEntry {
                icon: Icon::Close,
                title: n.what.label(),
                subtitle: format!("{day}{} · {}", n.time.as_ref().map(|t| format!(" · {}", prefs.format_hhmm(t))).unwrap_or_default(), n.detail),
                meta: NoticeKind::Cancelled.label(),
            }
        })
        .collect();
    let has_notices = !notices.is_empty();
    // Maintenance tasks I look after and that are open: reported from here.
    let tasks: Vec<(u32, String)> = dir
        .maintenance_tasks
        .iter()
        .filter(|t| t.people.contains(&me) && dir.maintenance_state(t.id, &today) != theo_core::maintenance::TaskState::Done)
        .map(|t| (t.id, t.title.clone()))
        .collect();
    let task_entries: Vec<ListEntry> = tasks
        .iter()
        .map(|(id, title)| {
            let tag = super::maintenance::state_tag(&dir, &prefs, *id, &today);
            ListEntry { icon: Icon::Maintenance, title: title.clone(), subtitle: tag.label, meta: tr("reports-maintenance-report") }
        })
        .collect();
    let task_ids: Vec<u32> = tasks.iter().map(|(id, _)| *id).collect();

    rsx! {
        Page {
            title: tr("common-my-assignments"),
            subtitle: tr!("reports-my-assignments-subtitle", congregation = congregation.clone()),
            back,
            StickyBar {
                Segmented {
                    value: tab(),
                    options: vec![
                        Segment { value: "upcoming".into(), label: tr!("reports-coming-up-count", count = n_up), icon: Some(Icon::Calendar) },
                        Segment { value: "past".into(), label: tr!("reports-past-count", count = n_past), icon: Some(Icon::History) },
                    ],
                    onchange: move |v: String| tab.set(v),
                }
            }
            if has_notices {
                Alert { tone: Tone::Info, title: tr("reports-changes-for-you-title"),
                    Stack { gap: Gap::Sm,
                        Text { {tr("reports-changes-marked")} }
                        if !cancelled.is_empty() {
                            ItemList { items: cancelled }
                        }
                        Cluster {
                            ActionButton { action: Action::Done, variant: ButtonVariant::Secondary, label: tr("reports-got-it"), onclick: move |_| state.mark_notices_seen(me) }
                        }
                    }
                }
            }
            if !task_entries.is_empty() {
                Card { title: tr("reports-maintenance-tasks"), icon: Icon::Maintenance,
                    Text { tone: TextTone::Small, {tr("reports-maintenance-tasks-help")} }
                    ItemList { items: task_entries, on_select: move |i: usize| reporting.set(task_ids.get(i).copied()) }
                }
            }
            if items.is_empty() {
                EmptyState {
                    icon: Icon::Assignment,
                    title: if showing_past { tr("reports-no-past-assignments") } else { tr("reports-nothing-coming-up") },
                    description: tr("reports-assignments-appear"),
                }
            } else {
                Timeline { items }
            }
        }
        if let Some(task) = reporting() {
            ReportDialog { task, person: me, onclose: move |_| reporting.set(None) }
        }
    }
}

/// Reports on a maintenance task: done, or not (with what is missing); the task stays open
/// until someone reports it done.
#[component]
fn ReportDialog(task: u32, person: u32, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let title = dir.maintenance_task(task).map(|t| t.title.clone()).unwrap_or_default();
    let notes = dir.maintenance_task(task).and_then(|t| t.notes.clone());
    let earlier: Vec<ListEntry> = dir
        .maintenance_reports_of(task)
        .into_iter()
        .map(|r| ListEntry {
            icon: if r.done { Icon::Check } else { Icon::Warning },
            title: format!("{} · {}", dir.person(r.person).map(|p| p.display_name(&prefs)).unwrap_or_default(), if r.done { tr("service-maintenance-reported-done") } else { tr("service-maintenance-reported-not-done") }),
            subtitle: r.note.clone().unwrap_or_default(),
            meta: parse_date(&r.date).map(|d| prefs.format_date(d)).unwrap_or_default(),
        })
        .collect();
    let mut done = use_signal(|| true);
    // The day it was done (or tried): today unless they say otherwise.
    let mut when = use_signal(crate::people::today_iso);
    let mut note = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let save = move |_| match state.update_directory(|d| d.report_maintenance(task, person, &when(), done(), &note())) {
        Ok(_) => {
            toaster.success(tr(if done() { "reports-maintenance-reported-done" } else { "reports-maintenance-reported-open" }));
            onclose.call(());
        }
        Err(e) => error.set(Some(e)),
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title,
            description: tr("reports-maintenance-report-help"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Save, onclick: save }
            },
            Stack {
                if let Some(n) = notes {
                    Text { tone: TextTone::Small, "{n}" }
                }
                Segmented {
                    value: if done() { "done" } else { "open" },
                    options: vec![
                        Segment { value: "done".into(), label: tr("reports-maintenance-could"), icon: Some(Icon::Check) },
                        Segment { value: "open".into(), label: tr("reports-maintenance-could-not"), icon: Some(Icon::Warning) },
                    ],
                    onchange: move |v: String| { done.set(v == "done"); error.set(None); },
                }
                Field { label: tr("reports-maintenance-date"), help: tr("reports-maintenance-date-help"),
                    TextInput { kind: InputKind::Date, value: when(), oninput: move |v| { when.set(v); error.set(None); } }
                }
                Field { label: tr("common-notes"), required: !done(), error: error(), help: tr(if done() { "reports-maintenance-note-help-done" } else { "reports-maintenance-note-help-open" }),
                    TextArea { value: note(), rows: 3, oninput: move |v| { note.set(v); error.set(None); } }
                }
                if !earlier.is_empty() {
                    Card { title: tr("service-maintenance-reports"), icon: Icon::History,
                        ItemList { compact: true, items: earlier }
                    }
                }
            }
        }
    }
}
