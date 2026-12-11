//! `/app` home: *For you* (personal widgets, everyone) first, then *Congregation* (widgets of
//! the pages the user may see). Widgets show more when they are made bigger.

use crate::assignments::AssignmentStyle as _;
use crate::people::{parse_date, today_iso, Activity, Directory, PublisherType};
use crate::reports::{month_label, reporting_month, service_year, service_year_label, Kind, ReportStatus, YEARLY_GOAL};
use crate::state::{use_app_state, AppState};
use crate::widgets;
use dioxus::prelude::*;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_i18n::tr;

/// Is the widget big (more than one cell)?
fn big(w: &WidgetLayout) -> bool {
    w.cols >= 2 || w.rows >= 2
}

/// The height left for content in a widget `rows` high, after `lines` lines of 24 px (for
/// example a line with a link at the top). Widgets show what fits, never a scrollbar.
fn body_px(rows: u8, lines: usize) -> f64 {
    // A grid row is 160 px plus a 16 px gap; the header (44 px) and the padding (24 px) are
    // not for content (measured: a one-row widget has 92 px).
    rows as f64 * 176.0 - 84.0 - lines as f64 * 24.0
}

/// How many rows of `row_px` fit.
fn capacity(rows: u8, row_px: f64, lines: usize) -> usize {
    ((body_px(rows, lines) / row_px).floor() as usize).max(1)
}

/// Rows of a compact list (`ItemList { compact }`).
const COMPACT_ROW: f64 = 34.0;

/// Everything when it fits; otherwise as many as fit above an "and N more" line (20 px).
fn fit_rows<T>(items: Vec<T>, rows: u8, row_px: f64, lines: usize) -> (Vec<T>, usize) {
    let total = items.len();
    let body = body_px(rows, lines);
    if total as f64 * row_px <= body {
        return (items, 0);
    }
    let keep = (((body - 20.0) / row_px).floor() as usize).max(1);
    (items.into_iter().take(keep).collect(), total - keep)
}

fn more(n: usize) -> Element {
    rsx! {
        if n > 0 {
            Text { tone: TextTone::Small, {tr!("common-and-more", count = n)} }
        }
    }
}

