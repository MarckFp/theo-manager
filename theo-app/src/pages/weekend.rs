//! *Meetings › Weekend meeting*: the plan of each week: the chairman, the public talk (speaker,
//! talk number, hospitality for a visiting speaker), the Watchtower Study conductor and reader,
//! and the prayers; filling, sending, the month and statistics.
//! Rules: `docs/model/m04-weekend-meeting.md` (talks: `m06-public-talks.md`).

use crate::midweek::{meeting_date, monday_of, weekday_offset};
use crate::people::{parse_date, today_iso, Directory};
use crate::prefs::Preferences;
use crate::reports::{month_label, Ym};
use theo_core::scheduling::{Candidate, Fit};
use crate::service_meetings::SendStatus;
use crate::state::{use_app_state, AppState};
use theo_core::talks::{talks_text, Speaker};
use theo_core::weekend::{TalkDraft, WatchtowerRef, WeRole, WeekendWeek};
use dioxus::prelude::*;
use std::collections::BTreeSet;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

const PAGE: &str = "meetings/weekend";

/// Minutes from the start: opening song and prayer, the public talk (30), the middle song, the
/// Watchtower Study (60; 30 in the circuit overseer's visit, then his service talk of 30), and
/// the closing song and prayer.
const TALK_AT: u32 = 5;
const MIDDLE_SONG_AT: u32 = 35;
const STUDY_AT: u32 = 40;
const CO_SERVICE_TALK_AT: u32 = 70;
const CLOSING_AT: u32 = 100;
const END_AT: u32 = 105;

fn this_month() -> Ym {
    let (y, m, _) = crate::prefs::today();
    (y, m)
}

fn add_days(iso: &str, n: i64) -> String {
    crate::events::add_days(iso, n).unwrap_or_else(|| iso.to_string())
}

/// Days after Monday of the congregation's weekend meeting.
fn weekday(state: &AppState) -> i64 {
    state.active_congregation().map(|c| weekday_offset(&c.weekend.day)).unwrap_or(6)
}

/// The meeting's start, in minutes after midnight.
fn start_minutes(state: &AppState) -> u32 {
    state.active_congregation().and_then(|c| crate::midweek::minutes_of(&c.weekend.time)).unwrap_or(10 * 60)
}

/// The week of the next meeting (this week's, until its day has passed).
fn next_monday(weekday: i64) -> String {
    let today = today_iso();
    let m = monday_of(&today);
    if meeting_date(&m, weekday) < today { add_days(&m, 7) } else { m }
}

fn day_title(prefs: &Preferences, iso: &str) -> String {
    match parse_date(iso) {
        Some(d) => {
            let wd = (crate::prefs::days_from_ymd(d) + 3).rem_euclid(7) as usize;
            tr!("dates-weekday-date", weekday = theo_i18n::weekday_name(wd), date = prefs.format_date(d))
        }
        None => iso.to_string(),
    }
}

/// The Mondays of the meetings that fall in a month.
fn mondays_in(ym: Ym, weekday: i64) -> Vec<String> {
    let first = format!("{:04}-{:02}-01", ym.0, ym.1);
    let mut m = monday_of(&first);
    let mut out = Vec::new();
    for _ in 0..7 {
        let date = meeting_date(&m, weekday);
        if date.get(..7) == first.get(..7) {
            out.push(m.clone());
        } else if !out.is_empty() {
            break;
        }
        m = add_days(&m, 7);
    }
    out
}

fn name(dir: &Directory, prefs: &Preferences, id: u32) -> String {
    dir.person(id).map(|p| p.display_name(prefs)).unwrap_or_else(|| tr("common-unknown"))
}

fn status_tag(s: SendStatus) -> Option<Tag> {
    match s {
        SendStatus::Sent => Some(Tag::new(tr("meetings-status-sent"), Tone::Success).with_icon(Icon::Check)),
        SendStatus::NotSent => Some(Tag::new(tr("meetings-status-not-sent"), Tone::Warning).with_icon(Icon::Clock)),
        SendStatus::Changed => Some(Tag::new(tr("meetings-status-changed"), Tone::Warning).with_icon(Icon::Edit)),
        SendStatus::Removed => None,
    }
}

/// Who has a place: planners see the plan, the others what was sent.
fn person_at(dir: &Directory, w: &WeekendWeek, role: WeRole, planner: bool) -> Option<u32> {
    if planner {
        w.places_with(&dir.weekend_settings).into_iter().find(|(r, _)| *r == role).and_then(|(_, p)| p)
    } else {
        w.sent.as_ref().and_then(|s| s.places.iter().find(|(k, _)| k == role.key()).map(|(_, p)| *p))
    }
}

/// "Watchtower 02-2026 · study article 3".
fn watchtower_text(r: &WatchtowerRef) -> String {
    let issue = match (r.issue.get(..4), r.issue.get(4..6)) {
        (Some(y), Some(m)) => format!("{m}-{y}"),
        _ => r.issue.clone(),
    };
    tr!("meetings-weekend-wt-article", issue = issue, article = r.article)
}

/// The jw.org language of the congregation (for its study edition).
fn study_language(state: &AppState) -> &'static str {
    crate::workbook::jw_language(&state.active_congregation().map(|c| c.language).unwrap_or_default())
}

/// The title of a week's study article, from the study edition on this device.
fn study_title(state: &AppState, r: &WatchtowerRef) -> Option<String> {
    state.study_edition(&r.issue, study_language(state))?.articles.into_iter().find(|a| a.article == r.article).map(|a| a.title)
}

/// Downloads the study edition that holds the week of `monday` (trying the issues that may hold
/// it) and keeps it on this device; planners plan from it (see [`save_study`]).
async fn pull_study(mut state: AppState, monday: String, planner: bool, lang: &'static str, weekday: i64, only_week: bool) -> Result<usize, crate::workbook::DownloadError> {
    let mut last = None;
    for issue in theo_core::watchtower::study_issues_for(&monday) {
        match crate::workbook::download_study(&issue, lang).await {
            Ok(edition) => {
                if edition.week(&monday).is_some() {
                    return Ok(save_study(&mut state, &edition, planner, &monday, weekday, only_week));
                }
                state.store_study_edition(&edition);
            }
            Err(e) => {
                if e.epub_url.is_some() {
                    return Err(e);
                }
                last = Some(e);
            }
        }
    }
    Err(last.unwrap_or(crate::workbook::DownloadError { message: tr("meetings-weekend-study-not-available"), epub_url: None }))
}

/// Keeps a study edition on this device. Planners refresh the week of `monday` from it (the
/// assignments stay) and, unless `only_week`, fill the empty songs and articles of its other
/// weeks. Returns the weeks changed.
fn save_study(state: &mut AppState, edition: &theo_core::watchtower::StudyEdition, planner: bool, monday: &str, weekday: i64, only_week: bool) -> usize {
    state.store_study_edition(edition);
    if !planner {
        return 0;
    }
    state.update_directory(|d| {
        let others = if only_week { 0 } else { d.import_study_edition(edition, weekday, true) };
        others.max(usize::from(d.refresh_study_week(edition, monday, weekday)))
    })
}

