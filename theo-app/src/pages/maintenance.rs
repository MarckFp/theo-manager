//! *Departments › Maintenance*: tasks with dates, in categories and with labels, each looked
//! after by several people with the *Maintenance* privilege. The people report from *My
//! assignments* whether they could finish it; a task stays open until someone reports it done.
//! Rules: `theo-core/src/maintenance.rs`.

use crate::people::{today_iso, Directory, Label, LabelColor, LabelTone as _};
use crate::prefs::Preferences;
use crate::state::use_app_state;
use dioxus::prelude::*;
use std::collections::BTreeSet;
use theo_core::duties::{MaintenanceDraft, MaintenanceTask};
use theo_core::maintenance::{TagList, TaskState};
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

const PAGE: &str = "departments/maintenance";

fn name(dir: &Directory, prefs: &Preferences, id: u32) -> String {
    dir.person(id).map(|p| p.display_name(prefs)).unwrap_or_else(|| tr("common-unknown"))
}

fn date_text(prefs: &Preferences, iso: &str) -> String {
    crate::people::parse_date(iso).map(|d| prefs.format_date(d)).unwrap_or_else(|| iso.to_string())
}

/// The state of a task as a tag: overdue since, due on, open without a date, or done.
pub(super) fn state_tag(dir: &Directory, prefs: &Preferences, task: u32, today: &str) -> Tag {
    let next = dir.maintenance_next(task);
    match (dir.maintenance_state(task, today), next) {
        (TaskState::Done, _) => Tag::new(tr("service-maintenance-done"), Tone::Success).with_icon(Icon::Check),
        (TaskState::Overdue, Some(d)) => Tag::new(tr!("service-maintenance-overdue-since", date = date_text(prefs, &d)), Tone::Error).with_icon(Icon::Warning),
        (_, Some(d)) => Tag::new(tr!("service-maintenance-due-on", date = date_text(prefs, &d)), Tone::Info).with_icon(Icon::Calendar),
        _ => Tag::new(tr("service-maintenance-open"), Tone::Neutral).with_icon(Icon::Clock),
    }
}