/// `/app` home: widgets that the user reorders and resizes.
#[component]
pub fn Dashboard() -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let mut editing = use_signal(|| false);
    let mut refresh = use_signal(|| 0u32);
    let name = state.account().map(|a| a.display_name).unwrap_or_default();
    let first = name.split_whitespace().next().unwrap_or("").to_string();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let can = move |page: &str| state.can_read(page);
    // Only the widgets this user may see, personal ones first.
    // Titles in the language in use (stored layouts only keep ids and sizes).
    let layout: Vec<WidgetLayout> = state
        .layout()
        .into_iter()
        .filter(|w| widgets::allowed(&w.id, can))
        .map(|mut w| {
            w.title = widgets::title(&w.id);
            w
        })
        .collect();
    let personal: Vec<WidgetLayout> = layout.iter().filter(|w| widgets::is_personal(&w.id)).cloned().collect();
    let congregation_widgets: Vec<WidgetLayout> = layout.iter().filter(|w| !widgets::is_personal(&w.id)).cloned().collect();
    // Widgets that were removed: they can be added back while customizing.
    let shown: Vec<String> = layout.iter().map(|w| w.id.clone()).collect();
    let hidden: Vec<&widgets::WidgetDef> = widgets::ALL.iter().filter(|d| widgets::allowed(d.id, can) && !shown.iter().any(|s| s == d.id)).collect();
    let any_congregation = widgets::ALL.iter().any(|d| !d.personal && widgets::allowed(d.id, can));
    let (p_now, c_now) = (personal.clone(), congregation_widgets.clone());
    // Hiding the list or snoozing the reminder changes what this device remembers: draw again.
    let _ = refresh();
    let backup_due = state.backup_due();
    let steps = first_steps(&state);
    let steps_done = steps.iter().filter(|s| s.done).count();
    let show_steps = !steps.is_empty() && steps_done < steps.len() && !state.first_steps_hidden() && !editing();
    let step_routes: Vec<crate::Route> = steps.iter().map(|s| s.route.clone()).collect();
    let step_entries: Vec<ListEntry> = steps
        .iter()
        .map(|s| ListEntry {
            icon: if s.done { Icon::Check } else { s.icon },
            title: s.label.clone(),
            subtitle: String::new(),
            meta: tr(if s.done { "reports-first-steps-done" } else { "reports-first-steps-todo" }),
        })
        .collect();
    let n_steps = steps.len();
    let own_in_dock = crate::nav::only_own_pages(&state);
    let own_territories = state.sees_own_territories();

    rsx! {
        Page {
            title: tr!("reports-welcome", name = first.clone()),
            subtitle: congregation.clone(),
            actions: rsx! {
                if editing() && !hidden.is_empty() {
                    MenuButton {
                        label: tr("reports-add-widget"),
                        icon: Icon::Plus,
                        items: hidden.iter().map(|d| MenuItem::new(d.id, widgets::title(d.id), d.icon).with_description(if d.personal { tr("reports-for-you") } else { tr("common-congregation") })).collect::<Vec<_>>(),
                        onselect: move |id: String| {
                            if let Some(d) = widgets::find(&id) {
                                let mut l = state.layout();
                                l.push(widgets::layout_of(d));
                                state.set_layout(l);
                            }
                        },
                    }
                }
                if editing() {
                    ActionButton { action: Action::ResetLayout, onclick: move |_| state.reset_layout() }
                }
                ActionButton {
                    action: if editing() { Action::Done } else { Action::Customize },
                    variant: if editing() { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                    // Only the cog until customizing.
                    compact: !editing(),
                    onclick: move |_| editing.set(!editing()),
                }
            },
            // Shortcuts to the user's own pages, pinned above the widgets; in the dock instead
            // for members who see only their own pages (D-103).
            if !editing() && !own_in_dock {
                Card {
                    // Two by two, also on phones.
                    Grid { cols: 2, compact: true, gap: Gap::Sm,
                        Button { icon: Icon::Footprints, full_width: true, onclick: move |_| { navigator.push(crate::Route::MyMinistryPage {}); }, {tr("common-my-ministry")} }
                        Button { icon: Icon::Assignment, full_width: true, onclick: move |_| { navigator.push(crate::Route::MyAssignmentsPage {}); }, {tr("common-my-assignments")} }
                        Button { icon: Icon::Absence, full_width: true, onclick: move |_| { navigator.push(crate::Route::MyAbsencesPage {}); }, {tr("people-my-absences")} }
                        if own_territories {
                            Button { icon: Icon::Map, full_width: true, onclick: move |_| { navigator.push(crate::Route::MyTerritoriesPage {}); }, {tr("reports-widget-my-territories")} }
                        }
                    }
                }
            }
            if !editing() {
                AnnouncementBoard {}
            }
            if editing() {
                Alert { tone: Tone::Info, {tr("reports-customize-help")} }
            }
            if backup_due && !editing() {
                Alert { tone: Tone::Warning, title: tr("reports-backup-title"),
                    Stack { gap: Gap::Sm,
                        {tr("reports-backup-due")}
                        Cluster {
                            ActionButton { action: Action::Export, label: tr("reports-backup-export"), onclick: move |_| { navigator.push(crate::Route::SettingsPage {}); } }
                            ActionButton { action: Action::Cancel, variant: ButtonVariant::Ghost, label: tr("reports-backup-later"), onclick: move |_| { state.snooze_backup(); refresh += 1; } }
                        }
                    }
                }
            }
            if show_steps {
                Card { title: tr("reports-first-steps-title"), icon: Icon::Check,
                    Stack { gap: Gap::Sm,
                        Text { tone: TextTone::Muted, {tr!("reports-first-steps-help", done = steps_done, total = n_steps)} }
                        ItemList { items: step_entries, on_select: move |i: usize| if let Some(r) = step_routes.get(i) { navigator.push(r.clone()); } }
                        Cluster {
                            ActionButton { action: Action::Cancel, variant: ButtonVariant::Ghost, label: tr("reports-first-steps-hide"), onclick: move |_| { state.hide_first_steps(); refresh += 1; } }
                        }
                    }
                }
            }
            if any_congregation {
                Heading { level: HeadingLevel::H2, {tr("reports-for-you")} }
            }
            theo_ui::Dashboard {
                widgets: personal,
                editing: editing(),
                on_change: move |l: Vec<WidgetLayout>| state.set_layout(l.into_iter().chain(c_now.clone()).collect()),
                render: move |w: WidgetLayout| widget(&w, &state),
            }
            if any_congregation && (!congregation_widgets.is_empty() || editing()) {
                Heading { level: HeadingLevel::H2, {tr("common-congregation")} }
                if congregation_widgets.is_empty() {
                    Text { tone: TextTone::Muted, {tr("reports-no-congregation-widgets")} }
                }
                theo_ui::Dashboard {
                    widgets: congregation_widgets,
                    editing: editing(),
                    on_change: move |l: Vec<WidgetLayout>| state.set_layout(p_now.clone().into_iter().chain(l).collect()),
                    render: move |w: WidgetLayout| widget(&w, &state),
                }
            }
            // Which build is running, also inside the app (not only in the account menu).
            VersionNote {}
        }
    }
}

/// "Your … appear here when your account is linked": `text` is the whole sentence.
/// One step of the first-steps list of a new congregation.
struct Step {
    label: String,
    icon: Icon,
    route: crate::Route,
    done: bool,
}