/// `/app/meetings/weekend`
#[component]
pub fn WeekendPage() -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    if !state.can_read(PAGE) {
        return rsx! {
            Page { title: tr("common-weekend-meeting"),
                EmptyState { icon: Icon::Lock, title: tr("meetings-no-access"), description: tr("meetings-no-access-help") }
            }
        };
    }
    let planner = state.can_write(PAGE);
    let prefs = state.preferences();
    let dir = state.directory();
    let wd = weekday(&state);
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let mut tab = use_signal(|| "week".to_string());
    let mut chosen_monday = use_signal(|| None::<String>);
    let mut chosen_month = use_signal(|| None::<Ym>);
    let mut confirm_send = use_signal(|| false);
    let mut settings = use_signal(|| false);
    let mut exporting = use_signal(|| false);
    let monday = chosen_monday().unwrap_or_else(|| next_monday(wd));
    let month = chosen_month().unwrap_or_else(this_month);
    let t = tab();
    let lang = study_language(&state);
    // The study edition (songs and article of the study) is never downloaded by itself: the week
    // shows how to get it when it needs it (a planner's week without its article, or an article
    // whose title is not on this device, for example on another device of a Cloud congregation).
    let mut downloading = use_signal(|| false);
    let mut refreshing = use_signal(|| None::<String>);
    let mut failure = use_signal(|| None::<(String, String)>);
    let week = dir.weekend_week(&monday).cloned();
    let has_plan = week.is_some();
    let has_article = week.as_ref().is_some_and(|w| w.watchtower.is_some() || w.no_meeting);
    let missing_text = week.as_ref().is_some_and(|w| !w.no_meeting && w.watchtower.as_ref().is_some_and(|r| study_title(&state, r).is_none()) && (planner || w.sent.is_some()));
    let only_week = refreshing().as_deref() == Some(monday.as_str());
    let show_source = t == "week" && (only_week || (planner && !has_article) || missing_text);
    let obtain = {
        let monday = monday.clone();
        move |only_week: bool| {
            let monday = monday.clone();
            downloading.set(true);
            spawn(async move {
                match pull_study(state, monday.clone(), planner, lang, wd, only_week).await {
                    Ok(n) => {
                        refreshing.set(None);
                        failure.set(None);
                        toaster.success(if planner { tr!("meetings-weekend-study-updated", count = n) } else { tr("meetings-weekend-study-on-device") });
                    }
                    Err(e) => {
                        if crate::platform::IS_WEB || e.epub_url.is_none() {
                            toaster.error(e.message.clone());
                        }
                        failure.set(Some((monday.clone(), e.message)));
                        if only_week {
                            refreshing.set(Some(monday.clone()));
                        }
                    }
                }
                downloading.set(false);
            });
        }
    };
    let refresh_now = {
        let monday = monday.clone();
        let mut obtain = obtain.clone();
        move |_| {
            if crate::platform::IS_WEB {
                refreshing.set(Some(monday.clone()));
            } else {
                obtain(true);
            }
        }
    };
    let on_file = {
        let monday = monday.clone();
        move |(file, bytes): (String, Vec<u8>)| {
            let (issue, l) = theo_core::watchtower::issue_from_file_name(&file)
                .unwrap_or_else(|| (theo_core::watchtower::study_issues_for(&monday).first().cloned().unwrap_or_default(), lang.to_string()));
            match theo_core::watchtower::read_study_epub(&bytes, &issue, &l) {
                Ok(edition) => {
                    let has = edition.week(&monday).is_some();
                    let n = save_study(&mut state, &edition, planner, &monday, wd, only_week);
                    if !has {
                        toaster.show(Tone::Warning, tr("meetings-weekend-study-file-other-weeks"));
                    } else {
                        toaster.success(if planner { tr!("meetings-weekend-study-updated", count = n) } else { tr("meetings-weekend-study-on-device") });
                        refreshing.set(None);
                        failure.set(None);
                    }
                }
                Err(e) => toaster.error(e),
            }
        }
    };
    let source_help = {
        let reason = failure().filter(|(m, _)| *m == monday).map(|(_, r)| r);
        let base = tr(if only_week { "meetings-weekend-source-refresh-help" } else if missing_text { "meetings-weekend-source-missing-help" } else { "meetings-weekend-source-help" });
        match reason {
            Some(r) => format!("{r} {base}"),
            None => base,
        }
    };
    let source_links: Vec<String> = theo_core::watchtower::study_issues_for(&monday).iter().map(|i| theo_core::watchtower::links_url(i, lang)).collect();

    let scope: Vec<String> = if t == "month" { mondays_in(month, wd) } else { vec![monday.clone()] };
    let unsent = dir.unsent_weekend(&scope, wd);
    let scope_send = scope.clone();
    let scope_fill = scope.clone();
    let on_fill = move |id: String| {
        let weeks = scope_fill.clone();
        match id.as_str() {
            "fill" => {
                let (filled, left) = state.update_directory(|d| {
                    for m in &weeks {
                        d.add_weekend_week(m, wd);
                    }
                    d.autofill_weekend(&weeks, wd)
                });
                if left > 0 {
                    toaster.show(Tone::Warning, tr!("meetings-fill-partial", filled = filled, left = left));
                } else if filled == 0 {
                    toaster.success(tr("meetings-fill-nothing"));
                } else {
                    toaster.success(tr!("meetings-fill-done", filled = filled));
                }
            }
            "clear" => {
                state.update_directory(|d| d.clear_weekend(&weeks));
                toaster.success(tr("meetings-cleared"));
            }
            _ => {}
        }
    };
    let actions = rsx! {
        ActionButton { action: Action::Export, variant: ButtonVariant::Secondary, onclick: move |_| exporting.set(true) }
        if planner {
            ActionButton { action: Action::Settings, variant: ButtonVariant::Secondary, label: tr("common-settings"), onclick: move |_| settings.set(true) }
            if t == "week" && has_plan {
                ActionButton {
                    action: Action::Regenerate,
                    variant: ButtonVariant::Secondary,
                    label: tr(if downloading() { "meetings-weekend-study-getting" } else { "meetings-weekend-study-refresh" }),
                    loading: downloading(),
                    disabled: downloading(),
                    onclick: refresh_now,
                }
            }
            MenuButton {
                label: tr("meetings-autofill"),
                icon: Icon::Magic,
                items: vec![
                    MenuItem::new("fill", tr(if t == "month" { "meetings-fill-month" } else { "meetings-fill-week" }), Icon::Magic).with_description(tr("meetings-weekend-fill-help")),
                    MenuItem::new("clear", tr(if t == "month" { "meetings-clear-month" } else { "meetings-clear-week" }), Icon::Trash).with_description(tr("meetings-weekend-clear-help")),
                ],
                onselect: on_fill,
            }
            ActionButton {
                action: Action::Send,
                label: if unsent.is_empty() { tr("meetings-send") } else { tr!("meetings-send-count", count = unsent.len()) },
                disabled: unsent.is_empty(),
                onclick: move |_| confirm_send.set(true),
            }
        }
    };
    let export_first = if t == "month" { month } else { meeting_date(&monday, wd).get(..7).and_then(|m| Some((m.get(..4)?.parse().ok()?, m.get(5..7)?.parse().ok()?))).unwrap_or_else(this_month) };
    rsx! {
        Page {
            title: tr("common-weekend-meeting"),
            subtitle: tr!("meetings-weekend-subtitle", congregation = congregation),
            actions,
            StickyBar {
                Segmented {
                    value: t.clone(),
                    options: vec![
                        Segment { value: "week".into(), label: tr("common-week"), icon: Some(Icon::Calendar) },
                        Segment { value: "month".into(), label: tr("common-month"), icon: Some(Icon::Report) },
                        Segment { value: "statistics".into(), label: tr("meetings-statistics"), icon: Some(Icon::Chart) },
                    ],
                    onchange: move |v: String| tab.set(v),
                }
                if t == "week" {
                    StepPicker {
                        label: day_title(&prefs, &meeting_date(&monday, wd)),
                        on_prev: { let m = monday.clone(); move |_| chosen_monday.set(Some(add_days(&m, -7))) },
                        on_next: { let m = monday.clone(); move |_| chosen_monday.set(Some(add_days(&m, 7))) },
                        on_today: (monday != next_monday(wd)).then_some(EventHandler::new(move |_| chosen_monday.set(None))),
                    }
                } else if t == "month" {
                    MonthPicker { value: month, min: crate::reports::shift(this_month(), -24), max: crate::reports::shift(this_month(), 6), today: this_month(), full_width: true, onchange: move |m| chosen_month.set(Some(m)) }
                }
            }
            if show_source {
                super::source_needed::SourceNeeded {
                    title: tr(if only_week { "meetings-weekend-source-refresh-title" } else { "meetings-weekend-source-title" }),
                    help: source_help,
                    links: source_links,
                    lang: lang.to_string(),
                    obtaining: downloading(),
                    on_obtain: { let mut obtain = obtain.clone(); move |_| obtain(only_week) },
                    on_file,
                    onclose: only_week.then_some(EventHandler::new(move |_| refreshing.set(None))),
                }
            }
            match t.as_str() {
                "statistics" => rsx! { StatisticsTab {} },
                "month" => rsx! { MonthTab { month, planner, on_open: move |m: String| { chosen_monday.set(Some(m)); tab.set("week".into()); } } },
                _ => rsx! { WeekTab { monday: monday.clone(), planner } },
            }
        }
        ConfirmDialog {
            open: confirm_send(),
            title: if t == "month" { tr!("meetings-send-month-title", month = month_label(month)) } else { tr("meetings-send-week-title") },
            message: tr("meetings-weekend-send-message"),
            confirm: Action::Send,
            oncancel: move |_| confirm_send.set(false),
            onconfirm: move |_| {
                let n = state.update_directory(|d| d.send_weekend(&scope_send, wd));
                confirm_send.set(false);
                toaster.success(tr!("meetings-weeks-sent", count = n));
            },
        }
        if settings() {
            SettingsDialog { onclose: move |_| settings.set(false) }
        }
        if exporting() {
            ExportDialog { first: export_first, planner, onclose: move |_| exporting.set(false) }
        }
    }
}

