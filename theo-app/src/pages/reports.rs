//! *Ministry › Field service reports*: a month view (enter and check reports), statistics for a
//! service year, and the auxiliary pioneer goals. Also the report form and the reports card of
//! the person page. Behaviour: `docs/model/m10-field-service-reports.md`.

use super::users::{save_export, ExportMenu};
use crate::export::{Format, Table};
use crate::people::{self, Activity, Directory, Person, PublisherType};
use crate::reports::{
    self, month_label, reporting_month, service_year, service_year_label, service_year_months, short_month, GoalProgress,
    Kind, Report, ReportDraft, ReportStatus, Ym, AUX_GOAL, AUX_GOAL_SHORT, CREDIT_MAX, LATE_DAY, WARN_DAY, YEARLY_GOAL,
};
use crate::state::use_app_state;
use crate::Route;
use dioxus::prelude::*;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_i18n::tr;

/// "3 studies", "1 study".
fn studies_count(n: u32) -> String {
    tr!("reports-studies-count", count = n)
}

/// "52 h (40 + 12 credit) · 3 studies" or "Took part · 1 study".
fn summary(r: &Report) -> String {
    let studies = studies_count(r.studies);
    match r.hours {
        Some(h) => match r.credit {
            Some(c) => tr!("reports-summary-hours-credit", total = r.total(), hours = h, credit = c, studies = studies),
            None => tr!("reports-summary-hours", hours = h, studies = studies),
        },
        None if r.took_part => tr!("reports-summary-took-part", studies = studies),
        None => tr!("reports-summary-did-not-take-part", studies = studies),
    }
}

/// "12 / 50 h".
fn hours_of(hours: u32, goal: u32) -> String {
    tr!("reports-hours-slash-goal", hours = hours, goal = goal)
}

/// "12 h".
fn hours_text(hours: impl Into<theo_i18n::Arg>) -> String {
    theo_i18n::tr_with("common-h-short", &[("count", hours.into())])
}

/// "Service year 2025/2026".
fn service_year_text(start: i32) -> String {
    tr!("reports-service-year-label", year = service_year_label(start))
}