/// What an administrator sets up first, each done or not, read from the data. Empty for others
/// and in the demo.
fn first_steps(state: &AppState) -> Vec<Step> {
    if state.in_demo() || !state.really_admin() {
        return Vec::new();
    }
    let cloud = state.active_congregation().is_some_and(|c| matches!(c.mode, crate::state::StorageMode::Cloud { .. }));
    state.with_directory(|d| {
        let mut steps = vec![
            Step { label: tr("reports-first-steps-people"), icon: Icon::Users, route: crate::Route::UserList {}, done: d.people.len() > 1 },
            Step { label: tr("reports-first-steps-privileges"), icon: Icon::Privilege, route: crate::Route::PrivilegesPage {}, done: d.people.iter().any(|p| !p.privileges.is_empty()) },
            Step { label: tr("reports-first-steps-groups"), icon: Icon::Group, route: crate::Route::GroupList {}, done: !d.groups.is_empty() },
            Step { label: tr("reports-first-steps-meetings"), icon: Icon::Meetings, route: crate::Route::MidweekPage {}, done: !d.midweek_weeks.is_empty() || !d.weekend_weeks.is_empty() },
        ];
        if cloud {
            steps.push(Step { label: tr("reports-first-steps-invite"), icon: Icon::Permission, route: crate::Route::UserList {}, done: d.accounts().len() > 1 });
        } else {
            steps.push(Step { label: tr("reports-first-steps-backup"), icon: Icon::Download, route: crate::Route::SettingsPage {}, done: state.backup_made() });
        }
        steps
    })
}

fn not_linked(text: String) -> Element {
    rsx! { Text { tone: TextTone::Muted, "{text}" } }
}

/// "My assignments": what changed for me (until I mark it seen), then what is coming up.
#[component]
fn MyAssignments(cols: u8, rows: u8) -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let Some(me) = state.me() else { return not_linked(tr("reports-not-linked-assignments")) };
    let dir = state.directory();
    let today = today_iso();
    let large = cols >= 2;
    let when = |date: &str, time: &Option<String>| {
        let day = parse_date(date).map(|d| prefs.format_date(d)).unwrap_or_else(|| date.to_string());
        match time {
            Some(t) => format!("{day} · {}", prefs.format_hhmm(t)),
            None => day,
        }
    };
    // Notices of what is still to come: new and changed ones mark their row below; cancelled
    // ones (no longer in the list) are shown on top.
    let notices: Vec<&crate::assignments::Notice> = dir.my_notices(me).into_iter().filter(|n| n.date.as_str() >= today.as_str()).collect();
    let badge = |k: crate::assignments::NoticeKind| match k {
        crate::assignments::NoticeKind::New => Tag::new(k.label(), Tone::Info).with_icon(Icon::Sparkles),
        crate::assignments::NoticeKind::Changed => Tag::new(k.label(), Tone::Warning).with_icon(Icon::Edit),
        crate::assignments::NoticeKind::Cancelled => Tag::new(k.label(), Tone::Error).with_icon(Icon::Close),
    };
    let cancelled: Vec<AccentItem> = notices
        .iter()
        .filter(|n| n.kind == crate::assignments::NoticeKind::Cancelled)
        .map(|n| AccentItem { icon: n.what.icon(), accent: n.what.accent(), kind: n.what.label(), text: format!("{} · {}", when(&n.date, &n.time), n.detail), badge: Some(badge(n.kind)) })
        .collect();
    let row_px = if large { 66.0 } else { 54.0 };
    let all: Vec<AccentItem> = dir
        .my_assignments(me, &today)
        .into_iter()
        .map(|a| AccentItem {
            icon: a.kind.icon(),
            accent: a.kind.accent(),
            kind: a.kind.label(),
            text: format!("{} · {}", when(&a.date, &a.time), a.detail),
            badge: notices.iter().find(|n| n.what == a.kind && n.record == a.record && n.kind != crate::assignments::NoticeKind::Cancelled).map(|n| badge(n.kind)),
        })
        .collect();
    let (upcoming, hidden) = fit_rows(all, rows, row_px, 1 + cancelled.len() * 2);
    let changes = match notices.len() {
        0 => String::new(),
        n => tr!("reports-changes-for-you", count = n),
    };
    let has_notices = !notices.is_empty();
    rsx! {
        Stack { gap: Gap::Sm,
            Cluster { justify: if has_notices { Justify::Between } else { Justify::End },
                if has_notices {
                    Cluster { gap: Gap::Xs,
                        Badge { tone: Tone::Info, icon: Icon::Sparkles, "{changes}" }
                        ActionButton { action: Action::Done, variant: ButtonVariant::Ghost, label: tr("reports-got-it"), onclick: move |_| state.mark_notices_seen(me) }
                    }
                }
                TextLink { icon: Icon::ArrowRight, onclick: move |_| { navigator.push(crate::Route::MyAssignmentsPage {}); }, {tr("common-all")} }
            }
            if !cancelled.is_empty() {
                AccentList { items: cancelled, large }
            }
            if upcoming.is_empty() {
                Text { tone: TextTone::Muted, {tr("reports-nothing-coming-up-for-you")} }
            } else {
                AccentList { items: upcoming, large }
            }
            {more(hidden)}
        }
    }
}