#[component]
fn SettingsDialog(onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let s = dir.weekend_settings.clone();
    // People who may conduct the study: one of them can be the main conductor.
    let conductors: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("meetings-weekend-no-main-conductor")))
        .chain(
            dir.people
                .iter()
                .filter(|p| p.moved_away.is_none() && p.privileges.contains(&theo_core::privileges::Privilege::WatchtowerConductor))
                .map(|p| SelectOption::new(p.id.to_string(), p.display_name(&prefs))),
        )
        .collect();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("meetings-weekend-settings-title"),
            actions: rsx! { ActionButton { action: Action::Done, onclick: move |_| onclose.call(()) } },
            Stack {
                Switch {
                    checked: s.chairman_prays,
                    label: tr("meetings-weekend-chairman-prays"),
                    description: tr("meetings-weekend-chairman-prays-help"),
                    onchange: move |v: bool| state.update_directory(|d| d.weekend_settings.chairman_prays = v),
                }
                Field { label: tr("meetings-weekend-main-conductor"), help: tr("meetings-weekend-main-conductor-help"),
                    Select {
                        value: s.main_conductor.map(|p| p.to_string()).unwrap_or_default(),
                        options: conductors,
                        onchange: move |v: String| state.update_directory(|d| d.set_main_conductor(v.parse().ok())),
                    }
                }
                Switch {
                    checked: s.interpreter,
                    label: tr("meetings-weekend-bilingual"),
                    description: tr("meetings-weekend-bilingual-help"),
                    onchange: move |v: bool| state.update_directory(|d| d.weekend_settings.interpreter = v),
                }
                Switch {
                    checked: s.hospitality,
                    label: tr("meetings-weekend-hospitality-setting"),
                    description: tr("meetings-weekend-hospitality-setting-help"),
                    onchange: move |v: bool| state.update_directory(|d| d.weekend_settings.hospitality = v),
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Week
// ---------------------------------------------------------------------------------------------

fn slot(dir: &Directory, prefs: &Preferences, w: &WeekendWeek, role: WeRole, label: String, planner: bool, date: &str) -> SlotView {
    let person = person_at(dir, w, role, planner);
    let away = person.is_some_and(|p| dir.is_away(p, date));
    SlotView { label, person: person.map(|p| name(dir, prefs, p)), warning: (planner && away).then(|| tr("meetings-away-that-day")) }
}

#[component]
fn WeekTab(monday: String, planner: bool) -> Element {
    let mut state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let wd = weekday(&state);
    let date = meeting_date(&monday, wd);
    let mut choosing = use_signal(|| None::<WeRole>);
    let mut editing_talk = use_signal(|| false);
    let mut editing_header = use_signal(|| false);
    let Some(w) = dir.weekend_week(&monday).cloned() else {
        return rsx! {
            EmptyState {
                icon: Icon::Talk,
                title: tr("meetings-no-plan"),
                description: tr(if planner { "meetings-weekend-no-plan-help-planner" } else { "meetings-no-plan-help" }),
            }
            if planner {
                Cluster { justify: Justify::Center,
                    ActionButton { action: Action::Add, variant: ButtonVariant::Secondary, label: tr("meetings-weekend-plan-week"), onclick: { let m = monday.clone(); move |_| { state.update_directory(|d| d.add_weekend_week(&m, wd)); } } }
                }
            }
        };
    };
    if !planner && w.sent.is_none() {
        return rsx! { EmptyState { icon: Icon::Clock, title: tr("meetings-not-sent-yet"), description: tr("meetings-not-sent-yet-help") } };
    }
    let settings = dir.weekend_settings.clone();
    let places = w.places_with(&settings);
    let has = |role: WeRole| places.iter().any(|(r, _)| *r == role);
    let status = dir.weekend_status(&w, wd);
    let (filled, total) = w.filled(&settings);
    // Events in the week (M-12, decision E1).
    let sunday = add_days(&monday, 6);
    let events: Vec<crate::events::Event> = dir.visible_events(state.me(), state.i_am_admin()).into_iter().filter(|e| e.from <= sunday && e.to >= monday && e.kind != crate::events::EventKind::Custom).cloned().collect();
    let start = start_minutes(&state);
    let at = |m: u32| prefs.format_hhmm(&crate::midweek::hhmm(start + m));
    let song_title = |n: Option<u16>| n.map(|n| tr!("common-song-number", number = n)).unwrap_or_else(|| tr("common-song"));
    let mut tags = Vec::new();
    if planner {
        if let Some(t) = status_tag(status) {
            tags.push(t);
        }
        tags.push(Tag::new(tr!("meetings-places-filled", filled = filled, places = total), if filled == total { Tone::Success } else { Tone::Neutral }).with_icon(Icon::Users));
    }
    // The public talk: number, speaker (and congregation), warnings for the planners.
    let talk_line = dir.weekend_talk_line(&w, &prefs);
    let warnings: Vec<String> = match (planner, w.talk) {
        (true, Some(n)) if !w.co_visit => dir.talk_warnings(&monday, w.speaker, n, &prefs),
        _ => Vec::new(),
    };
    let visiting = matches!(w.speaker, Some(Speaker::Visiting(_)));
    let hospitality = dir.weekend_settings.hospitality;
    let local_prays = w.speaker_says_prayer();
    let can_pray = w.speaker.is_some() && !w.co_visit;
    let study = w.watchtower.as_ref().map(|r| match study_title(&state, r) {
        Some(title) => format!("{} · {title}", watchtower_text(r)),
        None => watchtower_text(r),
    });
    let study_minutes = if w.co_visit { 30 } else { 60 };
    let m = monday.clone();
    let m2 = monday.clone();
    let open_role = move |role: WeRole| if planner { Some(EventHandler::new(move |_: usize| choosing.set(Some(role)))) } else { None };
    rsx! {
        for e in events.iter() {
            Alert {
                key: "{e.id}",
                tone: if matches!(e.kind, crate::events::EventKind::RegionalConvention | crate::events::EventKind::CircuitAssembly) { Tone::Warning } else { Tone::Info },
                title: "{e.title}",
                if matches!(e.kind, crate::events::EventKind::RegionalConvention | crate::events::EventKind::CircuitAssembly) {
                    {tr("meetings-weekend-event-no-meeting")}
                } else if e.kind == crate::events::EventKind::CircuitOverseerVisit {
                    {tr("meetings-weekend-event-co-visit")}
                } else {
                    {tr("meetings-event-in-week")}
                }
            }
        }
        Card {
            Stack { gap: Gap::Sm,
                Cluster { justify: Justify::Between,
                    Stack { gap: Gap::Xs,
                        Heading { level: HeadingLevel::H3, "{day_title(&prefs, &date)} · {at(0)} – {at(END_AT)}" }
                        Text { tone: TextTone::Muted,
                            match &study {
                                Some(r) => rsx! { "{r}" },
                                None => rsx! { {tr("meetings-weekend-wt-not-set")} },
                            }
                            if w.songs.iter().any(Option::is_some) {
                                {tr!("meetings-songs-list", songs = w.songs.iter().flatten().map(|n| n.to_string()).collect::<Vec<_>>().join(", "))}
                            }
                        }
                        if let Some(n) = &w.note {
                            Text { tone: TextTone::Small, "{n}" }
                        }
                    }
                    if planner {
                        ActionButton { action: Action::Edit, variant: ButtonVariant::Ghost, label: tr("meetings-weekend-songs-and-study"), onclick: move |_| editing_header.set(true) }
                    }
                }
                Cluster { gap: Gap::Sm,
                    for (i, t) in tags.iter().enumerate() {
                        Badge { key: "{i}", tone: t.tone, icon: t.icon.unwrap_or(Icon::Info), "{t.label}" }
                    }
                }
                if planner {
                    Grid { cols: 2,
                        Switch {
                            checked: w.no_meeting,
                            label: tr("meetings-no-meeting-week"),
                            description: tr("meetings-no-meeting-week-help"),
                            onchange: { let m = m.clone(); let co = w.co_visit; move |v: bool| state.update_directory(|d| d.set_weekend_flags(&m, v, co)) },
                        }
                        Switch {
                            checked: w.co_visit,
                            label: tr("meetings-weekend-co-visit"),
                            description: tr("meetings-weekend-co-visit-help"),
                            onchange: { let m = m.clone(); let none = w.no_meeting; move |v: bool| state.update_directory(|d| d.set_weekend_flags(&m, none, v)) },
                        }
                    }
                }
            }
        }
        if w.no_meeting {
            EmptyState { icon: Icon::Calendar, title: tr("meetings-no-meeting-week"), description: tr("meetings-nothing-to-assign") }
        } else {
            MeetingSection { title: tr("meetings-opening"), subtitle: format!("{} – {}", at(0), at(TALK_AT)), icon: Icon::Song,
                AssignmentRow {
                    number: "",
                    icon: Icon::User,
                    title: tr("common-chairman"),
                    minutes: at(0),
                    detail: if settings.chairman_prays { tr("meetings-weekend-chairman-prays-short") } else { String::new() },
                    slots: vec![slot(&dir, &prefs, &w, WeRole::Chairman, tr("common-chairman"), planner, &date)],
                    on_slot: open_role(WeRole::Chairman),
                }
                AssignmentRow { number: "", icon: Icon::Song, title: song_title(w.songs[0]), minutes: at(0), slots: Vec::new() }
                if has(WeRole::OpeningPrayer) {
                    AssignmentRow {
                        number: "",
                        icon: Icon::User,
                        title: tr("meetings-opening-prayer"),
                        minutes: at(0),
                        slots: vec![slot(&dir, &prefs, &w, WeRole::OpeningPrayer, tr("common-prayer"), planner, &date)],
                        on_slot: open_role(WeRole::OpeningPrayer),
                    }
                }
            }
            MeetingSection { title: tr("common-public-talk"), subtitle: format!("{} – {}", at(TALK_AT), at(MIDDLE_SONG_AT)), icon: Icon::PublicTalk, tone: SectionTone::Teal,
                actions: if planner && !w.co_visit {
                    Some(rsx! { ActionButton { action: Action::Edit, variant: ButtonVariant::Ghost, label: tr("meetings-weekend-edit-talk"), onclick: move |_| editing_talk.set(true) } })
                } else {
                    None
                },
                if w.co_visit {
                    AssignmentRow { number: "", icon: Icon::PublicTalk, title: tr("meetings-weekend-co-talk"), minutes: tr!("meetings-time-minutes", time = at(TALK_AT), minutes = 30), detail: tr("meetings-circuit-overseer"), slots: Vec::new() }
                } else {
                    AssignmentRow {
                        number: "",
                        icon: Icon::PublicTalk,
                        title: talk_line.clone(),
                        minutes: tr!("meetings-time-minutes", time = at(TALK_AT), minutes = 30),
                        detail: if local_prays { tr("meetings-weekend-speaker-prays-short") } else { String::new() },
                        slots: if visiting && hospitality {
                            vec![slot(&dir, &prefs, &w, WeRole::Host, tr("meetings-weekend-hospitality"), planner, &date)]
                        } else {
                            Vec::new()
                        },
                        on_slot: if visiting && hospitality { open_role(WeRole::Host) } else { None },
                        on_edit: if planner { Some(EventHandler::new(move |_| editing_talk.set(true))) } else { None },
                    }
                    for (i, text) in warnings.iter().enumerate() {
                        Alert { key: "{i}", tone: Tone::Warning, "{text}" }
                    }
                    // Whether the speaker stays and says the closing prayer: asked each time.
                    if planner && can_pray {
                        Switch {
                            checked: w.speaker_prays,
                            label: tr("meetings-weekend-speaker-prays-week"),
                            description: tr("meetings-weekend-speaker-prays-week-help"),
                            onchange: { let m = m.clone(); move |v: bool| state.update_directory(|d| d.set_weekend_speaker_prays(&m, v)) },
                        }
                    }
                }
                if has(WeRole::Interpreter) {
                    AssignmentRow {
                        number: "",
                        icon: Icon::Language,
                        title: tr("meetings-weekend-interpreter"),
                        minutes: at(TALK_AT),
                        slots: vec![slot(&dir, &prefs, &w, WeRole::Interpreter, tr("meetings-weekend-interpreter"), planner, &date)],
                        on_slot: open_role(WeRole::Interpreter),
                    }
                }
                AssignmentRow { number: "", icon: Icon::Song, title: song_title(w.songs[1]), minutes: at(MIDDLE_SONG_AT), slots: Vec::new() }
            }
            MeetingSection {
                title: tr("meetings-weekend-wt-study"),
                subtitle: format!("{} – {}", at(STUDY_AT), at(STUDY_AT + study_minutes)),
                icon: Icon::BookOpen,
                tone: SectionTone::Maroon,
                AssignmentRow {
                    number: "",
                    icon: Icon::BookOpen,
                    title: study.clone().unwrap_or_else(|| tr("meetings-weekend-wt-study")),
                    minutes: tr!("meetings-time-minutes", time = at(STUDY_AT), minutes = study_minutes),
                    // No reader in the circuit overseer's week (only the conductor).
                    slots: std::iter::once(slot(&dir, &prefs, &w, WeRole::WtConductor, tr("meetings-weekend-conductor"), planner, &date))
                        .chain(has(WeRole::WtReader).then(|| slot(&dir, &prefs, &w, WeRole::WtReader, tr("meetings-weekend-reader"), planner, &date)))
                        .collect::<Vec<_>>(),
                    on_slot: if planner { Some(EventHandler::new(move |i: usize| choosing.set(Some(if i == 0 { WeRole::WtConductor } else { WeRole::WtReader })))) } else { None },
                }
                if w.co_visit {
                    AssignmentRow { number: "", icon: Icon::User, title: tr("meetings-weekend-co-service-talk"), minutes: tr!("meetings-time-minutes", time = at(CO_SERVICE_TALK_AT), minutes = 30), detail: tr("meetings-circuit-overseer"), slots: Vec::new() }
                }
            }
            MeetingSection { title: tr("meetings-closing"), subtitle: format!("{} – {}", at(CLOSING_AT), at(END_AT)), icon: Icon::Song,
                AssignmentRow { number: "", icon: Icon::Song, title: song_title(w.songs[2]), minutes: at(CLOSING_AT), slots: Vec::new() }
                if has(WeRole::ClosingPrayer) {
                    AssignmentRow {
                        number: "",
                        icon: Icon::User,
                        title: tr("meetings-closing-prayer"),
                        minutes: at(CLOSING_AT),
                        slots: vec![slot(&dir, &prefs, &w, WeRole::ClosingPrayer, tr("common-prayer"), planner, &date)],
                        on_slot: open_role(WeRole::ClosingPrayer),
                    }
                } else {
                    AssignmentRow { number: "", icon: Icon::User, title: tr("meetings-closing-prayer"), minutes: at(CLOSING_AT), detail: tr("meetings-weekend-by-the-speaker"), slots: Vec::new() }
                }
            }
        }
        if let Some(role) = choosing() {
            ChooseDialog { monday: m2.clone(), role, onclose: move |_| choosing.set(None) }
        }
        if editing_talk() {
            TalkDialog { monday: m2.clone(), onclose: move |_| editing_talk.set(false) }
        }
        if editing_header() {
            HeaderDialog { monday: m2.clone(), onclose: move |_| editing_header.set(false) }
        }
    }
}

fn weeks_ago(from: &str, to: &str) -> String {
    let days = crate::territories::days_between(from, to).unwrap_or(0);
    match days / 7 {
        0 => tr("meetings-ago-this-week"),
        n if n < 9 => tr!("meetings-ago-weeks", count = n),
        n => tr!("meetings-ago-months", count = n * 7 / 30),
    }
}

/// Choose a person for a place: available first, then busy that week, then away; within each,
/// the longest without this place, then without any weekend place.
#[component]
fn ChooseDialog(monday: String, role: WeRole, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let wd = weekday(&state);
    let mut query = use_signal(String::new);
    let Some(w) = dir.weekend_week(&monday).cloned() else { return rsx! {} };
    let candidates: Vec<Candidate> = dir.weekend_candidates(&monday, role, wd);
    let q = crate::people::fold(&query());
    let row = |c: &Candidate| {
        let this = match &c.last_this {
            Some(d) => tr!("meetings-last-this-part", when = weeks_ago(d, &monday)),
            None => tr("meetings-never-this-part"),
        };
        let any = match &c.last_any {
            Some(d) => tr!("meetings-last-any-part", when = weeks_ago(d, &monday)),
            None => tr("meetings-never-any-part"),
        };
        let mut r = Row::new(c.person.to_string(), name(&dir, &prefs, c.person)).with_subtitle(format!("{this} · {any}"));
        if c.fit == Fit::Away {
            r = r.with_tag(Tag::new(tr("meetings-away"), Tone::Error).with_icon(Icon::Absence));
        } else if let Some(b) = c.busy.first() {
            r = r.with_tag(Tag::new(tr!("meetings-also", role = b), Tone::Warning).with_icon(Icon::Warning));
        }
        r
    };
    let matches = |c: &&Candidate| q.is_empty() || crate::people::fold(&name(&dir, &prefs, c.person)).contains(&q);
    let groups = vec![
        RowGroup { title: tr("meetings-group-available"), rows: candidates.iter().filter(matches).filter(|c| c.fit == Fit::Available && c.busy.is_empty()).map(row).collect() },
        RowGroup { title: tr("meetings-group-busy"), rows: candidates.iter().filter(matches).filter(|c| c.fit == Fit::Available && !c.busy.is_empty()).map(row).collect() },
        RowGroup { title: tr("meetings-away-that-day"), rows: candidates.iter().filter(matches).filter(|c| c.fit == Fit::Away).map(row).collect() },
    ]
    .into_iter()
    .filter(|g| !g.rows.is_empty())
    .collect::<Vec<_>>();
    let current = person_at(&dir, &w, role, true).map(|p| p.to_string());
    let m = monday.clone();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: role.label(),
            description: tr!("meetings-choose-help", day = day_title(&prefs, &meeting_date(&monday, wd))),
            Stack {
                TextInput { kind: InputKind::Search, value: query(), placeholder: tr("common-search"), oninput: move |v| query.set(v) }
                if groups.is_empty() {
                    Text { tone: TextTone::Muted, {tr("meetings-choose-nobody")} }
                } else {
                    ChoiceList {
                        groups,
                        selected: current,
                        none_label: tr("common-nobody"),
                        on_choose: move |v: Option<String>| {
                            state.update_directory(|d| d.assign_weekend(&m, role, v.and_then(|x| x.parse().ok())));
                            onclose.call(());
                        },
                    }
                }
            }
        }
    }
}

