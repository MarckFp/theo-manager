//! *Departments › Custom tasks*: any task the congregation needs that has no page of its own
//! (for example the literature desk), with the people who do it and, optionally, when: days,
//! hours and how often it comes back.

use crate::people::{self, Person};
use crate::prefs::Preferences;
use crate::state::use_app_state;
use crate::tasks::{Repeat, TaskSchedule};
use dioxus::prelude::*;
use std::collections::BTreeSet;
use theo_ui::*;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`

/// Filters of the people list in the dialog, like the events' (type, appointment, group…).
const PICK_FACETS: [&str; 5] = [people::FACET_TYPE, people::FACET_APPOINTMENT, people::FACET_GROUP, people::FACET_GENDER, people::FACET_LABELS];

/// "Sat 12-12-2026" (a weekday and a date).
fn day_text(prefs: &Preferences, iso: &str) -> String {
    let Some(ymd) = people::parse_date(iso) else { return iso.to_string() };
    let weekday = crate::service_meetings::weekday_of(iso).map(|w| theo_i18n::weekday_short((usize::from(w) + 6) % 7)).unwrap_or_default();
    format!("{weekday} {}", prefs.format_date(ymd))
}

/// The next time of a schedule, for the task's card: "Sat 12-12-2026 · 10:00–12:00", or the two
/// days when it lasts several. `None` when every time is over.
fn next_text(prefs: &Preferences, s: &TaskSchedule, today: &str) -> Option<String> {
    let (from, to) = s.next(today)?;
    let mut text = day_text(prefs, &from);
    if to != from {
        text = format!("{text} – {}", day_text(prefs, &to));
    }
    if let (Some(a), Some(b)) = (&s.start, &s.end) {
        text = format!("{text} · {}–{}", prefs.format_hhmm(a), prefs.format_hhmm(b));
    }
    Some(text)
}

/// `/app/departments/custom-tasks`
#[component]
pub fn CustomTasksPage() -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let mut query = use_signal(String::new);
    let mut editing = use_signal(|| None::<Option<u32>>);
    let tokens: Vec<String> = people::fold(&query()).split_whitespace().map(str::to_string).collect();
    let mut shown: Vec<_> = dir
        .custom_tasks
        .iter()
        .filter(|t| {
            let names: Vec<String> = t.people.iter().filter_map(|p| dir.person(*p)).map(|p| format!("{} {}", p.first_name, p.last_name)).collect();
            let hay = people::fold(&format!("{} {} {}", t.name, t.description.clone().unwrap_or_default(), names.join(" ")));
            tokens.iter().all(|x| hay.contains(x.as_str()))
        })
        .collect();
    shown.sort_by_cached_key(|t| people::fold(&t.name));
    let total = dir.custom_tasks.len();
    let today = people::today_iso();
    rsx! {
        Page {
            title: tr("territories-tasks-title"),
            subtitle: tr!("territories-tasks-subtitle", congregation = congregation.as_str()),
            actions: rsx! {
                ActionButton { action: Action::Add, label: tr("territories-tasks-add"), onclick: move |_| editing.set(Some(None)) }
            },
            StickyBar {
                FilterBar {
                    query: query(),
                    on_query: move |q| query.set(q),
                    search_placeholder: tr("territories-tasks-search"),
                    facets: Vec::new(),
                    selected: FilterSelection::new(),
                    on_select: move |_| {},
                    summary: tr!("territories-tasks-count", shown = shown.len(), total = total),
                }
            }
            if shown.is_empty() {
                EmptyState {
                    icon: Icon::Task,
                    title: if total == 0 { tr("territories-tasks-empty-title") } else { tr("territories-tasks-no-match") },
                    description: tr("territories-tasks-empty-description"),
                    action: rsx! { ActionButton { action: Action::Add, label: tr("territories-tasks-add"), onclick: move |_| editing.set(Some(None)) } },
                }
            } else {
                Grid { cols: 3, gap: Gap::Sm,
                    for t in shown.iter() {
                        {
                            let id = t.id;
                            let names: Vec<String> = t.people.iter().filter_map(|p| dir.person(*p)).map(|p| p.display_name(&prefs)).collect();
                            let count = names.len();
                            let mut tags = vec![Tag::new(tr!("common-people-count", count = count), if count == 0 { Tone::Warning } else { Tone::Neutral }).with_icon(Icon::Users)];
                            if let Some(s) = &t.schedule {
                                match next_text(&prefs, s, &today) {
                                    Some(next) => tags.push(Tag::new(next, Tone::Info).with_icon(Icon::Calendar)),
                                    None => tags.push(Tag::new(tr("territories-tasks-over"), Tone::Neutral).with_icon(Icon::Calendar)),
                                }
                                if s.repeat != Repeat::Never {
                                    tags.push(Tag::new(s.repeat.label(), Tone::Neutral).with_icon(Icon::Clock));
                                }
                            }
                            rsx! {
                                RecordCard {
                                    key: "{id}",
                                    title: t.name.clone(),
                                    avatar: t.name.clone(),
                                    subtitle: t.description.clone().or_else(|| (!names.is_empty()).then(|| names.join(", "))),
                                    tags,
                                    onclick: move |_| editing.set(Some(Some(id))),
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(id) = editing() {
            TaskDialog { key: "{id:?}", id, onclose: move |_| editing.set(None) }
        }
    }
}

#[component]
fn TaskDialog(id: Option<u32>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.custom_task(i).cloned());
    let mut name = use_signal(|| existing.as_ref().map(|t| t.name.clone()).unwrap_or_default());
    let mut description = use_signal(|| existing.as_ref().and_then(|t| t.description.clone()).unwrap_or_default());
    let mut chosen = use_signal(|| existing.as_ref().map(|t| t.people.iter().map(|p| p.to_string()).collect::<BTreeSet<_>>()).unwrap_or_default());
    let mut query = use_signal(String::new);
    // Filters of the people list (type, appointment, group…), as in the events.
    let mut sel = use_signal(FilterSelection::new);
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| false);
    // When: on set days, or whenever needed (no schedule).
    let mut scheduled = use_signal(|| existing.as_ref().is_some_and(|t| t.schedule.is_some()));
    let mut schedule = use_signal(|| {
        existing.as_ref().and_then(|t| t.schedule.clone()).unwrap_or_else(|| {
            let today = people::today_iso();
            TaskSchedule { from: today.clone(), to: today, ..TaskSchedule::default() }
        })
    });
    let pool: Vec<&Person> = dir.people.iter().filter(|p| p.moved_away.is_none()).collect();
    let facets = people::facets_for(&dir, &pool, &query(), &sel(), people::standard_facets(&dir, &PICK_FACETS), &[]);
    let mut current: Vec<&Person> = people::filter_pool(&dir, &pool, &query(), &sel(), &[], &prefs);
    current.sort_by_cached_key(|p| (!chosen().contains(&p.id.to_string()), people::fold(&p.display_name(&prefs))));
    let summary = tr!("people-people-shown", shown = current.len(), total = pool.len());
    let shown: Vec<String> = current.iter().map(|p| p.id.to_string()).collect();
    let rows: Vec<Row> = current
        .iter()
        .map(|p| {
            let sub = match p.appointment {
                Some(a) => format!("{} · {}", p.publisher_type.label(), a.label()),
                None => p.publisher_type.label().to_string(),
            };
            Row::new(p.id.to_string(), p.display_name(&prefs)).with_subtitle(sub)
        })
        .collect();
    let s = schedule();
    let repeats: Vec<SelectOption> = Repeat::ALL.iter().map(|r| SelectOption::new(r.value(), r.label())).collect();
    let save = move |_| {
        let ids: Vec<u32> = chosen().iter().filter_map(|s| s.parse().ok()).collect();
        let when = if scheduled() { Some(schedule()) } else { None };
        match state.update_directory(|d| d.save_custom_task(id, &name(), &description(), ids, when)) {
            Ok(_) => {
                toaster.success(tr("territories-tasks-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("territories-tasks-dialog-title") } else { tr("territories-tasks-add") },
            description: tr("territories-tasks-dialog-description"),
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm.set(true))),
                }
            },
            Stack {
                Field { label: tr("common-name"), required: true, error: error(),
                    TextInput { value: name(), placeholder: tr("territories-tasks-name-placeholder"), oninput: move |v| { name.set(v); error.set(None); } }
                }
                Field { label: tr("common-description"),
                    TextArea { value: description(), rows: 2, oninput: move |v| description.set(v) }
                }
                Switch {
                    checked: scheduled(),
                    label: tr("territories-tasks-scheduled"),
                    description: tr("territories-tasks-scheduled-help"),
                    onchange: move |on| { scheduled.set(on); error.set(None); },
                }
                if scheduled() {
                    Grid { cols: 2,
                        Field { label: tr("people-first-day"), required: true,
                            TextInput {
                                kind: InputKind::Date,
                                value: s.from.clone(),
                                oninput: move |v: String| {
                                    let mut w = schedule.write();
                                    // The last day moves with the first (same length), never before it.
                                    let length = crate::events::days_between(&w.from, &w.to).unwrap_or(0).max(0);
                                    w.to = crate::events::add_days(&v, length).unwrap_or_else(|| v.clone());
                                    w.from = v;
                                    error.set(None);
                                },
                            }
                        }
                        Field { label: tr("people-last-day"),
                            TextInput { kind: InputKind::Date, value: s.to.clone(), oninput: move |v| { schedule.write().to = v; error.set(None); } }
                        }
                        Field { label: tr("territories-tasks-start-time"), help: tr("territories-tasks-hours-help"),
                            TextInput { kind: InputKind::Time, value: s.start.clone().unwrap_or_default(), oninput: move |v: String| { schedule.write().start = Some(v); error.set(None); } }
                        }
                        Field { label: tr("territories-tasks-end-time"),
                            TextInput { kind: InputKind::Time, value: s.end.clone().unwrap_or_default(), oninput: move |v: String| { schedule.write().end = Some(v); error.set(None); } }
                        }
                        Field { label: tr("territories-tasks-repeat"),
                            Select { value: s.repeat.value(), options: repeats, onchange: move |v: String| schedule.write().repeat = Repeat::parse(&v) }
                        }
                        if s.repeat != Repeat::Never {
                            Field { label: tr("territories-tasks-until"), help: tr("territories-tasks-until-help"),
                                TextInput { kind: InputKind::Date, value: s.until.clone().unwrap_or_default(), oninput: move |v: String| { schedule.write().until = Some(v); error.set(None); } }
                            }
                        }
                    }
                }
                Field { label: tr("territories-tasks-who"), help: tr!("territories-tasks-chosen", count = chosen().len()) }
                FilterBar {
                    query: query(),
                    on_query: move |q| query.set(q),
                    search_placeholder: tr("common-search-by-name"),
                    facets,
                    selected: sel(),
                    on_select: move |v| sel.set(v),
                    summary,
                }
                PickList {
                    rows,
                    selected: chosen(),
                    on_toggle: move |pid: String| {
                        let mut c = chosen.write();
                        if !c.remove(&pid) {
                            c.insert(pid);
                        }
                    },
                    // Everyone the filters show, or none of them (others stay chosen).
                    on_all: move |on: bool| {
                        let mut c = chosen.write();
                        c.retain(|x| !shown.contains(x));
                        if on {
                            c.extend(shown.iter().cloned());
                        }
                    },
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("territories-tasks-delete-title"),
            message: tr("territories-tasks-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_custom_task(i));
                }
                toaster.success(tr("territories-tasks-deleted"));
                onclose.call(());
            },
        }
    }
}