/// "My field service reports": the report to send now and this month so far (links on top),
/// then the months before when it is taller.
#[component]
fn MyReports(cols: u8, rows: u8) -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let Some(me) = state.me() else { return not_linked(tr("reports-not-linked-reports")) };
    let dir = state.directory();
    let now = crate::ministry::this_month();
    let Some(_) = dir.my_kind(me, now) else {
        return rsx! { Text { tone: TextTone::Muted, {tr("reports-only-publishers-description")} } };
    };
    let _ = cols;
    let rm = reporting_month();
    let sent = dir.report(me, rm).cloned();
    let log = dir.month_log(me, now);
    let so_far = if log.days > 0 {
        let (month, time) = (theo_ui::month_name(now.1), crate::ministry::hm_long(log.minutes));
        if log.week_studies > 0 {
            tr!("reports-so-far-studies", month = month, time = time, studies = tr!("reports-studies-count", count = log.week_studies))
        } else {
            tr!("reports-so-far", month = month, time = time)
        }
    } else {
        tr!("reports-nothing-logged-in", month = theo_ui::month_name(now.1))
    };
    let earlier: Vec<ListEntry> = if rows >= 2 {
        (1..=12)
            .map(|i| crate::reports::shift(rm, -i))
            .filter_map(|m| dir.report(me, m).map(|r| (m, r)))
            .take(capacity(rows, COMPACT_ROW, 2))
            .map(|(m, r)| ListEntry { icon: Icon::Check, title: month_label(m), subtitle: super::ministry::report_text(r), meta: String::new() })
            .collect()
    } else {
        Vec::new()
    };
    let open = move |_| {
        navigator.push(crate::Route::MyMinistryPage {});
    };
    rsx! {
        Stack { gap: Gap::Sm,
            Cluster { justify: Justify::Between,
                match &sent {
                    Some(_) => rsx! { Badge { tone: Tone::Success, icon: Icon::Check, {tr!("reports-month-sent-short", month = theo_ui::month_name(rm.1))} } },
                    None => rsx! { Badge { tone: Tone::Warning, icon: Icon::Clock, {tr!("reports-month-not-sent-short", month = theo_ui::month_name(rm.1))} } },
                }
                TextLink { icon: Icon::ArrowRight, onclick: open, if sent.is_some() { {tr("reports-log-today")} } else { {tr("reports-send")} } }
            }
            Text { tone: TextTone::Small, "{so_far}" }
            if !earlier.is_empty() {
                ItemList { items: earlier, compact: true }
            }
        }
    }
}

/// "My goal": pioneers and auxiliary pioneers see their goal, anyone their personal goal. Small:
/// one bar; taller: this month as well, the personal goal, and month by month.
#[component]
fn MyGoal(cols: u8, rows: u8) -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let Some(me) = state.me() else { return not_linked(tr("reports-not-linked-goal")) };
    let dir = state.directory();
    let Some(p) = dir.person(me).cloned() else { return rsx! {} };
    let now = crate::ministry::this_month();
    let kind = dir.kind_for(&p, now);
    let log = dir.month_log(me, now);
    let done = log.hours() + log.credit_hours();
    let personal = dir.personal_goal(me);
    let tall = rows >= 2;
    let open = move |_| {
        navigator.push(crate::Route::MyMinistryPage {});
    };
    let bar = |label: String, have: u32, goal: u32| {
        rsx! {
            ProgressRow {
                label,
                detail: tr!("reports-hours-slash-goal", hours = have, goal = goal),
                value: have as f64,
                max: goal.max(1) as f64,
                note: if have >= goal { tr("reports-goal-reached") } else { tr!("reports-hours-to-go", hours = goal - have) },
                tone: if have >= goal { Tone::Success } else { Tone::Neutral },
            }
        }
    };
    let what = tr(match (kind, p.publisher_type) {
        (Kind::Pioneer, PublisherType::SpecialPioneer) => "common-type-special-pioneer",
        (Kind::Pioneer, PublisherType::Missionary) => "common-type-missionary",
        (Kind::Pioneer, _) => "common-type-regular-pioneer",
        (Kind::ContinuousAuxiliary, _) => "reports-continuous-auxiliary-short",
        (Kind::AuxiliaryMonth, _) => "common-auxiliary-pioneer",
        _ => "common-publisher",
    });
    let top = rsx! {
        Cluster { justify: Justify::Between,
            Text { tone: TextTone::Small, "{what}" }
            TextLink { icon: Icon::ArrowRight, onclick: open, {tr("reports-log")} }
        }
    };
    let month = theo_ui::month_name(now.1);
    match kind {
        Kind::Publisher => match personal {
            Some(g) => rsx! {
                Stack { gap: Gap::Sm, {top} {bar(tr!("reports-month-my-goal", month = month.clone()), done, g)} }
            },
            None => rsx! {
                Stack { gap: Gap::Sm,
                    Text { tone: TextTone::Muted, {tr("reports-not-pioneering")} }
                    TextLink { icon: Icon::ArrowRight, onclick: open, {tr("reports-set-personal-goal")} }
                }
            },
        },
        Kind::AuxiliaryMonth | Kind::ContinuousAuxiliary => {
            let goal = dir.aux_goal(now);
            rsx! {
                Stack { gap: Gap::Sm,
                    {top}
                    {bar(tr!("reports-month-goal", month = month.clone()), done, goal)}
                    if tall {
                        if let Some(g) = personal {
                            {bar(tr("reports-my-goal"), done, g)}
                        }
                    }
                }
            }
        }
        Kind::Pioneer => {
            let start = service_year(now);
            let progress = dir.goal_progress(me, start);
            let reported = progress.as_ref().map(|g| g.hours).unwrap_or(0);
            let hours = reported + if dir.report(me, now).is_none() { done } else { 0 };
            // Only the months they pioneer count (600 h a year: 50 per month), and an infirm
            // pioneer has no hour goal (D-52).
            let pioneering = |m: &(i32, u32)| dir.person(me).is_some_and(|p| Kind::of(p.type_in(*m), false) == Kind::Pioneer);
            let months_done = crate::reports::service_year_months(start).iter().filter(|m| **m <= now && pioneering(m)).count() as u32;
            let expected = YEARLY_GOAL * months_done / 12;
            let year_goal = progress.as_ref().map(|g| g.goal).unwrap_or(YEARLY_GOAL).max(1);
            let exempt = progress.as_ref().is_some_and(|g| g.exempt);
            let months: Vec<StatItem> = crate::reports::service_year_months(start)
                .into_iter()
                .filter(|m| *m <= now)
                .map(|m| {
                    let h = if m == now { done } else { dir.report(me, m).map(|r| r.total()).unwrap_or(0) };
                    StatItem::new(theo_ui::month_name(m.1), tr!("common-h-short", count = h)).with_tone(if h >= YEARLY_GOAL / 12 { Tone::Success } else { Tone::Neutral })
                })
                .collect();
            rsx! {
                Stack { gap: Gap::Sm,
                    {top}
                    ProgressRow {
                        label: tr!("reports-service-year-label", year = service_year_label(start)),
                        detail: if exempt { tr!("common-h-short", count = hours) } else { tr!("reports-hours-slash-goal", hours = hours, goal = year_goal) },
                        value: if exempt { 1.0 } else { hours as f64 },
                        max: if exempt { 1.0 } else { year_goal as f64 },
                        marker: (!exempt).then_some(expected as f64),
                        note: if exempt { tr("reports-goal-infirm") } else if hours >= expected { tr("reports-on-track") } else { tr!("reports-hours-behind", hours = expected - hours) },
                        tone: if exempt || hours >= expected { Tone::Success } else { Tone::Warning },
                    }
                    if tall {
                        {bar(tr!("reports-month-monthly-average", month = month.clone()), done, YEARLY_GOAL / 12)}
                        if rows >= 3 || cols >= 2 {
                            StatList { items: months, columns: if cols >= 2 { 2 } else { 1 } }
                        }
                    }
                }
            }
        }
    }
}