fn goal_note(g: &GoalProgress) -> (String, Tone) {
    if g.exempt {
        return (tr("reports-goal-infirm"), Tone::Success);
    }
    match g.kind {
        Kind::Pioneer if g.on_track() => (tr!("reports-goal-on-track-expected", expected = g.expected), Tone::Success),
        Kind::Pioneer => (tr!("reports-goal-behind-expected", behind = g.expected - g.hours, expected = g.expected), Tone::Warning),
        _ => {
            let tone = if g.months_met == g.months { Tone::Success } else { Tone::Warning };
            (tr!("reports-goal-months-met", met = g.months_met, months = g.months), tone)
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Page and tabs
// ---------------------------------------------------------------------------------------------

/// `/app/ministry/reports`
#[component]
pub fn ReportsPage() -> Element {
    let mut state = use_app_state();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let tab = (state.report_tab)();
    let (min, max) = state.directory().report_range();
    let ym = (state.report_month)().unwrap_or_else(reporting_month);
    rsx! {
        Page {
            title: tr("common-field-service-reports"),
            subtitle: tr!("reports-subtitle", congregation = congregation.clone()),
            // The tabs (and the month on the Month tab) stay in view while you scroll.
            StickyBar {
                Segmented {
                    value: tab.clone(),
                    options: vec![
                        Segment { value: "month".into(), label: tr("common-month"), icon: Some(Icon::Calendar) },
                        Segment { value: "statistics".into(), label: tr("reports-tab-statistics"), icon: Some(Icon::Chart) },
                        Segment { value: "goals".into(), label: tr("reports-tab-goals"), icon: Some(Icon::Privilege) },
                    ],
                    onchange: move |v: String| state.report_tab.set(v),
                }
                if tab == "month" {
                    MonthPicker { value: ym, min, max, today: reporting_month(), full_width: true, onchange: move |v| state.report_month.set(Some(v)) }
                } else {
                    // Statistics and goals: the service year (September to August), like meeting attendance.
                    YearPicker {
                        value: report_year(&state),
                        min: service_year(min),
                        max: service_year(max).max(service_year(reporting_month())),
                        current: service_year(reporting_month()),
                        label: service_year_text(report_year(&state)),
                        full_width: true,
                        onchange: move |y| state.report_year.set(Some(y)),
                    }
                }
            }
            match tab.as_str() {
                "statistics" => rsx! { StatisticsTab {} },
                "goals" => rsx! { GoalsTab {} },
                _ => rsx! { MonthTab {} },
            }
        }
    }
}

/// The report status filter (the other filters are the standard people filters).
const F_REPORT_STATUS: &str = "report-status";

/// The people filters the reports list shares with *All users* (not status or consent).
const PEOPLE_FACETS: [&str; 6] =
    [people::FACET_TYPE, people::FACET_APPOINTMENT, people::FACET_GROUP, people::FACET_ACTIVITY, people::FACET_GENDER, people::FACET_ANOINTED];

#[component]
fn MonthTab() -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let ym = (state.report_month)().unwrap_or_else(reporting_month);
    let mut editing = use_signal(|| None::<(u32, Ym)>);
    let query = (state.report_query)();
    let sel = (state.report_filters)();

    let s = dir.month_summary(ym);
    let reporters: Vec<&Person> = dir.reporters();
    let status_dir = dir.clone();
    let extra = [people::ExtraFacet {
        def: (
            F_REPORT_STATUS,
            tr("reports-filter-status"),
            Icon::Report,
            [ReportStatus::Received, ReportStatus::NotYet, ReportStatus::Missing, ReportStatus::Late].into_iter().map(|s| (s.value().to_string(), s.label())).collect(),
        ),
        values: Box::new(move |p: &Person| vec![status_dir.report_status(p.id, ym).value().to_string()]),
    }];
    let facets = people::facets_for(&dir, &reporters, &query, &sel, people::standard_facets(&dir, &PEOPLE_FACETS), &extra);
    let shown: Vec<&Person> = people::filter_pool(&dir, &reporters, &query, &sel, &extra, &prefs);
    let cards: Vec<(u32, String, Option<String>, Vec<Tag>)> = shown
        .iter()
        .map(|p| {
            let kind = dir.kind_for(p, ym);
            let mut tags = Vec::new();
            match dir.report(p.id, ym) {
                None => {
                    match dir.report_status(p.id, ym) {
                        ReportStatus::Late => tags.push(Tag::new(ReportStatus::Late.label(), Tone::Error).with_icon(Icon::Error)),
                        ReportStatus::Missing => tags.push(Tag::new(ReportStatus::Missing.label(), Tone::Warning).with_icon(Icon::Warning)),
                        _ => tags.push(Tag::new(ReportStatus::NotYet.label(), Tone::Neutral).with_icon(Icon::Clock)),
                    }
                    if kind == Kind::AuxiliaryMonth {
                        tags.push(Tag::new(tr("common-auxiliary-pioneer"), Tone::Info));
                    }
                }
                Some(r) => {
                    if kind != Kind::Publisher {
                        tags.push(Tag::new(if kind == Kind::Pioneer { dir.type_for_month(p, ym).label() } else { theo_i18n::tr("common-auxiliary-pioneer") }, Tone::Info));
                    }
                    match r.hours {
                        Some(_) => {
                            let goal = matches!(kind, Kind::AuxiliaryMonth | Kind::ContinuousAuxiliary).then(|| dir.aux_goal(ym));
                            let tone = match goal {
                                Some(g) if r.total() >= g => Tone::Success,
                                Some(_) => Tone::Warning,
                                None => Tone::Neutral,
                            };
                            let label = match goal {
                                Some(g) => tr!("reports-hours-of-goal", hours = r.total(), goal = g),
                                None => hours_text(r.total()),
                            };
                            tags.push(Tag::new(label, tone).with_icon(Icon::Clock));
                        }
                        None if r.took_part => tags.push(Tag::new(tr("reports-took-part"), Tone::Success).with_icon(Icon::Check)),
                        None => tags.push(Tag::new(tr("reports-did-not-take-part"), Tone::Neutral)),
                    }
                    if r.studies > 0 {
                        tags.push(Tag::new(studies_count(r.studies), Tone::Neutral).with_icon(Icon::BookOpen));
                    }
                    if r.notes.is_some() {
                        tags.push(Tag::new(tr("common-note"), Tone::Neutral).with_icon(Icon::Note));
                    }
                }
            }
            let group = dir.home_group(p.id).map(|g| g.name.clone());
            (p.id, p.display_name(&prefs), group, tags)
        })
        .collect();
    let summary_text = tr!("reports-publishers-shown", shown = cards.len(), total = reporters.len());

    let on_export = {
        let (dir, prefs, congregation) = (dir.clone(), state.report_preferences(), congregation.clone());
        let ids: Vec<u32> = shown.iter().map(|p| p.id).collect();
        move |id: String| {
            let Some(format) = Format::parse(&id) else { return };
            let rows: Vec<Vec<String>> = ids
                .iter()
                .filter_map(|n| dir.person(*n))
                .map(|p| {
                    let r = dir.report(p.id, ym);
                    let opt = |v: Option<u32>| v.map(|x| x.to_string()).unwrap_or_default();
                    vec![
                        p.display_name(&prefs),
                        dir.home_group(p.id).map(|g| g.name.clone()).unwrap_or_default(),
                        dir.kind_for(p, ym).label(),
                        match r {
                            None => if dir.report_status(p.id, ym) == ReportStatus::Late { ReportStatus::Late.label() } else { ReportStatus::Missing.label() },
                            Some(r) if r.participated() => tr("common-yes"),
                            Some(_) => tr("common-no"),
                        },
                        opt(r.and_then(|r| r.hours)),
                        opt(r.and_then(|r| r.credit)),
                        r.map(|r| r.studies.to_string()).unwrap_or_default(),
                        if format == Format::Csv { r.and_then(|r| r.notes.clone()).unwrap_or_default() } else { String::new() },
                    ]
                })
                .collect();
            let mut columns: Vec<String> =
                ["common-name", "common-group", "reports-column-kind", "reports-took-part", "common-hours", "reports-credit", "common-bible-studies"].into_iter().map(tr).collect();
            let mut widths = vec![2.2, 1.0, 2.0, 1.0, 0.8, 0.8, 1.0];
            if format == Format::Csv {
                columns.push(tr("common-notes"));
                widths.push(2.0);
            }
            let rows = if format == Format::Csv { rows } else { rows.into_iter().map(|mut r| { r.pop(); r }).collect() };
            let table = Table {
                title: tr!("reports-export-title", congregation = congregation.clone(), month = month_label(ym)),
                subtitle: tr!("reports-publishers-count", count = rows.len()),
                columns,
                widths,
                rows,
            };
            save_export(&table, format, &congregation, &format!("reports-{}-{:02}", ym.0, ym.1), toaster);
        }
    };

    let intro = if ym == reporting_month() {
        tr!("reports-month-intro-current", month = month_label(ym), warn = WARN_DAY, late = LATE_DAY)
    } else {
        tr!("reports-month-intro-past", month = month_label(ym))
    };
    rsx! {
        Cluster { justify: Justify::Between,
            Text { tone: TextTone::Muted, "{intro}" }
            ExportMenu { csv_description: tr("reports-export-csv-description"), onselect: on_export }
        }
        Grid { cols: 4, gap: Gap::Sm, compact: true,
            Card { StatTile {
                label: ReportStatus::Received.label(),
                value: "{s.received} / {s.expected}",
                icon: Icon::Report,
                delta: if s.expected > s.received { tr!("reports-missing-count", count = s.expected - s.received) } else { tr("reports-all-in") },
                trend: if s.expected > s.received { Trend::Down } else { Trend::Up },
            } }
            Card { StatTile { label: tr("reports-took-part"), value: "{s.took_part}", icon: Icon::Footprints } }
            Card { StatTile { label: tr("reports-stat-hours-pioneers"), value: "{s.hours}", icon: Icon::Clock } }
            Card { StatTile { label: tr("common-bible-studies"), value: "{s.studies}", icon: Icon::BookOpen } }
        }
        FilterBar {
            query,
            on_query: move |v| state.report_query.set(v),
            search_placeholder: tr("common-search-by-name"),
            facets,
            selected: sel,
            on_select: move |v| state.report_filters.set(v),
            summary: summary_text,
        }
        if cards.is_empty() {
            EmptyState { icon: Icon::Search, title: tr("reports-no-publishers-match"), description: tr("common-nothing-matches-help") }
        } else {
            Grid { cols: 3, gap: Gap::Sm,
                for (id, name, subtitle, tags) in cards {
                    RecordCard {
                        key: "{id}",
                        title: name.clone(),
                        avatar: name,
                        subtitle,
                        tags,
                        onclick: move |_| editing.set(Some((id, ym))),
                    }
                }
            }
        }
        if let Some((person, month)) = editing() {
            ReportDialog { key: "{person}-{month.0}-{month.1}", person, month, onclose: move |_| editing.set(None) }
        }
    }
}

/// The service year of the Statistics and Goals tabs (the current one until another is chosen).
fn report_year(state: &crate::state::AppState) -> i32 {
    (state.report_year)().unwrap_or_else(|| service_year(reporting_month()))
}

#[component]
fn StatisticsTab() -> Element {
    let state = use_app_state();
    let dir = state.directory();
    let year = use_memo(move || report_year(&state));
    let months: Vec<Ym> = service_year_months(year()).into_iter().filter(|m| *m <= reporting_month()).collect();
    let sums: Vec<_> = months.iter().map(|m| (*m, dir.month_summary(*m))).collect();
    let n = sums.len().max(1) as f64;
    let avg_took = sums.iter().map(|(_, s)| s.took_part as f64).sum::<f64>() / n;
    let avg_received = sums.iter().map(|(_, s)| if s.expected == 0 { 0.0 } else { s.received as f64 / s.expected as f64 * 100.0 }).sum::<f64>() / n;
    let hours: u32 = sums.iter().map(|(_, s)| s.hours).sum();
    let avg_studies = sums.iter().map(|(_, s)| f64::from(s.studies)).sum::<f64>() / n;
    let chart: Vec<ChartPoint> = sums.iter().map(|(m, s)| ChartPoint::new(short_month(*m), s.took_part as f64)).collect();
    let groups = dir.group_stats(&months);
    let goals = dir.goals(year());
    let pioneers = goals.iter().filter(|g| g.kind == Kind::Pioneer).count();
    // Averages per publisher.
    let reporter_count = dir.reporters().len().max(1) as f64;
    let pioneer_hours: Vec<u32> = goals.iter().filter(|g| g.kind == Kind::Pioneer).map(|g| g.hours).collect();
    let avg_pioneer_month = if pioneer_hours.is_empty() { 0.0 } else { pioneer_hours.iter().sum::<u32>() as f64 / pioneer_hours.len() as f64 / n };
    let studies_per_publisher = avg_studies / reporter_count;

    rsx! {
        if months.is_empty() {
            EmptyState { icon: Icon::Calendar, title: tr("reports-no-reports-in-year") }
        } else {
            Grid { cols: 4, gap: Gap::Sm, compact: true,
                Card { StatTile { label: tr("reports-stat-took-part-average"), value: format!("{avg_took:.1}"), icon: Icon::Footprints } }
                Card { StatTile { label: tr("reports-stat-received-average"), value: format!("{avg_received:.0}%"), icon: Icon::Report } }
                Card { StatTile { label: tr("reports-stat-pioneer-hours-total"), value: "{hours}", icon: Icon::Clock, delta: tr!("common-months-count", count = months.len()) } }
                Card { StatTile { label: tr("reports-stat-studies-average"), value: format!("{avg_studies:.1}"), icon: Icon::BookOpen } }
            }
            Grid { cols: 2,
                Card { title: tr("reports-chart-took-part"), icon: Icon::Chart,
                    BarChart { data: chart, highlight_last: true }
                }
                Card { title: tr("reports-averages-per-publisher"), icon: Icon::Users,
                    ItemList {
                        items: vec![
                            ListEntry { icon: Icon::Clock, title: tr("reports-hours-per-pioneer"), subtitle: tr!("reports-pioneers-count", count = pioneers), meta: hours_text(format!("{avg_pioneer_month:.1}")) },
                            ListEntry { icon: Icon::BookOpen, title: tr("reports-studies-per-publisher"), subtitle: tr!("reports-publishers-count", count = dir.reporters().len()), meta: format!("{studies_per_publisher:.2}") },
                            ListEntry { icon: Icon::Footprints, title: tr("reports-share-took-part"), subtitle: tr("reports-average-of-months"), meta: format!("{:.0}%", avg_took / reporter_count * 100.0) },
                        ],
                    }
                }
            }
            Card { title: tr("common-field-service-groups"), icon: Icon::Group,
                ItemList {
                    items: groups.iter().map(|g| ListEntry {
                        icon: Icon::Group,
                        title: g.name.clone(),
                        subtitle: tr!("reports-group-stats", tookpart = format!("{:.1}", g.avg_took_part), members = g.members, studies = format!("{:.1}", g.avg_studies), hours = g.hours),
                        meta: tr!("reports-received-percent", percent = format!("{:.0}", g.received_pct)),
                    }).collect(),
                }
            }
        }
    }
}

#[component]
fn GoalsTab() -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let year = use_memo(move || report_year(&state));
    let mut settings = use_signal(|| false);
    // Auxiliary pioneers are followed month by month (pioneers have a yearly goal). The month
    // starts at the reporting month, or the last month of a past service year.
    let mut aux_month = use_signal(|| None::<Ym>);
    let months: Vec<Ym> = service_year_months(year()).into_iter().filter(|m| *m <= reporting_month()).collect();
    let month = aux_month().filter(|m| months.contains(m)).or_else(|| months.last().copied());
    let goals = dir.goals(year());
    let aux = month.map(|m| dir.aux_goals_in_month(m)).unwrap_or_default();
    let month_options: Vec<SelectOption> = months.iter().rev().map(|m| SelectOption::new(format!("{}-{:02}", m.0, m.1), month_label(*m))).collect();
    let month_value = month.map(|m| format!("{}-{:02}", m.0, m.1)).unwrap_or_default();
    let of_type = |list: &[GoalProgress], t: PublisherType| -> Vec<GoalProgress> {
        list.iter().filter(|g| dir.person(g.person).is_some_and(|p| p.publisher_type == t)).cloned().collect()
    };
    // Pioneers (yearly), then the auxiliary pioneers of the chosen month. Empty ones are not shown.
    let pioneers: Vec<(String, Vec<GoalProgress>)> = [
        ("reports-regular-pioneers", PublisherType::RegularPioneer),
        ("reports-special-pioneers", PublisherType::SpecialPioneer),
        ("reports-missionaries", PublisherType::Missionary),
    ]
    .into_iter()
    .map(|(title, t)| (tr(title), of_type(&goals.iter().filter(|g| g.kind == Kind::Pioneer).cloned().collect::<Vec<_>>(), t)))
    .filter(|(_, l)| !l.is_empty())
    .collect();
    let auxiliaries: Vec<(String, Vec<GoalProgress>)> = month
        .map(|m| {
            vec![
                (tr!("reports-continuous-aux-in-month", month = month_label(m)), aux.iter().filter(|g| g.kind == Kind::ContinuousAuxiliary).cloned().collect::<Vec<_>>()),
                (tr!("reports-aux-in-month", month = month_label(m)), aux.iter().filter(|g| g.kind == Kind::AuxiliaryMonth).cloned().collect()),
            ]
        })
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, l)| !l.is_empty())
        .collect();
    let rows = move |list: Vec<GoalProgress>| {
        rsx! {
            Grid { cols: 2, gap: Gap::Lg,
                for g in list {
                    {
                        let (note, tone) = goal_note(&g);
                        let name = dir.person(g.person).map(|p| p.display_name(&prefs)).unwrap_or_default();
                        rsx! {
                            ProgressRow {
                                key: "{g.person}",
                                label: name,
                                detail: if g.exempt { hours_text(g.hours) } else { hours_of(g.hours, g.goal) },
                                // Infirm pioneers have no hour goal: shown as met.
                                value: if g.exempt { 1.0 } else { f64::from(g.hours) },
                                max: if g.exempt { 1.0 } else { f64::from(g.goal) },
                                marker: (g.kind == Kind::Pioneer && !g.exempt).then_some(f64::from(g.expected)),
                                note,
                                tone,
                            }
                        }
                    }
                }
            }
        }
    };
    rsx! {
        Cluster { justify: Justify::End,
            ActionButton { action: Action::Settings, label: tr("reports-goal-settings"), onclick: move |_| settings.set(true) }
        }
        if pioneers.is_empty() && auxiliaries.is_empty() && month.is_none() {
            EmptyState { icon: Icon::Privilege, title: tr("reports-no-goals") }
        }
        for (title, list) in pioneers {
            Card { key: "{title}", title: "{title}", icon: Icon::Privilege, actions: rsx! { Badge { tone: Tone::Neutral, "{list.len()}" } },
                {rows(list)}
            }
        }
        if !month_options.is_empty() {
            Field { label: tr("reports-aux-pioneers-in"), help: tr!("reports-aux-pioneers-in-help", full = AUX_GOAL, short = AUX_GOAL_SHORT),
                Select {
                    value: month_value,
                    options: month_options,
                    onchange: move |v: String| aux_month.set(crate::people::parse_month(&v)),
                }
            }
            if auxiliaries.is_empty() {
                Text { tone: TextTone::Muted, {tr("reports-no-aux-in-month")} }
            }
        }
        for (title, list) in auxiliaries {
            Card { key: "{title}", title: "{title}", icon: Icon::Privilege, actions: rsx! { Badge { tone: Tone::Neutral, "{list.len()}" } },
                {rows(list)}
            }
        }
        if settings() {
            GoalSettingsDialog { year: year(), onclose: move |_| settings.set(false) }
        }
    }
}