/// The public talk of a week: who gives it (a local brother or a visiting speaker), the talk
/// number (with the speaker's list and warnings) and, for a visiting speaker, who gives
/// hospitality.
#[component]
fn TalkDialog(monday: String, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let w = dir.weekend_week(&monday).cloned().unwrap_or_default();
    let mut kind = use_signal(|| match w.speaker {
        Some(Speaker::Local(_)) => "local",
        Some(Speaker::Visiting(_)) => "visiting",
        None => "none",
    });
    let mut local = use_signal(|| match w.speaker {
        Some(Speaker::Local(p)) => p.to_string(),
        _ => String::new(),
    });
    let mut visiting = use_signal(|| match w.speaker {
        Some(Speaker::Visiting(v)) => v.to_string(),
        _ => String::new(),
    });
    let mut talk = use_signal(|| w.talk.map(|n| n.to_string()).unwrap_or_default());
    let mut host = use_signal(|| w.host.map(|p| p.to_string()).unwrap_or_default());
    let mut error = use_signal(|| None::<String>);

    let speaker = match kind() {
        "local" => local().parse().ok().map(Speaker::Local),
        "visiting" => visiting().parse().ok().map(Speaker::Visiting),
        _ => None,
    };
    let number: Option<u16> = talk().trim().parse().ok();
    let hospitality = dir.weekend_settings.hospitality;
    // The speaker's talks; all talks when there is no list. The current one stays.
    let theirs: Vec<u16> = speaker.map(|s| dir.talks_of(s).into_iter().collect()).unwrap_or_default();
    let mut listed: Vec<u16> = if theirs.is_empty() { dir.talk_numbers() } else { theirs.clone() };
    if let Some(n) = number.filter(|n| !listed.contains(n)) {
        listed.push(n);
    }
    let talk_options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("meetings-outgoing-choose-talk")))
        .chain(listed.into_iter().map(|n| SelectOption::new(n.to_string(), super::talks::talk_label(&dir, n))))
        .collect();
    let warnings = number.map(|n| dir.talk_warnings(&monday, speaker, n, &prefs)).unwrap_or_default();
    let their_talks = speaker.map(|s| dir.talks_of(s)).filter(|t| !t.is_empty()).map(|t| tr!("meetings-weekend-gives-talks", talks = talks_text(&t)));
    let mut locals: Vec<(u32, String)> = dir.local_speakers().into_iter().map(|p| (p, name(&dir, &prefs, p))).collect();
    locals.sort_by_cached_key(|(_, n)| crate::people::fold(n));
    let local_options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("meetings-weekend-choose-speaker"))).chain(locals.iter().map(|(p, n)| SelectOption::new(p.to_string(), n.clone()))).collect();
    let mut visitors: Vec<(u32, String)> = dir.visiting_speakers.iter().map(|s| (s.id, dir.speaker_name(Speaker::Visiting(s.id), &prefs))).collect();
    visitors.sort_by_cached_key(|(_, n)| crate::people::fold(n));
    let visiting_options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("meetings-weekend-choose-speaker"))).chain(visitors.iter().map(|(v, n)| SelectOption::new(v.to_string(), n.clone()))).collect();
    let wd = weekday(&state);
    // People with the Hospitality privilege, and the current host even without it (so saving
    // does not drop them).
    let mut host_ids: Vec<u32> = dir.weekend_candidates(&monday, WeRole::Host, wd).iter().map(|c| c.person).collect();
    if let Some(h) = w.host.filter(|h| !host_ids.contains(h)) {
        host_ids.insert(0, h);
    }
    let hosts: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("common-nobody"))).chain(host_ids.iter().map(|p| SelectOption::new(p.to_string(), name(&dir, &prefs, *p)))).collect();
    let m = monday.clone();
    let save = move |_| {
        let draft = TalkDraft {
            speaker,
            talk: number,
            host: if kind() == "visiting" && hospitality { host().parse().ok() } else { None },
        };
        if !talk().trim().is_empty() && number.is_none() {
            error.set(Some(tr!("meetings-error-not-talk-number", number = talk())));
            return;
        }
        match state.update_directory(|d| d.set_weekend_talk(&m, &draft)) {
            Ok(()) => {
                toaster.success(tr("meetings-weekend-talk-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("common-public-talk"),
            description: tr("meetings-weekend-talk-help"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Save, onclick: save }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Field { label: tr("meetings-weekend-speaker"),
                    Segmented {
                        value: kind().to_string(),
                        options: vec![
                            Segment { value: "none".into(), label: tr("meetings-weekend-speaker-none"), icon: None },
                            Segment { value: "local".into(), label: tr("meetings-weekend-speaker-local"), icon: Some(Icon::Congregation) },
                            Segment { value: "visiting".into(), label: tr("meetings-weekend-speaker-visiting"), icon: Some(Icon::Outgoing) },
                        ],
                        onchange: move |v: String| {
                            kind.set(match v.as_str() { "local" => "local", "visiting" => "visiting", _ => "none" });
                            error.set(None);
                        },
                    }
                }
                if kind() == "local" {
                    Field { label: tr("meetings-weekend-speaker-local"),
                        Select { value: local(), options: local_options, onchange: move |v| { local.set(v); error.set(None); } }
                    }
                } else if kind() == "visiting" {
                    if visitors.is_empty() {
                        Text { tone: TextTone::Muted, {tr("meetings-weekend-no-visiting-speakers")} }
                    } else {
                        Field { label: tr("meetings-weekend-speaker-visiting"),
                            Select { value: visiting(), options: visiting_options, onchange: move |v| { visiting.set(v); error.set(None); } }
                        }
                    }
                }
                Field { label: tr("meetings-outgoing-talk-label"), help: their_talks.unwrap_or_else(|| tr("meetings-weekend-talk-all-help")),
                    Select { value: talk(), options: talk_options, onchange: move |v| { talk.set(v); error.set(None); } }
                }
                for (i, text) in warnings.iter().enumerate() {
                    Alert { key: "{i}", tone: Tone::Warning, "{text}" }
                }
                if kind() == "visiting" && hospitality {
                    Field { label: tr("meetings-weekend-hospitality"), help: tr("meetings-weekend-hospitality-help"),
                        Select { value: host(), options: hosts, onchange: move |v| host.set(v) }
                    }
                }
            }
        }
    }
}

/// Songs, the Watchtower Study article and a note for the planners.
#[component]
fn HeaderDialog(monday: String, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let w = state.directory().weekend_week(&monday).cloned().unwrap_or_default();
    let song = |i: usize| w.songs[i].map(|n| n.to_string()).unwrap_or_default();
    let mut s1 = use_signal(|| song(0));
    let mut s2 = use_signal(|| song(1));
    let mut s3 = use_signal(|| song(2));
    // The issue as `YYYY-MM` (a month field), the article number.
    let mut issue = use_signal(|| w.watchtower.as_ref().and_then(|r| Some(format!("{}-{}", r.issue.get(..4)?, r.issue.get(4..6)?))).unwrap_or_default());
    let mut article = use_signal(|| w.watchtower.as_ref().map(|r| r.article.to_string()).unwrap_or_default());
    let mut note = use_signal(|| w.note.clone().unwrap_or_default());
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("meetings-weekend-songs-and-study"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton {
                    action: Action::Save,
                    onclick: move |_| {
                        let n = |s: String| s.trim().parse::<u16>().ok();
                        let wt = match (issue().replace('-', ""), article().trim().parse::<u8>().ok()) {
                            (i, Some(a)) if i.len() == 6 && i.chars().all(|c| c.is_ascii_digit()) => Some(WatchtowerRef { issue: i, article: a }),
                            _ => None,
                        };
                        state.update_directory(|d| d.set_weekend_header(&monday, [n(s1()), n(s2()), n(s3())], wt, &note()));
                        onclose.call(());
                    },
                }
            },
            Stack {
                Grid { cols: 3,
                    Field { label: tr("meetings-opening-song"), TextInput { kind: InputKind::Count, value: s1(), oninput: move |v| s1.set(v) } }
                    Field { label: tr("meetings-middle-song"), TextInput { kind: InputKind::Count, value: s2(), oninput: move |v| s2.set(v) } }
                    Field { label: tr("meetings-closing-song"), TextInput { kind: InputKind::Count, value: s3(), oninput: move |v| s3.set(v) } }
                }
                Grid { cols: 2,
                    Field { label: tr("meetings-weekend-wt-issue"), help: tr("meetings-weekend-wt-issue-help"),
                        TextInput { placeholder: "2026-02", value: issue(), oninput: move |v| issue.set(v) }
                    }
                    Field { label: tr("meetings-weekend-wt-article-number"),
                        TextInput { kind: InputKind::Count, value: article(), oninput: move |v| article.set(v) }
                    }
                }
                Field { label: tr("meetings-weekend-note"), help: tr("meetings-weekend-note-help"),
                    TextArea { value: note(), rows: 2, oninput: move |v| note.set(v) }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Month
// ---------------------------------------------------------------------------------------------

#[component]
fn MonthTab(month: Ym, planner: bool, on_open: EventHandler<String>) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let wd = weekday(&state);
    rsx! {
        Grid { cols: 2,
            for m in mondays_in(month, wd) {
                {
                    let date = meeting_date(&m, wd);
                    let open = { let m = m.clone(); move |_| on_open.call(m.clone()) };
                    match dir.weekend_week(&m).cloned() {
                        None => rsx! {
                            Card { key: "{m}", title: day_title(&prefs, &date), icon: Icon::Calendar,
                                Text { tone: TextTone::Muted, {tr("meetings-no-plan-yet")} }
                                TextLink { icon: Icon::ArrowRight, onclick: open, {tr("meetings-open-week")} }
                            }
                        },
                        Some(w) => {
                            let visible = planner || w.sent.is_some();
                            let mut items: Vec<StatItem> = Vec::new();
                            if visible && !w.no_meeting {
                                items.push(StatItem::new(tr("common-public-talk"), dir.weekend_talk_line(&w, &prefs)));
                                for (role, label) in [(WeRole::Chairman, tr("common-chairman")), (WeRole::Host, tr("meetings-weekend-hospitality")), (WeRole::Interpreter, tr("meetings-weekend-interpreter")), (WeRole::WtConductor, tr("meetings-weekend-wt-conductor")), (WeRole::WtReader, tr("meetings-weekend-wt-reader"))] {
                                    if !w.places_with(&dir.weekend_settings).iter().any(|(r, _)| *r == role) {
                                        continue;
                                    }
                                    let who = person_at(&dir, &w, role, planner).map(|p| name(&dir, &prefs, p));
                                    let tone = if who.is_none() && planner { Tone::Warning } else { Tone::Neutral };
                                    items.push(StatItem::new(label, who.unwrap_or_else(|| "–".into())).with_tone(tone));
                                }
                            }
                            let status = dir.weekend_status(&w, wd);
                            rsx! {
                                Card { key: "{m}", title: day_title(&prefs, &date), icon: Icon::Talk,
                                    Cluster { justify: Justify::Between,
                                        Text { tone: TextTone::Small,
                                            if w.no_meeting { {tr("meetings-no-meeting-week")} } else if let Some(r) = &w.watchtower { "{watchtower_text(r)}" }
                                        }
                                        if planner && let Some(t) = status_tag(status) {
                                            Badge { tone: t.tone, icon: t.icon.unwrap_or(Icon::Info), "{t.label}" }
                                        }
                                    }
                                    if visible && !items.is_empty() {
                                        StatList { items }
                                    } else if !visible {
                                        Text { tone: TextTone::Muted, {tr("meetings-not-sent-yet-short")} }
                                    }
                                    TextLink { icon: Icon::ArrowRight, onclick: open, {tr("meetings-open-week")} }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Statistics
// ---------------------------------------------------------------------------------------------

#[component]
fn StatisticsTab() -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut period = use_signal(|| "6".to_string());
    let today = today_iso();
    let months: i32 = period().parse().unwrap_or(6);
    let from = crate::territories::add_months(&today, -months).unwrap_or_else(|| today.clone());
    let to = monday_of(&today);
    let weeks: Vec<&WeekendWeek> = dir.weekend_weeks.iter().filter(|w| w.monday >= from && w.monday <= to && !w.no_meeting).collect();
    let (filled, places) = weeks.iter().map(|w| w.filled(&dir.weekend_settings)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    let per_person = dir.weekend_per_person(&from, &to);
    let with_place = per_person.iter().filter(|x| x.1 > 0).count();
    let top = per_person.first().map(|x| x.1).unwrap_or(1).max(1);
    let local_talks = weeks.iter().filter(|w| matches!(w.speaker, Some(Speaker::Local(_)))).count();
    let visiting_talks = weeks.iter().filter(|w| matches!(w.speaker, Some(Speaker::Visiting(_)))).count();
    rsx! {
        Segmented {
            value: period(),
            options: vec![
                Segment { value: "3".into(), label: tr!("meetings-last-months", count = 3), icon: Some(Icon::Calendar) },
                Segment { value: "6".into(), label: tr!("meetings-last-months", count = 6), icon: Some(Icon::Calendar) },
                Segment { value: "12".into(), label: tr!("meetings-last-months", count = 12), icon: Some(Icon::History) },
            ],
            onchange: move |v: String| period.set(v),
        }
        Grid { cols: 4, gap: Gap::Sm, compact: true,
            Card { StatTile { label: tr("common-meetings"), value: weeks.len().to_string(), icon: Icon::Talk, delta: tr("meetings-stat-planned-weeks") } }
            Card { StatTile { label: tr("meetings-stat-places-filled"), value: format!("{}%", (filled * 100).checked_div(places).unwrap_or(0)), icon: Icon::Check, delta: tr!("common-of-total", shown = filled, total = places) } }
            Card { StatTile { label: tr("meetings-weekend-stat-had-place"), value: tr!("common-of-total", shown = with_place, total = per_person.len()), icon: Icon::Users, delta: tr("meetings-stat-with-privilege") } }
            Card { StatTile { label: tr("meetings-weekend-stat-talks"), value: (local_talks + visiting_talks).to_string(), icon: Icon::PublicTalk, delta: tr!("meetings-weekend-stat-talks-split", local = local_talks, visiting = visiting_talks) } }
        }
        Card { title: tr("meetings-stat-per-person"), icon: Icon::Users,
            if per_person.is_empty() {
                Text { tone: TextTone::Muted, {tr("meetings-weekend-stat-nobody")} }
            } else {
                Stack { gap: Gap::Sm,
                    for (p, n) in per_person.iter().take(30) {
                        ProgressRow {
                            key: "{p}",
                            label: name(&dir, &prefs, *p),
                            detail: tr!("meetings-weekend-places-count", count = *n),
                            value: *n as f64,
                            max: top as f64,
                            tone: if *n == 0 { Tone::Warning } else { Tone::Neutral },
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Export
// ---------------------------------------------------------------------------------------------

/// The meetings of whole months, one line per meeting, as a table (PDF, Word or CSV).
fn export_table(state: &AppState, months: &[Ym], planner: bool) -> crate::export::Table {
    let prefs = state.report_preferences();
    let dir = state.directory();
    let wd = weekday(state);
    let mondays: Vec<String> = months.iter().flat_map(|m| mondays_in(*m, wd)).collect();
    let bilingual = dir.weekend_settings.interpreter;
    // Without hospitality there is no host column (index 3).
    let hosting = dir.weekend_settings.hospitality;
    let mut rows: Vec<Vec<String>> = Vec::new();
    for w in mondays.iter().filter_map(|m| dir.weekend_week(m)).filter(|w| planner || w.sent.is_some()) {
        let date = day_title(&prefs, &meeting_date(&w.monday, wd));
        if w.no_meeting {
            let mut row = vec![date, tr("meetings-no-meeting"), String::new(), String::new(), String::new(), String::new(), String::new()];
            if bilingual {
                row.push(String::new());
            }
            if !hosting {
                row.remove(3);
            }
            rows.push(row);
            continue;
        }
        let who = |role: WeRole| person_at(&dir, w, role, planner).map(|p| name(&dir, &prefs, p)).unwrap_or_default();
        let prayers = [WeRole::OpeningPrayer, WeRole::ClosingPrayer].iter().map(|r| who(*r)).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(" · ");
        let mut row = vec![date, dir.weekend_talk_line(w, &prefs), who(WeRole::Chairman), who(WeRole::Host), who(WeRole::WtConductor), who(WeRole::WtReader), prayers];
        if bilingual {
            row.insert(4, who(WeRole::Interpreter));
        }
        if !hosting {
            row.remove(3);
        }
        rows.push(row);
    }
    let mut columns: Vec<String> = ["common-date", "common-public-talk", "common-chairman", "meetings-weekend-hospitality", "meetings-weekend-wt-conductor", "meetings-weekend-wt-reader", "meetings-weekend-prayers"].iter().map(|c| tr(c)).collect();
    let mut widths = vec![1.5, 2.6, 1.4, 1.4, 1.4, 1.4, 1.8];
    if bilingual {
        columns.insert(4, tr("meetings-weekend-interpreter"));
        widths.insert(4, 1.4);
    }
    if !hosting {
        columns.remove(3);
        widths.remove(3);
    }
    let range = match (months.first(), months.last()) {
        (Some(a), Some(b)) if a != b => format!("{} – {}", month_label(*a), month_label(*b)),
        (Some(a), _) => month_label(*a),
        _ => String::new(),
    };
    crate::export::Table {
        title: format!("{} · {}", state.active_congregation().map(|c| c.name).unwrap_or_default(), tr("common-weekend-meeting")),
        subtitle: if planner { range } else { tr!("meetings-export-as-sent", range = range) },
        columns,
        widths,
        rows,
    }
}

/// Export whole months: the first month, how many, and the format.
#[component]
fn ExportDialog(first: Ym, planner: bool, onclose: EventHandler<()>) -> Element {
    let state = use_app_state();
    let toaster = use_toaster();
    let mut from = use_signal(|| first);
    let mut count = use_signal(|| 1usize);
    let months: Vec<Ym> = (0..count()).map(|i| crate::reports::shift(from(), i as i32)).collect();
    let preview = export_table(&state, &months, planner);
    let meetings = preview.rows.iter().map(|r| r[0].clone()).collect::<BTreeSet<_>>().len();
    let save = move |format: crate::export::Format| {
        let months: Vec<Ym> = (0..count()).map(|i| crate::reports::shift(from(), i as i32)).collect();
        let table = export_table(&state, &months, planner);
        if table.rows.is_empty() {
            toaster.error(tr("meetings-export-empty"));
            return;
        }
        let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
        let f = from();
        super::users::save_export(&table, format, &congregation, &format!("weekend-{:04}-{:02}-{}m", f.0, f.1, count()), toaster);
        onclose.call(());
    };
    let counts: Vec<SelectOption> = (1..=12).map(|n| SelectOption::new(n.to_string(), tr!("common-months-count", count = n))).collect();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("meetings-weekend-export-title"),
            description: tr("meetings-weekend-export-help"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
            },
            Stack {
                Field { label: tr("common-from"),
                    MonthPicker { value: from(), min: crate::reports::shift(this_month(), -24), max: crate::reports::shift(this_month(), 12), today: this_month(), full_width: true, onchange: move |m| from.set(m) }
                }
                Field { label: tr("meetings-export-how-many"),
                    Select { value: count().to_string(), options: counts, onchange: move |v: String| count.set(v.parse().unwrap_or(1)) }
                }
                Text { tone: TextTone::Small, {tr!("meetings-export-count", count = meetings)} }
                Grid { cols: 3,
                    Button { variant: ButtonVariant::Secondary, icon: Icon::FilePdf, onclick: move |_| save(crate::export::Format::Pdf), "PDF" }
                    Button { variant: ButtonVariant::Secondary, icon: Icon::FileDocx, onclick: move |_| save(crate::export::Format::Docx), "Word" }
                    Button { variant: ButtonVariant::Secondary, icon: Icon::FileCsv, onclick: move |_| save(crate::export::Format::Csv), "CSV" }
                }
            }
        }
    }
}