/// "Meetings for field service": the sent meetings of the next 7 days.
#[component]
fn ServiceMeetings(rows: u8) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let today = today_iso();
    let until = crate::events::add_days(&today, 7).unwrap_or_else(|| today.clone());
    let mut list: Vec<crate::service_meetings::MeetingVersion> = dir.service_meetings.iter().filter(|m| !m.removed).filter_map(|m| m.sent.clone()).filter(|v| v.date >= today && v.date <= until).collect();
    list.sort_by(|a, b| (&a.date, &a.time).cmp(&(&b.date, &b.time)));
    let items: Vec<ListEntry> = list
        .iter()
        .map(|v| ListEntry {
            icon: Icon::Group,
            title: format!("{} · {}", parse_date(&v.date).map(|d| prefs.format_date(d)).unwrap_or_default(), prefs.format_hhmm(&v.time)),
            subtitle: match v.conductor.and_then(|c| dir.person(c)) {
                Some(p) => format!("{} · {}", v.place, p.display_name(&prefs)),
                None => v.place.clone(),
            },
            meta: String::new(),
        })
        .collect();
    if items.is_empty() {
        return rsx! { Text { tone: TextTone::Muted, {tr("reports-no-service-meetings")} } };
    }
    let (items, hidden) = fit_rows(items, rows, COMPACT_ROW, 0);
    rsx! {
        ItemList { items, compact: true }
        {more(hidden)}
    }
}

/// The notice board on the home page (D-98): the newest announcements and a button to all of
/// them. Hidden when there are none, except for those who may add one.
#[component]
fn AnnouncementBoard() -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let today = today_iso();
    let editor = state.page_writable(super::announcements::PAGE);
    let list = dir.visible_announcements(&today, editor);
    if list.is_empty() && !editor {
        return rsx! {};
    }
    let total = list.len();
    let items: Vec<ListEntry> = list
        .iter()
        .take(3)
        .map(|a| ListEntry {
            icon: super::announcements::icon_of(a),
            title: a.title.clone(),
            subtitle: if a.released(&today) { a.description.clone().unwrap_or_default() } else { tr("meetings-announcement-not-public") },
            meta: super::announcements::period(&prefs, a),
        })
        .collect();
    let open = move |_| {
        navigator.push(crate::Route::AnnouncementsPage {});
    };
    rsx! {
        Card {
            title: tr("meetings-announcements"),
            icon: Icon::Megaphone,
            actions: rsx! {
                Button { size: ButtonSize::Sm, variant: ButtonVariant::Ghost, icon: Icon::ArrowRight, onclick: open,
                    if total > 3 { {tr!("meetings-announcements-see-all-count", count = total)} } else { {tr("meetings-announcements-see-all")} }
                }
            },
            if items.is_empty() {
                Text { tone: TextTone::Muted, {tr("meetings-announcements-none")} }
            } else {
                ItemList { items, on_select: move |_| { navigator.push(crate::Route::AnnouncementsPage {}); } }
            }
        }
    }
}

