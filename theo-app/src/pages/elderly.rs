//! *Users › Elderly care* (M-14): help for older or ill ones. Each task is one kind of help for one
//! person: a ride to the meetings, a care visit, or a kind the congregation adds; who helps, when,
//! and the visits and rides that took place.

use crate::elderly::{BuiltInCare, CareKind, CareTaskDraft};
use crate::people::{self, Person};
use crate::prefs::Preferences;
use crate::privileges::Privilege;
use crate::state::use_app_state;
use crate::tasks::{Repeat, TaskSchedule};
use dioxus::prelude::*;
use std::collections::BTreeSet;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

const PAGE: &str = "users/elderly-care";
const FACET_KIND: &str = "care-kind";
/// Filters of the people lists in the dialog.
const PICK_FACETS: [&str; 4] = [people::FACET_TYPE, people::FACET_GROUP, people::FACET_GENDER, people::FACET_LABELS];

fn kind_icon(k: &CareKind) -> Icon {
    match k.built_in {
        Some(BuiltInCare::Transport) => Icon::Directions,
        Some(BuiltInCare::Visit) => Icon::Family,
        None => Icon::Task,
    }
}

fn day_text(prefs: &Preferences, iso: &str) -> String {
    people::parse_date(iso).map(|d| prefs.format_date(d)).unwrap_or_else(|| iso.to_string())
}

