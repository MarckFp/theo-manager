//! *Meetings › Events*: conventions, assemblies, the Memorial, the circuit overseer's visit and
//! custom events, as a list or a calendar. Rules: `docs/model/m12-events.md`.

use crate::absences::When;
use crate::events::{length_in_days, Event, EventDraft, EventKind};
use crate::people::{self, parse_date, Person};
use crate::prefs::{Preferences, WeekStart};
use crate::state::use_app_state;
use dioxus::prelude::*;
use std::collections::BTreeSet;
use theo_ui::*;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`

const F_WHEN: &str = "when";
const F_KIND: &str = "kind";
const F_WHO: &str = "who";
/// Filters of the chosen-people list: find pioneers, elders, ministerial servants, a group…
const PICK_FACETS: [&str; 5] = [people::FACET_TYPE, people::FACET_APPOINTMENT, people::FACET_GROUP, people::FACET_GENDER, people::FACET_LABELS];

pub(super) fn kind_icon(k: EventKind) -> Icon {
    match k {
        EventKind::RegionalConvention => Icon::Building,
        EventKind::CircuitAssembly => Icon::Group,
        EventKind::Memorial => Icon::Sparkles,
        EventKind::CircuitOverseerVisit => Icon::Briefcase,
        EventKind::Custom => Icon::Calendar,
    }
}

fn kind_tone(k: EventKind) -> Tone {
    match k {
        EventKind::RegionalConvention | EventKind::CircuitAssembly => Tone::Info,
        EventKind::Memorial => Tone::Success,
        EventKind::CircuitOverseerVisit => Tone::Warning,
        EventKind::Custom => Tone::Neutral,
    }
}

/// "21 Nov 2026" or "21 Nov 2026 – 23 Nov 2026", in the user's date format.
pub(super) fn period(prefs: &Preferences, from: &str, to: &str) -> String {
    let show = |iso: &str| parse_date(iso).map(|d| prefs.format_date(d)).unwrap_or_else(|| iso.to_string());
    if from == to { show(from) } else { format!("{} – {}", show(from), show(to)) }
}

/// The list starts with events that are now or coming up.
fn default_filters() -> FilterSelection {
    let mut s = FilterSelection::new();
    s.insert(F_WHEN.into(), ["now".to_string(), "upcoming".to_string()].into_iter().collect::<BTreeSet<_>>());
    s
}

fn values(e: &Event, today: &str, facet: &str) -> Vec<String> {
    match facet {
        F_WHEN => vec![e.when(today).value().into()],
        F_KIND => vec![e.kind.value().into()],
        F_WHO => vec![if e.is_private() { "people" } else { "everyone" }.into()],
        _ => Vec::new(),
    }
}

/// `/app/meetings/events`
#[component]
pub fn EventsPage() -> Element {
    let state = use_app_state();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let view = (state.events_view)();
    let mut editing = use_signal(|| None::<Option<u32>>);
    rsx! {
        Page {
            title: tr("people-events-title"),
            subtitle: tr!("people-events-subtitle", congregation = congregation),
            actions: rsx! {
                ActionButton { action: Action::Add, label: tr("people-event-add"), onclick: move |_| editing.set(Some(None)) }
            },
            if view == "calendar" {
                StickyBar { ViewTabs {} }
                CalendarView { on_open: move |id| editing.set(Some(Some(id))) }
            } else {
                ListView { on_open: move |id| editing.set(Some(Some(id))) }
            }
        }
        if let Some(id) = editing() {
            EventDialog { key: "{id:?}", id, onclose: move |_| editing.set(None) }
        }
    }
}

#[component]
fn ViewTabs() -> Element {
    let mut state = use_app_state();
    rsx! {
        Segmented {
            value: (state.events_view)(),
            options: vec![
                Segment { value: "list".into(), label: tr("people-view-list"), icon: Some(Icon::Report) },
                Segment { value: "calendar".into(), label: tr("people-view-calendar"), icon: Some(Icon::Calendar) },
            ],
            onchange: move |v: String| state.events_view.set(v),
        }
    }
}

#[component]
fn ListView(on_open: EventHandler<u32>) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let (viewer, admin) = (state.me(), state.i_am_admin());
    let mut query = use_signal(String::new);
    let mut sel = use_signal(default_filters);
    let today = people::today_iso();
    let pool = dir.visible_events(viewer, admin);
    let tokens: Vec<String> = people::fold(&query()).split_whitespace().map(str::to_string).collect();
    let matches = |e: &Event, skip: Option<&str>| {
        let hay = people::fold(&format!("{} {}", e.title, e.description.clone().unwrap_or_default()));
        tokens.iter().all(|t| hay.contains(t.as_str()))
            && sel().iter().all(|(f, chosen)| Some(f.as_str()) == skip || chosen.is_empty() || values(e, &today, f).iter().any(|v| chosen.contains(v)))
    };
    let v = |a: &str, b: &str| (a.to_string(), b.to_string());
    let defs: Vec<people::FacetDef> = vec![
        (F_WHEN, tr("people-when"), Icon::Calendar, vec![v("now", &tr("people-when-now")), v("upcoming", &tr("people-when-upcoming")), v("past", &tr("people-when-past"))]),
        (F_KIND, tr("common-type"), Icon::Tag, EventKind::ALL.iter().map(|k| v(k.value(), &k.label())).collect()),
        (F_WHO, tr("people-event-for"), Icon::Users, vec![v("everyone", &tr("people-whole-congregation")), v("people", &tr("people-chosen-people"))]),
    ];
    let facets: Vec<Facet> = defs
        .into_iter()
        .map(|(id, label, icon, opts)| Facet {
            id: id.into(),
            label,
            icon,
            options: opts
                .into_iter()
                .map(|(value, label)| {
                    let count = pool.iter().filter(|e| matches(e, Some(id)) && values(e, &today, id).contains(&value)).count();
                    FacetOption { value, label, count }
                })
                .collect(),
        })
        .collect();
    let shown: Vec<&&Event> = pool.iter().filter(|e| matches(e, None)).collect();
    let total = pool.len();
    let summary = tr!("people-events-shown", shown = shown.len(), total = total);
    rsx! {
        StickyBar {
            ViewTabs {}
            FilterBar {
                query: query(),
                on_query: move |q| query.set(q),
                search_placeholder: tr("people-events-search"),
                facets,
                selected: sel(),
                on_select: move |s| sel.set(s),
                summary,
                defaults: default_filters(),
            }
        }
        if shown.is_empty() {
            EmptyState { icon: Icon::Calendar, title: if total == 0 { tr("people-events-none") } else { tr("people-events-none-match") }, description: tr("people-events-none-help") }
        } else {
            Grid { cols: 3, gap: Gap::Sm,
                for e in shown.iter() {
                    {
                        let id = e.id;
                        let days = length_in_days(e);
                        let mut tags = vec![Tag::new(e.kind.label(), kind_tone(e.kind)).with_icon(kind_icon(e.kind))];
                        match e.when(&today) {
                            When::Now => tags.push(Tag::new(tr("people-when-now"), Tone::Success).with_icon(Icon::Clock)),
                            When::Past => tags.push(Tag::new(tr("people-when-past"), Tone::Neutral)),
                            When::Upcoming => {}
                        }
                        if days > 1 {
                            tags.push(Tag::new(tr!("common-days-count", count = days), Tone::Neutral));
                        }
                        if let Some(p) = &e.people {
                            tags.push(Tag::new(tr!("common-people-count", count = p.len()), Tone::Neutral).with_icon(Icon::Lock));
                        }
                        if e.absence {
                            tags.push(Tag::new(tr("people-event-away-tag"), Tone::Neutral).with_icon(Icon::Absence));
                        }
                        rsx! {
                            RecordCard {
                                key: "{id}",
                                title: e.title.clone(),
                                avatar: e.title.clone(),
                                subtitle: period(&prefs, &e.from, &e.to),
                                tags,
                                onclick: move |_| on_open.call(id),
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CalendarView(on_open: EventHandler<u32>) -> Element {
    let mut state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let (viewer, admin) = (state.me(), state.i_am_admin());
    let (y, m, d) = crate::prefs::today();
    let month = (state.events_month)().unwrap_or((y, m));
    let events = dir.visible_events(viewer, admin);
    let entries: Vec<CalendarEntry> = events
        .iter()
        .filter_map(|e| {
            Some(CalendarEntry {
                id: e.id.to_string(),
                title: e.title.clone(),
                subtitle: period(&prefs, &e.from, &e.to),
                from: parse_date(&e.from)?,
                to: parse_date(&e.to)?,
                tone: kind_tone(e.kind),
                icon: kind_icon(e.kind),
                detail: None,
            })
        })
        .collect();
    // Two years each way, and as far as the events go.
    let first = entries.iter().map(|e| (e.from.0, e.from.1)).min().unwrap_or((y, m)).min((y - 2, m));
    let last = entries.iter().map(|e| (e.to.0, e.to.1)).max().unwrap_or((y, m)).max((y + 2, m));
    rsx! {
        Calendar {
            month,
            entries,
            today: (y, m, d),
            min: first,
            max: last,
            week_starts_sunday: prefs.week_start == WeekStart::Sunday,
            empty_text: tr("people-events-none-in-month"),
            on_month: move |v| state.events_month.set(Some(v)),
            on_select: move |id: String| {
                if let Ok(id) = id.parse::<u32>() {
                    on_open.call(id);
                }
            },
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Add or change an event
// ---------------------------------------------------------------------------------------------

#[component]
fn EventDialog(id: Option<u32>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.event(i).cloned());
    let mut draft = use_signal(|| match &existing {
        Some(e) => EventDraft::from_event(e),
        None => EventDraft::new(EventKind::Custom, &people::today_iso()),
    });
    let mut errors = use_signal(Vec::<(&'static str, String)>::new);
    let mut query = use_signal(String::new);
    // Filters of the chosen-people list (type, appointment, group…), like the other people lists.
    let mut sel = use_signal(FilterSelection::new);
    let mut confirm = use_signal(|| false);
    let err = move |f: &str| errors.read().iter().find(|(k, _)| *k == f).map(|(_, m)| m.clone());
    let d = draft();

    let kinds: Vec<SelectOption> = EventKind::ALL.iter().map(|k| SelectOption::new(k.value(), k.label())).collect();
    let chosen: BTreeSet<String> = d.people.iter().map(|p| p.to_string()).collect();
    let pool: Vec<&Person> = dir.people.iter().filter(|p| p.moved_away.is_none()).collect();
    let facets = people::facets_for(&dir, &pool, &query(), &sel(), people::standard_facets(&dir, &PICK_FACETS), &[]);
    let mut current: Vec<&Person> = people::filter_pool(&dir, &pool, &query(), &sel(), &[], &prefs);
    current.sort_by_cached_key(|p| (!chosen.contains(&p.id.to_string()), people::fold(&p.display_name(&prefs))));
    let summary = tr!("people-people-shown", shown = current.len(), total = pool.len());
    let shown: Vec<u32> = current.iter().map(|p| p.id).collect();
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
    let absence_help = if d.everyone { tr("people-event-absence-help-everyone") } else { tr("people-event-absence-help-people") };
    let private_help = tr!("people-event-private-help", count = d.people.len());

    let save = move |_| {
        let d = draft();
        match state.update_directory(|dir| dir.save_event(id, &d)) {
            Ok(_) => {
                toaster.success(if id.is_some() { tr("people-event-saved") } else { tr("people-event-added") });
                onclose.call(());
            }
            Err(e) => errors.set(e),
        }
    };

    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("people-event") } else { tr("people-event-add") },
            description: tr("people-event-dialog-help"),
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm.set(true))),
                }
            },
            Stack {
                Field { label: tr("common-type"),
                    Select { value: d.kind.value(), options: kinds, onchange: move |v: String| { let k = EventKind::parse(&v); draft.set(draft().with_kind(k)); } }
                }
                Field { label: tr("common-title"), required: true, error: err("title"),
                    TextInput { value: d.title.clone(), placeholder: tr("people-event-title-placeholder"), oninput: move |v| draft.write().title = v }
                }
                Grid { cols: 2,
                    Field { label: tr("people-first-day"), required: true, error: err("from"),
                        TextInput { kind: InputKind::Date, value: d.from.clone(), oninput: move |v| draft.set(draft().with_from(v)) }
                    }
                    Field { label: tr("people-last-day"), required: true, error: err("to"),
                        TextInput { kind: InputKind::Date, value: d.to.clone(), oninput: move |v| draft.write().to = v }
                    }
                }
                Field { label: tr("common-description"),
                    TextArea { value: d.description.clone(), rows: 3, oninput: move |v| draft.write().description = v }
                }
                Switch {
                    checked: d.absence,
                    label: if d.everyone { tr("people-event-absence-everyone") } else { tr("people-event-absence-people") },
                    description: absence_help,
                    onchange: move |on| draft.write().absence = on,
                }
                Field { label: tr("people-event-for"), error: err("people"),
                    Segmented {
                        value: if d.everyone { "everyone" } else { "people" },
                        options: vec![
                            Segment { value: "everyone".into(), label: tr("people-whole-congregation"), icon: Some(Icon::Congregation) },
                            Segment { value: "people".into(), label: tr("people-chosen-people"), icon: Some(Icon::Lock) },
                        ],
                        onchange: move |v: String| draft.write().everyone = v == "everyone",
                    }
                }
                if !d.everyone {
                    Text { tone: TextTone::Small, "{private_help}" }
                    FilterBar {
                        query: query(),
                        on_query: move |q| query.set(q),
                        search_placeholder: tr("common-search-by-name"),
                        facets,
                        selected: sel(),
                        on_select: move |s| sel.set(s),
                        summary,
                    }
                    PickList {
                        rows,
                        selected: chosen,
                        on_toggle: move |pid: String| {
                            if let Ok(p) = pid.parse::<u32>() {
                                let mut w = draft.write();
                                match w.people.iter().position(|x| *x == p) {
                                    Some(i) => {
                                        w.people.remove(i);
                                    }
                                    None => w.people.push(p),
                                }
                            }
                        },
                        // Everyone the filters show, or none of them (others stay chosen).
                        on_all: move |on: bool| {
                            let mut w = draft.write();
                            w.people.retain(|x| !shown.contains(x));
                            if on {
                                w.people.extend(shown.iter().copied());
                            }
                        },
                    }
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("people-event-delete-title"),
            message: if existing.as_ref().is_some_and(|e| e.absence) { tr("people-event-delete-with-absences") } else { tr("people-event-delete-message") },
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_event(i));
                }
                toaster.success(tr("people-event-deleted"));
                onclose.call(());
            },
        }
    }
}