/// "Upcoming events": the events I may see, from today.
#[component]
fn Events(rows: u8) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let today = today_iso();
    let me = state.me();
    let mut list: Vec<&crate::events::Event> = dir.visible_events(me, state.i_am_admin()).into_iter().filter(|e| e.to >= today).collect();
    list.sort_by(|a, b| a.from.cmp(&b.from));
    let items: Vec<ListEntry> = list
        .iter()
        .map(|e| {
            let from = parse_date(&e.from).map(|d| prefs.format_date(d)).unwrap_or_default();
            let days = crate::territories::days_between(&today, &e.from).unwrap_or(0);
            ListEntry {
                icon: Icon::Calendar,
                title: e.title.clone(),
                subtitle: if e.from == e.to { from } else { format!("{from} – {}", parse_date(&e.to).map(|d| prefs.format_date(d)).unwrap_or_default()) },
                meta: match days {
                    d if d <= 0 => tr("reports-now"),
                    1 => tr("common-tomorrow"),
                    d if d < 14 => tr!("common-days-count", count = d),
                    d => tr!("reports-weeks-short", count = d / 7),
                },
            }
        })
        .collect();
    if items.is_empty() {
        return rsx! { Text { tone: TextTone::Muted, {tr("reports-no-upcoming-events")} } };
    }
    let (items, hidden) = fit_rows(items, rows, COMPACT_ROW, 0);
    rsx! {
        ItemList { items, compact: true }
        {more(hidden)}
    }
}

/// "Publishers": how many, and by kind when bigger.
fn publishers(dir: &Directory, w: &WidgetLayout) -> Element {
    let (value, delta) = super::reports::publishers_widget_values(dir);
    let tile = rsx! { StatTile { label: tr("common-publishers"), value, icon: Icon::Users, delta, trend: Trend::Flat } };
    if w.rows < 2 {
        return tile;
    }
    let people = dir.reporters();
    let now = crate::ministry::this_month();
    let count = |f: &dyn Fn(&&crate::people::Person) -> bool| people.iter().filter(|p| f(p)).count().to_string();
    let mut items = vec![
        StatItem::new(tr("common-elders"), count(&|p| p.appointment == Some(crate::people::Appointment::Elder))),
        StatItem::new(tr("common-ministerial-servants"), count(&|p| p.appointment == Some(crate::people::Appointment::MinisterialServant))),
        StatItem::new(tr("reports-regular-pioneers"), count(&|p| p.publisher_type == PublisherType::RegularPioneer)),
        StatItem::new(tr("reports-special-pioneers-and-missionaries"), count(&|p| matches!(p.publisher_type, PublisherType::SpecialPioneer | PublisherType::Missionary))),
        StatItem::new(tr("reports-continuous-aux-pioneers"), count(&|p| p.publisher_type == PublisherType::ContinuousAuxiliaryPioneer)),
        StatItem::new(tr!("reports-aux-pioneers-in-month", month = theo_ui::month_name(now.1)), count(&|p| p.publisher_type == PublisherType::BaptisedPublisher && dir.is_aux(p.id, now))),
        StatItem::new(tr("reports-unbaptised-publishers"), count(&|p| p.publisher_type == PublisherType::UnbaptisedPublisher)),
        StatItem::new(tr("common-activity-irregular"), count(&|p| dir.activity(p) == Some(Activity::Irregular))).with_tone(Tone::Warning),
        StatItem::new(tr("common-activity-inactive"), count(&|p| dir.activity(p) == Some(Activity::Inactive))).with_tone(Tone::Error),
    ];
    // Only what fits (two per line when wide).
    let per_line = if w.cols >= 2 { 2 } else { 1 };
    items.truncate(capacity(w.rows, 33.0, 3) * per_line);
    rsx! {
        Stack { gap: Gap::Sm,
            {tile}
            StatList { items, columns: if w.cols >= 2 { 2 } else { 1 } }
        }
    }
}