/// The goals of a service year: 30 or 15 hours per month for auxiliary pioneers, and the goal of
/// each kind of publisher. Changes apply at once.
#[component]
fn GoalSettingsDialog(year: i32, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let dir = state.directory();
    let months = service_year_months(year);
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr!("reports-goal-settings-title", year = service_year_label(year)),
            description: tr!("reports-goal-settings-description", full = AUX_GOAL, short = AUX_GOAL_SHORT),
            actions: rsx! { ActionButton { action: Action::Done, onclick: move |_| onclose.call(()) } },
            Stack { gap: Gap::Lg,
                Grid { cols: 2, gap: Gap::Sm,
                    for m in months {
                        {
                            let short = dir.aux_goal(m) == AUX_GOAL_SHORT;
                            rsx! {
                                Field { key: "{m.0}-{m.1}", label: month_label(m),
                                    Segmented {
                                        value: if short { "short" } else { "full" },
                                        options: vec![
                                            Segment { value: "full".into(), label: hours_text(AUX_GOAL), icon: None },
                                            Segment { value: "short".into(), label: hours_text(AUX_GOAL_SHORT), icon: None },
                                        ],
                                        onchange: move |v: String| state.update_directory(|d| d.set_aux_goal(m, v == "short")),
                                    }
                                }
                            }
                        }
                    }
                }
                ItemList {
                    items: vec![
                        ListEntry { icon: Icon::Privilege, title: tr("reports-goal-pioneers-title"), subtitle: tr("reports-per-service-year"), meta: hours_text(YEARLY_GOAL) },
                        ListEntry { icon: Icon::Clock, title: tr("reports-auxiliary-pioneers"), subtitle: tr("reports-per-month-as-set"), meta: tr!("reports-full-or-short-hours", full = AUX_GOAL, short = AUX_GOAL_SHORT) },
                        ListEntry { icon: Icon::Clock, title: tr("reports-credit-hours"), subtitle: tr("reports-credit-hours-note"), meta: tr!("reports-credit-max-per-month", max = CREDIT_MAX) },
                    ],
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The report form
// ---------------------------------------------------------------------------------------------

/// Enter or change one person's report for one month. Mount it with a key per person and month.
#[component]
pub(super) fn ReportDialog(person: u32, month: Ym, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let existing = dir.report(person, month).cloned();
    let planned = dir.is_aux(person, month);
    let mut draft = use_signal(|| {
        let mut d = existing.as_ref().map(ReportDraft::from_report).unwrap_or_default();
        d.auxiliary = planned;
        d
    });
    let mut errors = use_signal(Vec::<(&'static str, String)>::new);
    let Some(p) = dir.person(person).cloned() else { return rsx! {} };

    let d = draft();
    let err = move |f: &str| errors.read().iter().find(|(k, _)| *k == f).map(|(_, m)| m.clone());
    // What they report this month follows their type in that month (D-52), or the type saved
    // with the month's report.
    let ty = dir.type_for_month(&p, month);
    let can_aux = ty == PublisherType::BaptisedPublisher;
    let kind = Kind::of(ty, can_aux && d.auxiliary);
    let goal = match kind {
        Kind::AuxiliaryMonth | Kind::ContinuousAuxiliary => Some(dir.aux_goal(month)),
        _ => None,
    };
    let n = |s: &str| s.trim().parse::<u32>().unwrap_or(0);
    let total = n(&d.hours) + if kind.has_credit() { n(&d.credit) } else { 0 };
    let description = match (kind, goal) {
        (Kind::Pioneer, _) => tr!("reports-form-description-pioneer", publisher = ty.label(), goal = YEARLY_GOAL),
        (_, Some(g)) => tr!("reports-form-description-goal", kind = kind.label(), goal = g),
        _ => ty.label(),
    };
    let title = format!("{} · {}", p.display_name(&prefs), month_label(month));

    let save = move |_| {
        let d = draft();
        match state.update_directory(|dir| dir.save_report(person, month, &d)) {
            Ok(()) => {
                toaster.success(tr("reports-report-saved"));
                onclose.call(());
            }
            Err(e) => errors.set(e),
        }
    };

    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title,
            description,
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Save, onclick: save }
            },
            Stack {
                if can_aux {
                    Switch {
                        checked: d.auxiliary,
                        label: tr("reports-kind-auxiliary-month"),
                        description: tr!("reports-aux-goal-in-month", goal = dir.aux_goal(month), month = month_label(month)),
                        onchange: move |v| draft.write().auxiliary = v,
                    }
                }
                if kind.reports_hours() {
                    Grid { cols: 2,
                        Field { label: tr("common-hours"), required: true, error: err("hours"),
                            TextInput { kind: InputKind::Number, value: d.hours.clone(), invalid: err("hours").is_some(), oninput: move |v| draft.write().hours = v }
                        }
                        if kind.has_credit() {
                            Field { label: tr("reports-credit-hours"), error: err("credit"), help: tr!("reports-credit-help", max = CREDIT_MAX),
                                TextInput { kind: InputKind::Number, value: d.credit.clone(), invalid: err("credit").is_some(), oninput: move |v| draft.write().credit = v }
                            }
                        }
                    }
                    if let Some(g) = goal {
                        if total >= g {
                            Badge { tone: Tone::Success, icon: Icon::Check, {tr!("reports-total-goal-reached", total = total, goal = g)} }
                        } else {
                            Badge { tone: Tone::Warning, {tr!("reports-total-to-goal", total = total, left = g - total, goal = g)} }
                        }
                    } else {
                        Text { tone: TextTone::Small, {tr!("reports-total", total = total)} }
                    }
                } else {
                    Field { label: tr("reports-took-part-in-ministry"), required: true, error: err("took_part"),
                        Segmented {
                            value: d.took_part.clone(),
                            options: vec![
                                Segment { value: "yes".into(), label: tr("common-yes"), icon: Some(Icon::Check) },
                                Segment { value: "no".into(), label: tr("common-no"), icon: Some(Icon::Close) },
                            ],
                            onchange: move |v: String| draft.write().took_part = v,
                        }
                    }
                }
                Field { label: tr("common-bible-studies"), required: true, error: err("studies"),
                    TextInput { kind: InputKind::Count, value: d.studies.clone(), invalid: err("studies").is_some(), oninput: move |v| draft.write().studies = v }
                }
                Field { label: tr("common-notes"), error: err("notes"), help: tr("reports-notes-help"),
                    TextArea { value: d.notes.clone(), rows: 3, invalid: err("notes").is_some(), oninput: move |v| draft.write().notes = v }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Person page card and dashboard
// ---------------------------------------------------------------------------------------------

/// The reports of one person: last 6 months, goal, recent reports, and the report to enter now.
#[component]
pub(super) fn PersonReportsCard(person: u32) -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let dir = state.directory();
    let mut editing = use_signal(|| None::<Ym>);
    let mut show_all = use_signal(|| false);
    let Some(p) = dir.person(person).cloned() else { return rsx! {} };
    let now = reporting_month();
    let months: Vec<MonthMark> = (0..6)
        .map(|i| reports::shift(now, i - 5))
        .zip(dir.last_six(person))
        .map(|(m, done)| MonthMark { label: short_month(m), done })
        .collect();
    let (tone, label) = match dir.activity(&p) {
        Some(Activity::Active) => (Tone::Success, tr("common-activity-active")),
        Some(Activity::Irregular) => (Tone::Warning, tr("common-activity-irregular")),
        Some(Activity::Inactive) => (Tone::Error, tr("common-activity-inactive")),
        None => (Tone::Neutral, tr("reports-no-reports-yet")),
    };
    let goal = dir.goal_progress(person, service_year(now));
    // Every month from the first report (or the last 6 months) to the reporting month, newest
    // first. Each one opens the report form, also months without a report.
    let first = dir.reports.iter().filter(|r| r.person == person).map(|r| r.month).min().unwrap_or(reports::shift(now, -5)).min(now);
    let mut all_months: Vec<Ym> = Vec::new();
    let mut m = now;
    while m >= first {
        all_months.push(m);
        m = reports::shift(m, -1);
    }
    let total_months = all_months.len();
    let toggle_text = if show_all() { tr("reports-show-last-six") } else { tr!("reports-show-all-months", count = total_months) };
    let shown_months: Vec<Ym> = if show_all() { all_months } else { all_months.into_iter().take(6).collect() };
    let entries: Vec<ListEntry> = shown_months
        .iter()
        .map(|m| match dir.report(person, *m) {
            Some(r) => ListEntry {
                icon: if r.auxiliary { Icon::Privilege } else if r.participated() { Icon::Check } else { Icon::Close },
                title: month_label(*m),
                subtitle: summary(r),
                meta: if r.auxiliary { tr("reports-aux-pioneer-short") } else { String::new() },
            },
            None => {
                let (icon, status) = match dir.report_status(person, *m) {
                    ReportStatus::Late => (Icon::Error, ReportStatus::Late),
                    ReportStatus::Missing => (Icon::Warning, ReportStatus::Missing),
                    _ => (Icon::Clock, ReportStatus::NotYet),
                };
                ListEntry { icon, title: month_label(*m), subtitle: tr!("reports-status-tap-to-enter", status = status.label()), meta: String::new() }
            }
        })
        .collect();
    let mut planning = use_signal(|| false);
    let can_plan = p.publisher_type == PublisherType::BaptisedPublisher;
    let planned: Vec<String> = dir.planned_aux(person).into_iter().map(month_label).collect();
    let planned_text = if planned.is_empty() { tr("reports-no-aux-planned") } else { tr!("reports-aux-planned", months = planned.join(", ")) };
    rsx! {
        Card { title: tr("common-field-service-reports"), icon: Icon::Report, actions: rsx! { Badge { tone, "{label}" } },
            MonthStrip { months }
            if let Some(g) = goal {
                {
                    let (note, tone) = goal_note(&g);
                    rsx! {
                        ProgressRow {
                            label: service_year_text(service_year(now)),
                            detail: hours_of(g.hours, g.goal),
                            value: f64::from(g.hours),
                            max: f64::from(g.goal),
                            marker: (g.kind == Kind::Pioneer).then_some(f64::from(g.expected)),
                            note,
                            tone,
                        }
                    }
                }
            }
            ItemList {
                items: entries,
                on_select: move |i: usize| {
                    if let Some(m) = shown_months.get(i) {
                        editing.set(Some(*m));
                    }
                },
            }
            if total_months > 6 {
                TextLink { onclick: move |_| show_all.set(!show_all()), icon: Icon::ChevronDown, "{toggle_text}" }
            }
            if can_plan {
                Text { tone: TextTone::Small, "{planned_text}" }
            }
            Cluster { gap: Gap::Sm,
                if can_plan {
                    ActionButton { action: Action::Edit, variant: ButtonVariant::Secondary, label: tr("reports-auxiliary-pioneering"), onclick: move |_| planning.set(true) }
                }
                ActionButton { action: Action::View, label: tr("reports-all-reports"), variant: ButtonVariant::Ghost, onclick: move |_| { navigator.push(Route::ReportsPage {}); } }
            }
        }
        if let Some(month) = editing() {
            ReportDialog { key: "{person}-{month.0}-{month.1}", person, month, onclose: move |_| editing.set(None) }
        }
        if planning() {
            AuxPlanDialog { person, onclose: move |_| planning.set(false) }
        }
    }
}

/// Plan monthly auxiliary pioneering: the reporting month and the next 12 months.
/// Changes apply at once, like member changes on the group page.
#[component]
fn AuxPlanDialog(person: u32, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let name = dir.person(person).map(|p| p.display_name(&prefs)).unwrap_or_default();
    let months: Vec<Ym> = (0..13).map(|i| reports::shift(reporting_month(), i)).collect();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr!("reports-aux-plan-title", name = name.clone()),
            description: tr("reports-aux-plan-description"),
            actions: rsx! { ActionButton { action: Action::Done, onclick: move |_| onclose.call(()) } },
            Cluster { gap: Gap::Sm,
                for m in months {
                    ChipToggle {
                        key: "{m.0}-{m.1}",
                        label: tr!("reports-aux-plan-chip", month = tr!("dates-month-year", month = short_month(m), year = m.0.to_string()), goal = dir.aux_goal(m)),
                        selected: dir.is_aux(person, m),
                        onclick: move |_| {
                            let on = !state.directory().is_aux(person, m);
                            state.update_directory(|d| d.set_aux_plan(person, m, on));
                        },
                    }
                }
            }
        }
    }
}

/// Dashboard: reports of the reporting month.
pub(super) fn reports_widget_values(dir: &Directory) -> (String, String, String, bool) {
    let ym = reporting_month();
    let s = dir.month_summary(ym);
    let missing = s.expected.saturating_sub(s.received);
    let late = dir.reporters().iter().filter(|p| dir.report_status(p.id, ym) == ReportStatus::Late).count();
    (
        tr!("reports-widget-reports-for", month = theo_ui::month_name(ym.1)),
        format!("{} / {}", s.received, s.expected),
        if missing == 0 { tr("reports-all-in") } else if late > 0 { tr!("reports-late-count", count = late) } else { tr!("reports-missing-count", count = missing) },
        missing == 0,
    )
}

/// Dashboard: publishers and how many need attention.
pub(super) fn publishers_widget_values(dir: &Directory) -> (String, String) {
    let reporters = dir.reporters();
    let attention = reporters.iter().filter(|p| matches!(dir.activity(p), Some(Activity::Irregular | Activity::Inactive))).count();
    (reporters.len().to_string(), tr!("reports-irregular-or-inactive", count = attention))
}