/// `/app/users/elderly-care`
#[component]
pub fn ElderlyCarePage() -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let can_write = state.can_write(PAGE);
    let mut query = use_signal(String::new);
    let mut sel = use_signal(FilterSelection::new);
    let mut editing = use_signal(|| None::<Option<u32>>);
    let mut kinds_open = use_signal(|| false);
    if !state.can_read(PAGE) {
        return rsx! {
            Page { title: tr("account-nav-elderly-care"),
                EmptyState { icon: Icon::Lock, title: tr("meetings-no-access"), description: tr("meetings-no-access-help") }
            }
        };
    }
    let kinds = dir.care_kind_list();
    let today = people::today_iso();
    let tokens: Vec<String> = people::fold(&query()).split_whitespace().map(str::to_string).collect();
    let chosen_kinds: BTreeSet<String> = sel().get(FACET_KIND).cloned().unwrap_or_default();
    let name_of = |p: u32| dir.person(p).map(|x| x.display_name(&prefs)).unwrap_or_default();
    let matches_query = |t: &&crate::elderly::CareTask| {
        let helpers: Vec<String> = t.helpers.iter().map(|p| name_of(*p)).collect();
        let kind = dir.care_kind(t.kind).map(|k| k.label()).unwrap_or_default();
        let hay = people::fold(&format!("{} {} {} {}", name_of(t.person), kind, helpers.join(" "), t.notes.clone().unwrap_or_default()));
        tokens.iter().all(|x| hay.contains(x.as_str()))
    };
    let searched: Vec<&crate::elderly::CareTask> = dir.care_tasks.iter().filter(matches_query).collect();
    let facets = vec![Facet {
        id: FACET_KIND.into(),
        label: tr("users-care-kind"),
        icon: Icon::Tag,
        options: kinds
            .iter()
            .map(|k| FacetOption { value: k.id.to_string(), label: k.label(), count: searched.iter().filter(|t| t.kind == k.id).count() })
            .collect(),
    }];
    let mut shown: Vec<&crate::elderly::CareTask> = searched.into_iter().filter(|t| chosen_kinds.is_empty() || chosen_kinds.contains(&t.kind.to_string())).collect();
    shown.sort_by_cached_key(|t| (people::fold(&name_of(t.person)), t.kind));
    let total = dir.care_tasks.len();
    rsx! {
        Page {
            title: tr("account-nav-elderly-care"),
            subtitle: tr("users-care-subtitle"),
            actions: rsx! {
                if can_write {
                    ActionButton { action: Action::ManageLabels, label: tr("users-care-kinds"), onclick: move |_| kinds_open.set(true) }
                    ActionButton { action: Action::Add, label: tr("users-care-add"), onclick: move |_| editing.set(Some(None)) }
                }
            },
            StickyBar {
                FilterBar {
                    query: query(),
                    on_query: move |q| query.set(q),
                    search_placeholder: tr("users-care-search"),
                    facets,
                    selected: sel(),
                    on_select: move |v| sel.set(v),
                    summary: tr!("users-care-count", shown = shown.len(), total = total),
                }
            }
            if shown.is_empty() {
                EmptyState {
                    icon: Icon::Family,
                    title: if total == 0 { tr("users-care-empty-title") } else { tr("users-care-no-match") },
                    description: tr("users-care-empty-description"),
                    action: if can_write {
                        Some(rsx! { ActionButton { action: Action::Add, label: tr("users-care-add"), onclick: move |_| editing.set(Some(None)) } })
                    } else {
                        None
                    },
                }
            } else {
                Grid { cols: 3, gap: Gap::Sm,
                    for t in shown.iter() {
                        {
                            let id = t.id;
                            let kind = dir.care_kind(t.kind);
                            let helpers: Vec<String> = t.helpers.iter().map(|p| name_of(*p)).collect();
                            let mut tags = Vec::new();
                            if let Some(k) = &kind {
                                tags.push(Tag::new(k.label(), Tone::Info).with_icon(kind_icon(k)));
                            }
                            if helpers.is_empty() {
                                tags.push(Tag::new(tr("users-care-no-helper"), Tone::Warning).with_icon(Icon::Warning));
                            }
                            if let Some(s) = &t.schedule {
                                match s.next(&today) {
                                    Some((from, _)) => tags.push(Tag::new(day_text(&prefs, &from), Tone::Neutral).with_icon(Icon::Calendar)),
                                    None => tags.push(Tag::new(tr("territories-tasks-over"), Tone::Neutral).with_icon(Icon::Calendar)),
                                }
                                if s.repeat != Repeat::Never {
                                    tags.push(Tag::new(s.repeat.label(), Tone::Neutral).with_icon(Icon::Clock));
                                }
                            }
                            if let Some(v) = t.last_visit() {
                                tags.push(Tag::new(tr!("users-care-last", date = day_text(&prefs, &v.date)), Tone::Neutral).with_icon(Icon::Check));
                            }
                            let person = name_of(t.person);
                            rsx! {
                                RecordCard {
                                    key: "{id}",
                                    title: person.clone(),
                                    avatar: person,
                                    subtitle: if helpers.is_empty() { None } else { Some(tr!("users-care-helpers-list", names = helpers.join(", "))) },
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
            CareDialog { key: "{id:?}", id, can_write, onclose: move |_| editing.set(None) }
        }
        if kinds_open() {
            KindsDialog { onclose: move |_| kinds_open.set(false) }
        }
    }
}

/// The people who may be helped: everyone still in the congregation.
fn helped_pool(dir: &crate::people::Directory) -> Vec<&Person> {
    dir.people.iter().filter(|p| p.moved_away.is_none()).collect()
}

#[component]
fn CareDialog(id: Option<u32>, can_write: bool, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.care_task(i).cloned());
    let kinds = dir.care_kind_list();
    let first_kind = kinds.first().map(|k| k.id).unwrap_or(1);
    let mut kind = use_signal(|| existing.as_ref().map(|t| t.kind).unwrap_or(first_kind));
    let mut person = use_signal(|| existing.as_ref().map(|t| t.person.to_string()).unwrap_or_default());
    let mut helpers = use_signal(|| existing.as_ref().map(|t| t.helpers.iter().map(|p| p.to_string()).collect::<BTreeSet<_>>()).unwrap_or_default());
    let mut notes = use_signal(|| existing.as_ref().and_then(|t| t.notes.clone()).unwrap_or_default());
    let mut scheduled = use_signal(|| existing.as_ref().is_some_and(|t| t.schedule.is_some()));
    let mut schedule = use_signal(|| {
        existing.as_ref().and_then(|t| t.schedule.clone()).unwrap_or_else(|| {
            let today = people::today_iso();
            TaskSchedule { from: today.clone(), to: today, repeat: Repeat::Weekly, ..TaskSchedule::default() }
        })
    });
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| false);
    // Who is helped: search and filters.
    let mut person_query = use_signal(String::new);
    let mut person_sel = use_signal(FilterSelection::new);
    // Who helps: people with the Elderly care privilege first.
    let mut query = use_signal(String::new);
    let mut sel = use_signal(FilterSelection::new);
    // A visit or ride that took place.
    let today = people::today_iso();
    let mut visit_date = use_signal(|| today.clone());
    let mut visit_by = use_signal(String::new);
    let mut visit_note = use_signal(String::new);

    let pool = helped_pool(&dir);
    let person_facets = people::facets_for(&dir, &pool, &person_query(), &person_sel(), people::standard_facets(&dir, &PICK_FACETS), &[]);
    let person_shown: Vec<&Person> = people::filter_pool(&dir, &pool, &person_query(), &person_sel(), &[], &prefs);
    let person_summary = tr!("people-people-shown", shown = person_shown.len(), total = pool.len());
    let person_rows: Vec<Row> = person_shown.iter().map(|p| Row::new(p.id.to_string(), p.display_name(&prefs)).with_subtitle(p.publisher_type.label())).collect();
    let person_groups = vec![RowGroup { title: tr("users-care-person"), rows: person_rows }];

    let helped: u32 = person().parse().unwrap_or(0);
    let helper_pool: Vec<&Person> = pool.iter().copied().filter(|p| p.id != helped).collect();
    let facets = people::facets_for(&dir, &helper_pool, &query(), &sel(), people::standard_facets(&dir, &PICK_FACETS), &[]);
    let mut current: Vec<&Person> = people::filter_pool(&dir, &helper_pool, &query(), &sel(), &[], &prefs);
    current.sort_by_cached_key(|p| (!helpers().contains(&p.id.to_string()), !p.privileges.contains(&Privilege::ElderlyCare), people::fold(&p.display_name(&prefs))));
    let summary = tr!("people-people-shown", shown = current.len(), total = helper_pool.len());
    let shown: Vec<String> = current.iter().map(|p| p.id.to_string()).collect();
    let rows: Vec<Row> = current
        .iter()
        .map(|p| {
            let mut r = Row::new(p.id.to_string(), p.display_name(&prefs)).with_subtitle(p.publisher_type.label());
            if p.privileges.contains(&Privilege::ElderlyCare) {
                r = r.with_tag(Tag::new(tr("people-privilege-elderly-care"), Tone::Info).with_icon(Icon::Family));
            }
            r
        })
        .collect();
    let s = schedule();
    let repeats: Vec<SelectOption> = Repeat::ALL.iter().map(|r| SelectOption::new(r.value(), r.label())).collect();
    let kind_options: Vec<SelectOption> = kinds.iter().map(|k| SelectOption::new(k.id.to_string(), k.label())).collect();
    let helper_options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("users-care-visit-by-nobody")))
        .chain(helpers().iter().filter_map(|h| h.parse::<u32>().ok()).filter_map(|h| dir.person(h)).map(|p| SelectOption::new(p.id.to_string(), p.display_name(&prefs))))
        .collect();
    let history: Vec<ListEntry> = existing
        .as_ref()
        .map(|t| {
            t.visits
                .iter()
                .rev()
                .map(|v| ListEntry {
                    icon: Icon::Check,
                    title: day_text(&prefs, &v.date),
                    subtitle: v.note.clone().unwrap_or_default(),
                    meta: v.by.and_then(|p| dir.person(p)).map(|p| p.display_name(&prefs)).unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    let save = move |_| {
        let draft = CareTaskDraft {
            kind: kind(),
            person: person().parse().unwrap_or(0),
            helpers: helpers().iter().filter_map(|p| p.parse().ok()).collect(),
            schedule: if scheduled() { Some(schedule()) } else { None },
            notes: notes(),
        };
        if draft.person == 0 {
            error.set(Some(tr("users-care-error-person")));
            return;
        }
        match state.update_directory(|d| d.save_care_task(id, draft)) {
            Ok(_) => {
                toaster.success(tr("users-care-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    let record = move |_| {
        let Some(task) = id else { return };
        let today = people::today_iso();
        let by = visit_by().parse().ok();
        match state.update_directory(|d| d.record_care_visit(task, &visit_date(), by, &visit_note(), &today)) {
            Ok(()) => {
                toaster.success(tr("users-care-visit-saved"));
                visit_note.set(String::new());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("users-care-dialog-title") } else { tr("users-care-add") },
            description: tr("users-care-dialog-description"),
            actions: if can_write {
                Some(rsx! {
                    EditActions {
                        on_save: save,
                        on_cancel: move |_| onclose.call(()),
                        on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm.set(true))),
                    }
                })
            } else {
                None
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Field { label: tr("users-care-kind"), required: true,
                    Select { value: kind().to_string(), options: kind_options, onchange: move |v: String| { kind.set(v.parse().unwrap_or(1)); error.set(None); } }
                }
                Field { label: tr("users-care-person"), required: true, help: tr("users-care-person-help") }
                FilterBar {
                    query: person_query(),
                    on_query: move |q| person_query.set(q),
                    search_placeholder: tr("common-search-by-name"),
                    facets: person_facets,
                    selected: person_sel(),
                    on_select: move |v| person_sel.set(v),
                    summary: person_summary,
                }
                ChoiceList {
                    groups: person_groups,
                    selected: Some(person()).filter(|p| !p.is_empty()),
                    on_choose: move |v: Option<String>| { person.set(v.unwrap_or_default()); error.set(None); },
                }
                Switch {
                    checked: scheduled(),
                    label: tr("users-care-scheduled"),
                    description: tr("users-care-scheduled-help"),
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
                                    let length = crate::events::days_between(&w.from, &w.to).unwrap_or(0).max(0);
                                    w.to = crate::events::add_days(&v, length).unwrap_or_else(|| v.clone());
                                    w.from = v;
                                    error.set(None);
                                },
                            }
                        }
                        Field { label: tr("territories-tasks-repeat"),
                            Select { value: s.repeat.value(), options: repeats, onchange: move |v: String| schedule.write().repeat = Repeat::parse(&v) }
                        }
                        Field { label: tr("territories-tasks-start-time"), help: tr("territories-tasks-hours-help"),
                            TextInput { kind: InputKind::Time, value: s.start.clone().unwrap_or_default(), oninput: move |v: String| { schedule.write().start = Some(v); error.set(None); } }
                        }
                        Field { label: tr("territories-tasks-end-time"),
                            TextInput { kind: InputKind::Time, value: s.end.clone().unwrap_or_default(), oninput: move |v: String| { schedule.write().end = Some(v); error.set(None); } }
                        }
                        if s.repeat != Repeat::Never {
                            Field { label: tr("territories-tasks-until"), help: tr("territories-tasks-until-help"),
                                TextInput { kind: InputKind::Date, value: s.until.clone().unwrap_or_default(), oninput: move |v: String| { schedule.write().until = Some(v); error.set(None); } }
                            }
                        }
                    }
                }
                Field { label: tr("users-care-notes"), help: tr("users-care-notes-help"),
                    TextArea { value: notes(), rows: 2, oninput: move |v| notes.set(v) }
                }
                Field { label: tr("users-care-helpers"), help: tr!("territories-tasks-chosen", count = helpers().len()) }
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
                    selected: helpers(),
                    on_toggle: move |pid: String| {
                        let mut c = helpers.write();
                        if !c.remove(&pid) {
                            c.insert(pid);
                        }
                    },
                    on_all: move |on: bool| {
                        let mut c = helpers.write();
                        c.retain(|x| !shown.contains(x));
                        if on {
                            c.extend(shown.iter().cloned());
                        }
                    },
                }
                if existing.is_some() {
                    Divider { label: tr("users-care-history") }
                    if history.is_empty() {
                        Text { tone: TextTone::Muted, {tr("users-care-history-empty")} }
                    } else {
                        ItemList { items: history }
                    }
                    if can_write {
                        Grid { cols: 2,
                            Field { label: tr("users-care-visit-date"),
                                TextInput { kind: InputKind::Date, value: visit_date(), oninput: move |v| { visit_date.set(v); error.set(None); } }
                            }
                            Field { label: tr("users-care-visit-by"),
                                Select { value: visit_by(), options: helper_options, onchange: move |v| visit_by.set(v) }
                            }
                        }
                        Field { label: tr("users-care-visit-note"),
                            TextInput { value: visit_note(), oninput: move |v| visit_note.set(v) }
                        }
                        Cluster {
                            ActionButton { action: Action::Add, variant: ButtonVariant::Secondary, label: tr("users-care-visit-add"), onclick: record }
                        }
                    }
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("users-care-delete-title"),
            message: tr("users-care-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_care_task(i));
                }
                toaster.success(tr("users-care-deleted"));
                onclose.call(());
            },
        }
    }
}

/// The kinds of help: the built-in ones (renamed or not) and the congregation's own.
#[component]
fn KindsDialog(onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let dir = state.directory();
    let kinds = dir.care_kind_list();
    let mut editing = use_signal(|| None::<u32>);
    let mut name = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut confirm_delete = use_signal(|| false);
    let entries: Vec<ListEntry> = kinds
        .iter()
        .map(|k| {
            let n = dir.care_tasks.iter().filter(|t| t.kind == k.id).count();
            ListEntry {
                icon: kind_icon(k),
                title: k.label(),
                subtitle: if k.built_in.is_some() { tr("users-care-kind-built-in") } else { String::new() },
                meta: tr!("users-care-tasks-count", count = n),
            }
        })
        .collect();
    let options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("users-care-kind-new"))).chain(kinds.iter().map(|k| SelectOption::new(k.id.to_string(), k.label()))).collect();
    let reset = move || {
        let (mut e, mut n, mut err) = (editing, name, error);
        e.set(None);
        n.set(String::new());
        err.set(None);
    };
    let save = move |_| match state.update_directory(|d| d.save_care_kind(editing(), &name())) {
        Ok(_) => {
            toaster.success(tr("users-care-kind-saved"));
            reset();
        }
        Err(e) => error.set(Some(e)),
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("users-care-kinds"),
            description: tr("users-care-kinds-description"),
            Stack {
                ItemList { items: entries }
                Divider { label: tr("users-care-kind-edit") }
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Field { label: tr("users-care-kind"),
                    Select {
                        value: editing().map(|i| i.to_string()).unwrap_or_default(),
                        options,
                        onchange: move |v: String| {
                            let id: Option<u32> = v.parse().ok();
                            editing.set(id);
                            let current = id.and_then(|i| state.directory().care_kind(i)).map(|k| k.label()).unwrap_or_default();
                            name.set(current);
                            error.set(None);
                        },
                    }
                }
                Field { label: tr("common-name"), help: if editing().is_some_and(|i| i <= 2) { tr("users-care-kind-name-help") } else { String::new() },
                    TextInput { value: name(), placeholder: tr("users-care-kind-placeholder"), oninput: move |v| { name.set(v); error.set(None); } }
                }
                Cluster { gap: Gap::Sm,
                    ActionButton { action: if editing().is_some() { Action::Save } else { Action::Add }, variant: ButtonVariant::Secondary, onclick: save }
                    if editing().is_some() {
                        ActionButton { action: Action::Cancel, onclick: move |_| reset() }
                        ActionButton { action: Action::Delete, onclick: move |_| confirm_delete.set(true) }
                    }
                }
            }
        }
        ConfirmDialog {
            open: confirm_delete(),
            title: tr!("users-care-kind-delete-title", name = name()),
            message: tr("users-care-kind-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm_delete.set(false),
            onconfirm: move |_| {
                confirm_delete.set(false);
                if let Some(id) = editing() {
                    match state.update_directory(|d| d.delete_care_kind(id)) {
                        Ok(()) => reset(),
                        Err(e) => error.set(Some(e)),
                    }
                }
            },
        }
    }
}