/// "Field service reports": received of the reporting month, and who is missing when bigger.
#[component]
fn ReportsWidget(cols: u8, rows: u8) -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let w = WidgetLayout::new("", "", Icon::Report, cols, rows);
    let (label, value, delta, done) = super::reports::reports_widget_values(&dir);
    let tile = rsx! { StatTile { label, value, icon: Icon::Footprints, delta, trend: if done { Trend::Up } else { Trend::Down } } };
    if !big(&w) {
        return tile;
    }
    let rm = reporting_month();
    let mut missing: Vec<(String, ReportStatus)> = dir.reporters().iter().map(|p| (p.display_name(&prefs), dir.report_status(p.id, rm))).filter(|(_, s)| *s != ReportStatus::Received).collect();
    missing.sort_by(|a, b| (a.1 != ReportStatus::Late, &a.0).cmp(&(b.1 != ReportStatus::Late, &b.0)));
    let n = missing.len();
    let per_line = if cols >= 2 { 2 } else { 1 };
    let shown = (capacity(rows, 33.0, 3).saturating_sub(0) * per_line).max(1);
    let items: Vec<StatItem> = missing
        .iter()
        .take(shown)
        .map(|(name, s)| match s {
            ReportStatus::Late => StatItem::new(name.clone(), ReportStatus::Late.label()).with_tone(Tone::Error),
            ReportStatus::Missing => StatItem::new(name.clone(), ReportStatus::Missing.label()).with_tone(Tone::Warning),
            _ => StatItem::new(name.clone(), ReportStatus::NotYet.label()),
        })
        .collect();
    rsx! {
        Stack { gap: Gap::Sm,
            {tile}
            Cluster { justify: Justify::Between,
                Text { tone: TextTone::Small, if n == 0 { {tr!("reports-everyone-reported", month = month_label(rm))} } else { {tr!("reports-missing-for", month = month_label(rm))} } }
                TextLink { icon: Icon::ArrowRight, onclick: move |_| { navigator.push(crate::Route::ReportsPage {}); }, {tr("reports-open")} }
            }
            if n > 0 {
                StatList { items, columns: if cols >= 2 { 2 } else { 1 } }
                {more(n.saturating_sub(shown))}
            }
        }
    }
}

/// "Territories": how many are assigned, and the late ones when bigger.
fn territories(dir: &Directory, prefs: &crate::prefs::Preferences, w: &WidgetLayout) -> Element {
    let (value, delta, ok) = super::territories::territories_widget_values(dir);
    let tile = rsx! { StatTile { label: tr("reports-territories-assigned"), value, icon: Icon::Map, delta, trend: if ok { Trend::Flat } else { Trend::Down } } };
    if !big(w) {
        return tile;
    }
    let today = today_iso();
    let mut late: Vec<&crate::territories::TerritoryAssignment> = dir.territory_assignments.iter().filter(|a| dir.is_late(a, &today)).collect();
    late.sort_by(|a, b| a.assigned.cmp(&b.assigned));
    let items: Vec<StatItem> = late
        .iter()
        .take(capacity(w.rows, 33.0, 3))
        .filter_map(|a| {
            let t = dir.territory(a.territory)?;
            let who = dir.person(a.person).map(|p| p.display_name(prefs)).unwrap_or_default();
            let days = crate::territories::days_between(&a.assigned, &today).unwrap_or(0);
            Some(StatItem::new(tr!("reports-territory-person", title = t.title.clone(), person = who), crate::territories::duration_label(days)).with_tone(Tone::Error))
        })
        .collect();
    let available = dir.territories.iter().filter(|t| dir.current_assignment(t.id).is_none()).count();
    rsx! {
        Stack { gap: Gap::Sm,
            {tile}
            Text { tone: TextTone::Small, {tr!("reports-territories-available-late", count = available)} }
            if items.is_empty() {
                Text { tone: TextTone::Small, {tr("common-none")} }
            } else {
                StatList { items }
            }
        }
    }
}

/// "Away this week": absences in the next 7 days.
fn away(dir: &Directory, prefs: &crate::prefs::Preferences, w: &WidgetLayout) -> Element {
    let today = today_iso();
    let until = crate::events::add_days(&today, 6).unwrap_or_else(|| today.clone());
    let mut list: Vec<&crate::absences::Absence> = dir.all_absences().filter(|a| a.from <= until && a.to >= today).collect();
    list.sort_by(|a, b| a.from.cmp(&b.from));
    if list.is_empty() {
        return rsx! { Text { tone: TextTone::Muted, {tr("reports-nobody-away")} } };
    }
    let day = |s: &str| parse_date(s).map(|d| prefs.format_date(d)).unwrap_or_default();
    let items: Vec<ListEntry> = list
        .iter()
        .map(|a| ListEntry {
            icon: Icon::Absence,
            title: match a.person.and_then(|p| dir.person(p)) {
                Some(p) => p.display_name(prefs),
                None => tr("reports-whole-congregation"),
            },
            subtitle: if a.from == a.to { day(&a.from) } else { format!("{} – {}", day(&a.from), day(&a.to)) },
            meta: String::new(),
        })
        .collect();
    let (items, hidden) = fit_rows(items, w.rows, COMPACT_ROW, 0);
    rsx! {
        ItemList { items, compact: true }
        {more(hidden)}
    }
}