/// `/app/departments/maintenance`
#[component]
pub fn MaintenancePage() -> Element {
    let state = use_app_state();
    if !state.can_read(PAGE) {
        return rsx! {
            Page { title: tr("service-department-maintenance"),
                EmptyState { icon: Icon::Lock, title: tr("meetings-no-access"), description: tr("meetings-no-access-help") }
            }
        };
    }
    let planner = state.can_write(PAGE);
    let prefs = state.preferences();
    let dir = state.directory();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let mut tab = use_signal(|| "open".to_string());
    let mut query = use_signal(String::new);
    let mut editing = use_signal(|| None::<Option<u32>>);
    let mut tags = use_signal(|| None::<TagList>);
    let mut exporting = use_signal(|| false);
    let today = today_iso();
    let t = tab();
    let q = crate::people::fold(&query());
    let open_count = dir.maintenance_tasks.iter().filter(|x| dir.maintenance_state(x.id, &today) != TaskState::Done).count();
    let overdue = dir.maintenance_tasks.iter().filter(|x| dir.maintenance_state(x.id, &today) == TaskState::Overdue).count();
    let shown: Vec<MaintenanceTask> = dir
        .maintenance_tasks
        .iter()
        .filter(|x| (dir.maintenance_state(x.id, &today) == TaskState::Done) == (t == "done"))
        .filter(|x| q.is_empty() || crate::people::fold(&format!("{} {}", x.title, x.notes.clone().unwrap_or_default())).contains(&q))
        .cloned()
        .collect();
    // Tasks by category (in the categories' order, those without one last), soonest first.
    let mut sections: Vec<(Option<Label>, Vec<MaintenanceTask>)> = dir.maintenance_settings.categories.iter().map(|c| (Some(c.clone()), Vec::new())).collect();
    sections.push((None, Vec::new()));
    for task in shown {
        let i = sections.iter().position(|(c, _)| c.as_ref().map(|c| c.id) == task.category).unwrap_or(sections.len() - 1);
        sections[i].1.push(task);
    }
    for (_, list) in sections.iter_mut() {
        list.sort_by_cached_key(|x| dir.maintenance_next(x.id).unwrap_or_else(|| "9999".into()));
    }
    let any = sections.iter().any(|(_, l)| !l.is_empty());
    rsx! {
        Page {
            title: tr("service-department-maintenance"),
            subtitle: tr!("service-maintenance-subtitle", congregation = congregation, open = open_count, overdue = overdue),
            actions: rsx! {
                ActionButton { action: Action::Export, variant: ButtonVariant::Secondary, onclick: move |_| exporting.set(true) }
                if planner {
                    MenuButton {
                        label: tr("service-maintenance-tags"),
                        icon: Icon::Tag,
                        items: vec![
                            MenuItem::new("categories", tr("service-maintenance-categories"), Icon::Building),
                            MenuItem::new("labels", tr("common-labels"), Icon::Tag),
                        ],
                        onselect: move |v: String| tags.set(Some(if v == "categories" { TagList::Category } else { TagList::Label })),
                    }
                    ActionButton { action: Action::Add, label: tr("service-maintenance-add"), onclick: move |_| editing.set(Some(None)) }
                }
            },
            StickyBar {
                Segmented {
                    value: t.clone(),
                    options: vec![
                        Segment { value: "open".into(), label: tr("service-maintenance-tab-open"), icon: Some(Icon::Clock) },
                        Segment { value: "done".into(), label: tr("service-maintenance-tab-done"), icon: Some(Icon::Check) },
                        Segment { value: "statistics".into(), label: tr("meetings-statistics"), icon: Some(Icon::Chart) },
                    ],
                    onchange: move |v: String| tab.set(v),
                }
                if t != "statistics" {
                    TextInput { kind: InputKind::Search, value: query(), icon: Icon::Search, placeholder: tr("service-maintenance-search"), oninput: move |v| query.set(v) }
                }
            }
            if t == "statistics" {
                StatisticsTab {}
            } else if !any {
                EmptyState {
                    icon: Icon::Maintenance,
                    title: tr(if t == "done" { "service-maintenance-none-done" } else { "service-maintenance-none-open" }),
                    description: tr("service-maintenance-none-help"),
                }
            } else {
                for (category, list) in sections.into_iter().filter(|(_, l)| !l.is_empty()) {
                    {
                        let title = category.as_ref().map(|c| c.name.clone()).unwrap_or_else(|| tr("service-maintenance-no-category"));
                        let key = category.as_ref().map(|c| c.id).unwrap_or(0);
                        rsx! {
                            Stack { key: "{key}", gap: Gap::Sm,
                                Heading { level: HeadingLevel::H3, "{title}" }
                                Grid { cols: 3, gap: Gap::Sm,
                                    for task in list.iter() {
                                        {
                                            let id = task.id;
                                            let mut tags = vec![state_tag(&dir, &prefs, id, &today)];
                                            for l in task.labels.iter().filter_map(|l| dir.maintenance_tag(TagList::Label, *l)) {
                                                tags.push(Tag::new(l.name.clone(), l.color.tone()).with_icon(Icon::Tag));
                                            }
                                            let away = dir.maintenance_away(id);
                                            if !away.is_empty() {
                                                tags.push(Tag::new(tr!("service-cleaning-away", count = away.len()), Tone::Warning).with_icon(Icon::Absence));
                                            }
                                            let people: Vec<String> = task.people.iter().map(|p| name(&dir, &prefs, *p)).collect();
                                            let last = dir.maintenance_reports_of(id).first().map(|r| {
                                                let what = if r.done { tr("service-maintenance-reported-done") } else { tr("service-maintenance-reported-not-done") };
                                                format!("{what}: {}", r.note.clone().unwrap_or_default())
                                            });
                                            let subtitle = last.or_else(|| (!people.is_empty()).then(|| people.join(", "))).unwrap_or_else(|| tr("service-maintenance-nobody"));
                                            rsx! {
                                                RecordCard {
                                                    key: "{id}",
                                                    title: task.title.clone(),
                                                    avatar: task.title.clone(),
                                                    subtitle: Some(subtitle),
                                                    tags,
                                                    onclick: move |_| editing.set(Some(Some(id))),
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(id) = editing() {
            TaskDialog { key: "{id:?}", id, planner, onclose: move |_| editing.set(None) }
        }
        if let Some(list) = tags() {
            TagsDialog { list, onclose: move |_| tags.set(None) }
        }
        if exporting() {
            super::departments::MonthsExportDialog {
                title: tr!("service-export-title", what = tr("service-department-maintenance")),
                help: tr("service-export-maintenance-help"),
                first: crate::ministry::this_month(),
                file: "maintenance".to_string(),
                months: false,
                make: Callback::new(move |_: Vec<crate::reports::Ym>| maintenance_table(&state)),
                onclose: move |_| exporting.set(false),
            }
        }
    }
}

/// A task: planners change it (and can mark it done); everyone sees it and its reports.
#[component]
fn TaskDialog(id: Option<u32>, planner: bool, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let today = today_iso();
    let existing = id.and_then(|i| dir.maintenance_task(i).cloned());
    let mut draft = use_signal(|| match &existing {
        Some(t) => MaintenanceDraft {
            title: t.title.clone(),
            notes: t.notes.clone().unwrap_or_default(),
            every_days: t.every_days,
            due: t.due.clone().unwrap_or_default(),
            people: t.people.clone(),
            category: t.category,
            labels: t.labels.clone(),
        },
        None => MaintenanceDraft { due: today.clone(), ..Default::default() },
    });
    let mut every_text = use_signal(|| draft.peek().every_days.map(|n| n.to_string()).unwrap_or_default());
    // "Mark done": the day it was done (today unless said otherwise).
    let mut done_on = use_signal(today_iso);
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| false);
    let d = draft();
    let categories: Vec<SelectOption> =
        std::iter::once(SelectOption::new("", tr("service-maintenance-no-category"))).chain(dir.maintenance_settings.categories.iter().map(|c| SelectOption::new(c.id.to_string(), c.name.clone()))).collect();
    let chosen: BTreeSet<String> = d.people.iter().map(|p| p.to_string()).collect();
    let due_day = Some(d.due.clone()).filter(|x| !x.is_empty());
    let rows: Vec<Row> = dir
        .maintenance_people()
        .into_iter()
        .map(|p| {
            let mut r = Row::new(p.to_string(), name(&dir, &prefs, p));
            if due_day.as_ref().is_some_and(|day| dir.is_away(p, day)) {
                r = r.with_tag(Tag::new(tr("meetings-away"), Tone::Error).with_icon(Icon::Absence));
            }
            r
        })
        .collect();
    let reports: Vec<(String, String, bool, String)> = id
        .map(|i| dir.maintenance_reports_of(i).into_iter().map(|r| (date_text(&prefs, &r.date), name(&dir, &prefs, r.person), r.done, r.note.clone().unwrap_or_default())).collect())
        .unwrap_or_default();
    let save = move |_| {
        let mut x = draft();
        let every = every_text().trim().to_string();
        x.every_days = if every.is_empty() { None } else { every.parse().ok().or(Some(0)) };
        match state.update_directory(|dir| dir.save_maintenance_task(id, &x)) {
            Ok(_) => {
                toaster.success(tr("service-maintenance-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    let state_text = id.map(|i| state_tag(&dir, &prefs, i, &today));
    let open_task = id.filter(|i| dir.maintenance_state(*i, &today) != TaskState::Done);
    let actions = if planner {
        rsx! {
            if let Some(i) = open_task {
                ActionButton {
                    action: Action::Apply,
                    variant: ButtonVariant::Secondary,
                    label: tr("service-maintenance-mark-done"),
                    onclick: move |_| {
                        let day = done_on();
                        if crate::people::parse_date(&day).is_none() || day > today_iso() {
                            error.set(Some(tr("service-maintenance-error-future")));
                            return;
                        }
                        state.update_directory(|d| d.maintenance_done(i, &day));
                        toaster.success(tr("service-maintenance-marked-done"));
                        onclose.call(());
                    },
                }
            }
            EditActions {
                on_save: save,
                on_cancel: move |_| onclose.call(()),
                on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm.set(true))),
            }
        }
    } else {
        rsx! { ActionButton { action: Action::Done, onclick: move |_| onclose.call(()) } }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { d.title.clone() } else { tr("service-maintenance-add") },
            description: tr("service-maintenance-dialog-help"),
            actions,
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                if let Some(t) = state_text {
                    Cluster { Badge { tone: t.tone, icon: t.icon.unwrap_or(Icon::Info), "{t.label}" } }
                }
                if planner && open_task.is_some() {
                    Field { label: tr("service-maintenance-done-on"), help: tr("service-maintenance-done-on-help"),
                        TextInput { kind: InputKind::Date, value: done_on(), oninput: move |v| { done_on.set(v); error.set(None); } }
                    }
                }
                if planner {
                    Field { label: tr("common-title"), required: true,
                        TextInput { value: d.title.clone(), placeholder: tr("service-maintenance-title-placeholder"), oninput: move |v| { draft.write().title = v; error.set(None); } }
                    }
                    Grid { cols: 3,
                        Field { label: tr("service-maintenance-date"),
                            TextInput { kind: InputKind::Date, value: d.due.clone(), oninput: move |v| { draft.write().due = v; error.set(None); } }
                        }
                        Field { label: tr("service-maintenance-every"), help: tr("service-maintenance-every-help"),
                            TextInput { kind: InputKind::Count, value: every_text(), oninput: move |v| { every_text.set(v); error.set(None); } }
                        }
                        Field { label: tr("service-maintenance-category"),
                            Select { value: d.category.map(|c| c.to_string()).unwrap_or_default(), options: categories, onchange: move |v: String| draft.write().category = v.parse().ok() }
                        }
                    }
                    if !dir.maintenance_settings.labels.is_empty() {
                        Field { label: tr("common-labels"),
                            Cluster { gap: Gap::Sm,
                                for l in dir.maintenance_settings.labels.iter() {
                                    {
                                        let lid = l.id;
                                        rsx! {
                                            TagToggle {
                                                key: "{lid}",
                                                label: l.name.clone(),
                                                tone: l.color.tone(),
                                                selected: d.labels.contains(&lid),
                                                onclick: move |_| {
                                                    let mut w = draft.write();
                                                    match w.labels.iter().position(|x| *x == lid) {
                                                        Some(i) => {
                                                            w.labels.remove(i);
                                                        }
                                                        None => w.labels.push(lid),
                                                    }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Field { label: tr("common-notes"),
                        TextArea { value: d.notes.clone(), rows: 3, oninput: move |v| draft.write().notes = v }
                    }
                    Field { label: tr("service-maintenance-who"), help: tr("service-maintenance-who-help") }
                    if rows.is_empty() {
                        Text { tone: TextTone::Muted, {tr("service-maintenance-no-people")} }
                    } else {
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
                        }
                    }
                } else {
                    if !d.notes.is_empty() {
                        Text { "{d.notes}" }
                    }
                    Text { tone: TextTone::Small, {d.people.iter().map(|p| name(&dir, &prefs, *p)).collect::<Vec<_>>().join(", ")} }
                }
                if !reports.is_empty() {
                    Card { title: tr("service-maintenance-reports"), icon: Icon::History,
                        ItemList {
                            compact: true,
                            items: reports
                                .iter()
                                .map(|(date, who, done, note)| ListEntry {
                                    icon: if *done { Icon::Check } else { Icon::Warning },
                                    title: format!("{who} · {}", if *done { tr("service-maintenance-reported-done") } else { tr("service-maintenance-reported-not-done") }),
                                    subtitle: note.clone(),
                                    meta: date.clone(),
                                })
                                .collect::<Vec<_>>(),
                        }
                    }
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("service-maintenance-delete-title"),
            message: tr("service-maintenance-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_maintenance_task(i));
                }
                toaster.success(tr("service-maintenance-deleted"));
                onclose.call(());
            },
        }
    }
}

/// Add, rename, recolour and delete maintenance categories or labels.
#[component]
fn TagsDialog(list: TagList, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let dir = state.directory();
    let mut editing = use_signal(|| None::<u32>);
    let mut name = use_signal(String::new);
    let mut color = use_signal(|| LabelColor::Blue.value().to_string());
    let mut error = use_signal(|| None::<String>);
    let mut confirm_delete = use_signal(|| false);
    let items: Vec<Label> = match list {
        TagList::Category => dir.maintenance_settings.categories.clone(),
        TagList::Label => dir.maintenance_settings.labels.clone(),
    };
    let entries: Vec<ListEntry> = items
        .iter()
        .map(|l| {
            let n = dir.maintenance_tasks.iter().filter(|t| if list == TagList::Category { t.category == Some(l.id) } else { t.labels.contains(&l.id) }).count();
            ListEntry { icon: Icon::Tag, title: l.name.clone(), subtitle: format!("{} · {}", l.color.label(), tr!("service-maintenance-tasks-count", count = n)), meta: String::new() }
        })
        .collect();
    let reset = move || {
        let (mut e, mut n, mut c, mut err) = (editing, name, color, error);
        e.set(None);
        n.set(String::new());
        c.set(LabelColor::Blue.value().to_string());
        err.set(None);
    };
    let save = move |_| {
        let id = editing();
        match state.update_directory(|d| d.save_maintenance_tag(list, id, &name(), LabelColor::parse(&color()))) {
            Ok(_) => {
                toaster.success(tr("service-maintenance-tag-saved"));
                reset();
            }
            Err(e) => error.set(Some(e)),
        }
    };
    let color_options: Vec<(String, String, Tone)> = LabelColor::ALL.iter().map(|c| (c.value().to_string(), c.label(), c.tone())).collect();
    let title = if list == TagList::Category { tr("service-maintenance-categories") } else { tr("common-labels") };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title,
            description: tr(if list == TagList::Category { "service-maintenance-categories-help" } else { "service-maintenance-labels-help" }),
            actions: rsx! { ActionButton { action: Action::Done, onclick: move |_| onclose.call(()) } },
            Stack { gap: Gap::Lg,
                if !entries.is_empty() {
                    ItemList {
                        items: entries,
                        on_select: move |i: usize| {
                            if let Some(l) = items.get(i).cloned() {
                                editing.set(Some(l.id));
                                name.set(l.name);
                                color.set(l.color.value().to_string());
                                error.set(None);
                            }
                        },
                    }
                }
                Grid { cols: 2,
                    Field { label: tr("common-name"), required: true, error: error(),
                        TextInput { value: name(), oninput: move |v| { name.set(v); error.set(None); } }
                    }
                    Field { label: tr("users-colour"),
                        ColorPicker { value: color(), options: color_options, onchange: move |v| color.set(v) }
                    }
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
            title: tr!("service-maintenance-tag-delete-title", name = name()),
            message: tr("service-maintenance-tag-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm_delete.set(false),
            onconfirm: move |_| {
                confirm_delete.set(false);
                if let Some(id) = editing() {
                    state.update_directory(|d| d.delete_maintenance_tag(list, id));
                }
                reset();
            },
        }
    }
}

#[component]
fn StatisticsTab() -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let today = today_iso();
    let from = crate::territories::add_months(&today, -12).unwrap_or_else(|| today.clone());
    let by_category = dir.maintenance_by_category(&today);
    let per_person = dir.maintenance_per_person(&from, &today);
    let (open, overdue, done) = by_category.iter().fold((0, 0, 0), |a, (_, o, v, d)| (a.0 + o, a.1 + v, a.2 + d));
    let reports_done = dir.maintenance_reports.iter().filter(|r| r.done && r.date >= from).count();
    let top = per_person.first().map(|x| x.1 + x.2).unwrap_or(1).max(1);
    // Reported done per month, the last 6 months.
    let now = crate::ministry::this_month();
    let data: Vec<ChartPoint> = (0..6)
        .rev()
        .map(|i| {
            let m = crate::reports::shift(now, -i);
            let key = format!("{:04}-{:02}", m.0, m.1);
            let n = dir.maintenance_reports.iter().filter(|r| r.done && r.date.starts_with(&key)).count();
            ChartPoint::new(crate::reports::short_month(m), n as f64)
        })
        .collect();
    rsx! {
        Grid { cols: 4, gap: Gap::Sm, compact: true,
            Card { StatTile { label: tr("service-maintenance-tab-open"), value: open.to_string(), icon: Icon::Clock, delta: String::new() } }
            Card { StatTile { label: tr("service-maintenance-stat-overdue"), value: overdue.to_string(), icon: Icon::Warning, delta: String::new() } }
            Card { StatTile { label: tr("service-maintenance-tab-done"), value: done.to_string(), icon: Icon::Check, delta: String::new() } }
            Card { StatTile { label: tr("service-maintenance-stat-reports"), value: reports_done.to_string(), icon: Icon::History, delta: tr!("meetings-last-months", count = 12) } }
        }
        Grid { cols: 2,
            Card { title: tr("service-maintenance-stat-by-category"), icon: Icon::Building,
                if by_category.is_empty() {
                    Text { tone: TextTone::Muted, {tr("service-maintenance-none-open")} }
                } else {
                    Stack { gap: Gap::Sm,
                        for (c, o, v, d) in by_category.iter() {
                            ProgressRow {
                                key: "{c:?}",
                                label: c.and_then(|c| dir.maintenance_tag(TagList::Category, c)).map(|l| l.name.clone()).unwrap_or_else(|| tr("service-maintenance-no-category")),
                                detail: tr!("service-maintenance-stat-category-detail", open = *o, overdue = *v, done = *d),
                                value: *d as f64,
                                max: (o + v + d).max(1) as f64,
                                tone: if *v > 0 { Tone::Warning } else { Tone::Success },
                            }
                        }
                    }
                }
            }
            Card { title: tr("service-maintenance-stat-done-per-month"), icon: Icon::Chart,
                BarChart { data, highlight_last: true }
            }
        }
        Card { title: tr("meetings-stat-per-person"), icon: Icon::Users,
            if per_person.is_empty() {
                Text { tone: TextTone::Muted, {tr("service-maintenance-no-people")} }
            } else {
                Stack { gap: Gap::Sm,
                    for (p, d, n) in per_person.iter() {
                        ProgressRow {
                            key: "{p}",
                            label: name(&dir, &prefs, *p),
                            detail: tr!("service-maintenance-stat-person-detail", done = *d, not_done = *n),
                            value: (*d + *n) as f64,
                            max: top as f64,
                            tone: Tone::Neutral,
                        }
                    }
                }
            }
        }
    }
}

/// Every task: category, title, labels, state and date, how often, who, and the latest report.
fn maintenance_table(state: &crate::state::AppState) -> crate::export::Table {
    let prefs = state.report_preferences();
    let dir = state.directory();
    let today = today_iso();
    let mut tasks: Vec<&MaintenanceTask> = dir.maintenance_tasks.iter().collect();
    tasks.sort_by_cached_key(|t| (t.category.and_then(|c| dir.maintenance_settings.categories.iter().position(|x| x.id == c)).unwrap_or(usize::MAX), dir.maintenance_next(t.id).unwrap_or_else(|| "9999".into())));
    let rows: Vec<Vec<String>> = tasks
        .iter()
        .map(|t| {
            let category = t.category.and_then(|c| dir.maintenance_tag(TagList::Category, c)).map(|l| l.name.clone()).unwrap_or_default();
            let labels = t.labels.iter().filter_map(|l| dir.maintenance_tag(TagList::Label, *l)).map(|l| l.name.clone()).collect::<Vec<_>>().join(", ");
            let every = t.every_days.map(|n| tr!("common-days-count", count = n)).unwrap_or_default();
            let people = t.people.iter().map(|p| name(&dir, &prefs, *p)).collect::<Vec<_>>().join(", ");
            let last = dir.maintenance_reports_of(t.id).first().map(|r| {
                let what = if r.done { tr("service-maintenance-reported-done") } else { tr("service-maintenance-reported-not-done") };
                format!("{} · {what}{}", date_text(&prefs, &r.date), r.note.as_ref().map(|n| format!(": {n}")).unwrap_or_default())
            });
            vec![category, t.title.clone(), labels, state_tag(&dir, &prefs, t.id, &today).label, every, people, last.unwrap_or_default()]
        })
        .collect();
    crate::export::Table {
        title: format!("{} · {}", state.active_congregation().map(|c| c.name).unwrap_or_default(), tr("service-department-maintenance")),
        subtitle: date_text(&prefs, &today),
        columns: vec![
            tr("service-maintenance-category"),
            tr("common-title"),
            tr("common-labels"),
            tr("service-export-state"),
            tr("service-maintenance-every"),
            tr("service-maintenance-who"),
            tr("service-export-last-report"),
        ],
        widths: vec![1.2, 2.2, 1.2, 1.6, 0.9, 1.8, 2.4],
        rows,
    }
}