/// "Midweek meeting": who has a part this week, as sent; my name stands out. *Show all* opens
/// the whole list (also for people who cannot open the meeting page).
#[component]
fn MidweekWidget(cols: u8, rows: u8) -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let mut all = use_signal(|| false);
    // The widget lists who does what; the times are in "Show all".
    let Some((title, lines)) = super::midweek::next_meeting_lines(&state, false) else {
        return rsx! { Text { tone: TextTone::Muted, {tr("reports-midweek-not-sent")} } };
    };
    let mine: Vec<String> = lines.iter().filter(|l| l.2).map(|l| l.0.clone()).collect();
    let every_line = super::midweek::next_meeting_lines(&state, true).map(|x| x.1).unwrap_or_default();
    let item = |l: &super::midweek::SentLine| {
        let it = StatItem::new(l.0.clone(), l.1.clone());
        if l.2 { it.with_tone(Tone::Info) } else { it }
    };
    // One column: part names and pairs of names are too long for two.
    let _ = cols;
    let per_line = 1;
    let fit = capacity(rows, 33.0, if mine.is_empty() { 1 } else { 2 }) * per_line;
    let shown: Vec<StatItem> = lines.iter().take(fit).map(item).collect();
    let hidden = lines.len().saturating_sub(shown.len());
    let every: Vec<StatItem> = every_line.iter().map(item).collect();
    let can_open = state.can_read("meetings/midweek");
    rsx! {
        Stack { gap: Gap::Sm,
            Cluster { justify: Justify::Between,
                Text { tone: TextTone::Small, "{title}" }
                TextLink { icon: Icon::ArrowRight, onclick: move |_| all.set(true), {tr("reports-show-all")} }
            }
            if !mine.is_empty() {
                Badge { tone: Tone::Info, icon: Icon::Sparkles, {tr!("reports-you-roles", roles = mine.join(", "))} }
            }
            if lines.is_empty() {
                Text { tone: TextTone::Muted, {tr("reports-no-meeting-this-week")} }
            } else {
                StatList { items: shown, columns: per_line as u8 }
                {more(hidden)}
            }
        }
        if all() {
            Dialog {
                open: true,
                onclose: move |_| all.set(false),
                title: tr("common-midweek-meeting"),
                description: title.clone(),
                actions: rsx! {
                    if can_open {
                        ActionButton { action: Action::View, label: tr("reports-open-meeting"), onclick: move |_| { navigator.push(crate::Route::MidweekPage {}); } }
                    }
                    ActionButton { action: Action::Done, onclick: move |_| all.set(false) }
                },
                StatList { items: every }
            }
        }
    }
}

/// Meeting attendance: the average per meeting (midweek and weekend together) of the last 6
/// months with a record, the latest highlighted. Bigger: the latest month per meeting too.
fn attendance(dir: &Directory, w: &WidgetLayout) -> Element {
    use crate::attendance::{show_average, Meeting};
    let now = crate::ministry::this_month();
    let months: Vec<_> = (0..6).rev().map(|i| dir.attendance(crate::reports::shift(now, -i))).filter(|a| !a.is_empty()).collect();
    let Some(last) = months.last() else {
        return rsx! { Text { tone: TextTone::Muted, {tr("reports-no-attendance")} } };
    };
    let caption = tr!(
        "reports-attendance-caption",
        month = month_label(last.month),
        midweek = show_average(last.stats(Meeting::Midweek).average()),
        weekend = show_average(last.stats(Meeting::Weekend).average())
    );
    let data: Vec<ChartPoint> = months
        .iter()
        .map(|a| ChartPoint::new(crate::reports::short_month(a.month), (a.stats(Meeting::Midweek) + a.stats(Meeting::Weekend)).average().map(f64::round).unwrap_or(0.0)))
        .collect();
    rsx! {
        Stack { gap: Gap::Sm,
            // The average of each month on its bar.
            BarChart { data, highlight_last: true, show_values: true }
            if w.rows >= 2 || w.cols >= 2 {
                Text { tone: TextTone::Small, "{caption}" }
            }
        }
    }
}

fn widget(w: &WidgetLayout, state: &AppState) -> Element {
    let p = state.preferences();
    let dir = state.directory();
    let (cols, rows) = (w.cols, w.rows);
    match w.id.as_str() {
        "next-meeting" => rsx! { MidweekWidget { cols, rows } },
        "assignments" => rsx! { MyAssignments { cols, rows } },
        "my-reports" => rsx! { MyReports { cols, rows } },
        "my-goal" => rsx! { MyGoal { cols, rows } },
        "timer" => match state.me() {
            Some(me) => rsx! { super::ministry::TimerCard { person: me, compact: rows < 2 } },
            None => rsx! { Text { tone: TextTone::Muted, {tr("reports-not-linked-title")} } },
        },
        "my-territories" => rsx! { super::territories::MyTerritoriesWidget { capacity: capacity(rows, COMPACT_ROW, 0) } },
        "service-meetings" => rsx! { ServiceMeetings { rows } },
        "events" => rsx! { Events { rows } },
        "publishers" => publishers(&dir, w),
        "reports" => rsx! { ReportsWidget { cols, rows } },
        "territories" => territories(&dir, &p, w),
        "away" => away(&dir, &p, w),
        "attendance" => attendance(&dir, w),
        "duties" => {
            let entries = super::departments::week_duties(state);
            if entries.is_empty() {
                return rsx! { Text { tone: TextTone::Muted, {tr("reports-no-duties-week")} } };
            }
            let (items, hidden) = fit_rows(entries, rows, COMPACT_ROW, 0);
            rsx! {
                ItemList { items, compact: true }
                {more(hidden)}
            }
        }
        _ => rsx! { Skeleton {} },
    }
}
