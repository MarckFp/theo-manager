//! *Meetings › Public talks*: the list of public talks (number and title, built in and editable),
//! when each was last given here, and which are not in use; the speakers (the talks of local
//! speakers, visiting speakers) and the other congregations. Rules: `docs/model/m06-public-talks.md`.

use crate::people::{parse_date, today_iso, Appointment, Directory};
use crate::prefs::Preferences;
use crate::state::use_app_state;
use dioxus::prelude::*;
use theo_core::talks::{talks_text, OtherCongregationDraft, Speaker, VisitingSpeakerDraft};
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

const PAGE: &str = "meetings/talks";

fn date_text(prefs: &Preferences, iso: &str) -> String {
    parse_date(iso).map(|d| prefs.format_date(d)).unwrap_or_else(|| iso.to_string())
}

/// When a talk was last given here (a planned or past weekend), and by whom.
fn last_given(dir: &Directory, prefs: &Preferences, n: u16) -> Option<String> {
    let today = today_iso();
    let (monday, speaker) = dir.talk_history(n).into_iter().find(|(m, _)| m.as_str() <= today.as_str())?;
    let who = speaker.map(|s| format!(" · {}", dir.speaker_name(s, prefs))).unwrap_or_default();
    Some(format!("{}{who}", date_text(prefs, &monday)))
}

/// `/app/meetings/talks`
#[component]
pub fn TalksPage() -> Element {
    let state = use_app_state();
    let mut query = use_signal(String::new);
    let mut editing = use_signal(|| None::<Option<u16>>);
    let mut tab = use_signal(|| "talks".to_string());
    let mut settings = use_signal(|| false);
    if !state.can_read(PAGE) {
        return rsx! {
            Page { title: tr("account-nav-public-talks"),
                EmptyState { icon: Icon::Lock, title: tr("meetings-no-access"), description: tr("meetings-no-access-help") }
            }
        };
    }
    let planner = state.can_write(PAGE);
    let prefs = state.preferences();
    let dir = state.directory();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let t = tab();
    let q = crate::people::fold(&query());
    let numbers = dir.talk_numbers();
    let total = numbers.len();
    let rows: Vec<(u16, String)> = numbers
        .into_iter()
        .map(|n| (n, dir.talk_title(n).unwrap_or_default()))
        .filter(|(n, t)| q.is_empty() || n.to_string() == q || crate::people::fold(t).contains(&q))
        .collect();
    let entries: Vec<ListEntry> = rows
        .iter()
        .map(|(n, title)| {
            let mut meta = last_given(&dir, &prefs, *n).map(|w| tr!("meetings-talks-last-given", when = w)).unwrap_or_else(|| tr("meetings-talks-never-given"));
            if dir.talk_settings.not_in_use.contains(n) {
                meta = tr("meetings-talks-not-in-use");
            }
            let own = if dir.talk_settings.titles.contains_key(n) { format!(" · {}", tr("meetings-talks-own-title")) } else { String::new() };
            ListEntry { icon: Icon::PublicTalk, title: tr!("meetings-talk-number-title", number = *n, title = title.clone()), subtitle: format!("{meta}{own}"), meta: String::new() }
        })
        .collect();
    let ids: Vec<u16> = rows.iter().map(|(n, _)| *n).collect();
    rsx! {
        Page {
            title: tr("account-nav-public-talks"),
            subtitle: tr!("meetings-talks-subtitle", congregation = congregation),
            actions: rsx! {
                if planner {
                    ActionButton { action: Action::Settings, variant: ButtonVariant::Secondary, label: tr("common-settings"), onclick: move |_| settings.set(true) }
                    if t == "talks" {
                        ActionButton { action: Action::Add, label: tr("meetings-talks-add"), onclick: move |_| editing.set(Some(None)) }
                    }
                }
            },
            StickyBar {
                Segmented {
                    value: t.clone(),
                    options: vec![
                        Segment { value: "talks".into(), label: tr("meetings-talks-tab-talks"), icon: Some(Icon::PublicTalk) },
                        Segment { value: "speakers".into(), label: tr("meetings-talks-tab-speakers"), icon: Some(Icon::Users) },
                        Segment { value: "congregations".into(), label: tr("meetings-talks-tab-congregations"), icon: Some(Icon::Congregation) },
                    ],
                    onchange: move |v: String| tab.set(v),
                }
                if t == "talks" {
                    TextInput { kind: InputKind::Search, value: query(), icon: Icon::Search, placeholder: tr("meetings-talks-search"), oninput: move |v| query.set(v) }
                    Text { tone: TextTone::Small, {tr!("common-of-total", shown = rows.len(), total = total)} }
                }
            }
            match t.as_str() {
                "speakers" => rsx! { SpeakersTab { planner } },
                "congregations" => rsx! { CongregationsTab { planner } },
                _ => rsx! {
                    if entries.is_empty() {
                        EmptyState { icon: Icon::PublicTalk, title: tr("meetings-talks-no-match"), description: tr("meetings-talks-no-match-help") }
                    } else {
                        Card {
                            ItemList { items: entries, on_select: move |i: usize| if planner { editing.set(ids.get(i).map(|n| Some(*n))) } }
                        }
                    }
                    Text { tone: TextTone::Small, {tr("meetings-talks-list-help")} }
                },
            }
        }
        if let Some(n) = editing() {
            TalkTitleDialog { key: "{n:?}", number: n, onclose: move |_| editing.set(None) }
        }
        if settings() {
            TalkSettingsDialog { onclose: move |_| settings.set(false) }
        }
    }
}

/// A talk's title (the congregation's own, or back to the built-in one) and whether it is in use.
/// `number` None: a talk the list does not have.
#[component]
fn TalkTitleDialog(number: Option<u16>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let dir = state.directory();
    let mut num = use_signal(|| number.map(|n| n.to_string()).unwrap_or_default());
    let mut title = use_signal(|| number.and_then(|n| dir.talk_title(n)).unwrap_or_default());
    let mut unused = use_signal(|| number.is_some_and(|n| dir.talk_settings.not_in_use.contains(&n)));
    let mut error = use_signal(|| None::<String>);
    let built_in = number.and_then(|n| theo_core::talks::built_in_title(n, theo_i18n::language()));
    let own = number.is_some_and(|n| dir.talk_settings.titles.contains_key(&n));
    let save = move |_| {
        let Some(n) = num().trim().parse::<u16>().ok() else {
            error.set(Some(tr!("meetings-error-not-talk-number", number = num())));
            return;
        };
        let r = state.update_directory(|d| {
            d.set_talk_title(n, &title())?;
            if unused() {
                d.talk_settings.not_in_use.insert(n);
            } else {
                d.talk_settings.not_in_use.remove(&n);
            }
            Ok::<(), String>(())
        });
        match r {
            Ok(()) => {
                toaster.success(tr("meetings-talks-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: match number {
                Some(n) => tr!("meetings-talk-number", number = n),
                None => tr("meetings-talks-add"),
            },
            description: tr("meetings-talks-dialog-help"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Save, onclick: save }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                if number.is_none() {
                    Field { label: tr("meetings-weekend-talk-number-label"), required: true,
                        TextInput { kind: InputKind::Count, value: num(), oninput: move |v| { num.set(v); error.set(None); } }
                    }
                }
                Field { label: tr("common-title"), help: tr("meetings-talks-title-help"),
                    TextInput { value: title(), oninput: move |v| { title.set(v); error.set(None); } }
                }
                if own && let Some(b) = built_in {
                    TextLink { icon: Icon::Undo, onclick: move |_| title.set(String::new()), {tr!("meetings-talks-back-to-built-in", title = b.clone())} }
                }
                Switch { checked: unused(), label: tr("meetings-talks-not-in-use"), description: tr("meetings-talks-not-in-use-help"), onchange: move |v| unused.set(v) }
            }
        }
    }
}

/// The repeat window of talks and the outgoing talks per speaker and month.
#[component]
fn TalkSettingsDialog(onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let current = state.directory().talk_settings.clone();
    let mut months = use_signal(|| current.repeat_months.to_string());
    let mut per_month = use_signal(|| current.max_outgoing_per_month.to_string());
    let mut error = use_signal(|| None::<String>);
    let save = move |_| {
        let (Ok(m), Ok(p)) = (months().trim().parse::<u8>(), per_month().trim().parse::<u8>()) else {
            error.set(Some(tr("meetings-talks-settings-error")));
            return;
        };
        if m > 60 || p == 0 {
            error.set(Some(tr("meetings-talks-settings-error")));
            return;
        }
        state.update_directory(|d| {
            d.talk_settings.repeat_months = m;
            d.talk_settings.max_outgoing_per_month = p;
        });
        toaster.success(tr("meetings-talks-settings-saved"));
        onclose.call(());
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("meetings-talks-settings-title"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Save, onclick: save }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Field { label: tr("meetings-talks-repeat-months"), help: tr("meetings-talks-repeat-months-help"),
                    TextInput { kind: InputKind::Count, value: months(), oninput: move |v| { months.set(v); error.set(None); } }
                }
                Field { label: tr("meetings-talks-max-outgoing"), help: tr("meetings-talks-max-outgoing-help"),
                    TextInput { kind: InputKind::Count, value: per_month(), oninput: move |v| { per_month.set(v); error.set(None); } }
                }
            }
        }
    }
}

/// What a speaker's talk list looks like in a list: "1-3, 7" or "No talks set".
fn talks_summary(talks: &std::collections::BTreeSet<u16>) -> String {
    if talks.is_empty() { tr("meetings-speakers-no-talks") } else { tr!("meetings-speakers-gives", talks = talks_text(talks)) }
}

/// Local speakers (their talks) and visiting speakers.
#[component]
fn SpeakersTab(planner: bool) -> Element {
    let state = use_app_state();
    let mut local_editing = use_signal(|| None::<u32>);
    let mut visiting_editing = use_signal(|| None::<Option<u32>>);
    let prefs = state.preferences();
    let dir = state.directory();
    let mut locals: Vec<(u32, String)> = dir.local_speakers().into_iter().map(|p| (p, dir.speaker_name(Speaker::Local(p), &prefs))).collect();
    locals.sort_by_cached_key(|(_, n)| crate::people::fold(n));
    let local_ids: Vec<u32> = locals.iter().map(|(p, _)| *p).collect();
    let local_entries: Vec<ListEntry> = locals
        .iter()
        .map(|(p, name)| ListEntry { icon: Icon::User, title: name.clone(), subtitle: talks_summary(&dir.talks_of(Speaker::Local(*p))), meta: String::new() })
        .collect();
    let mut visitors: Vec<(u32, String)> = dir.visiting_speakers.iter().map(|s| (s.id, dir.speaker_name(Speaker::Visiting(s.id), &prefs))).collect();
    visitors.sort_by_cached_key(|(_, n)| crate::people::fold(n));
    rsx! {
        Stack {
            Heading { level: HeadingLevel::H3, {tr("meetings-speakers-local")} }
            if local_entries.is_empty() {
                Text { tone: TextTone::Muted, {tr("meetings-speakers-no-local")} }
            } else {
                Card {
                    ItemList { items: local_entries, on_select: move |i: usize| if planner { local_editing.set(local_ids.get(i).copied()) } }
                }
                Text { tone: TextTone::Small, {tr("meetings-speakers-local-help")} }
            }
            Cluster { justify: Justify::Between,
                Heading { level: HeadingLevel::H3, {tr("meetings-speakers-visiting")} }
                if planner {
                    ActionButton { action: Action::Add, variant: ButtonVariant::Secondary, label: tr("meetings-speakers-add"), onclick: move |_| visiting_editing.set(Some(None)) }
                }
            }
            if visitors.is_empty() {
                EmptyState { icon: Icon::Users, title: tr("meetings-speakers-no-visiting"), description: tr("meetings-speakers-no-visiting-help") }
            } else {
                Grid { cols: 3, gap: Gap::Sm,
                    for (id, name) in visitors {
                        {
                            let s = dir.visiting_speaker(id).cloned().unwrap_or_default();
                            let mut tags = Vec::new();
                            if let Some(a) = s.appointment {
                                tags.push(Tag::new(a.label(), Tone::Neutral));
                            }
                            tags.push(Tag::new(talks_summary(&s.talks), Tone::Info).with_icon(Icon::PublicTalk));
                            let avatar = format!("{} {}", s.first_name, s.last_name);
                            rsx! {
                                RecordCard {
                                    key: "{id}",
                                    title: name,
                                    avatar,
                                    subtitle: s.phone.clone().or(s.email.clone()),
                                    tags,
                                    onclick: move |_| if planner { visiting_editing.set(Some(Some(id))) },
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(p) = local_editing() {
            LocalTalksDialog { key: "{p}", person: p, onclose: move |_| local_editing.set(None) }
        }
        if let Some(id) = visiting_editing() {
            VisitingDialog { key: "{id:?}", id, onclose: move |_| visiting_editing.set(None) }
        }
    }
}

/// The talks a local speaker gives.
#[component]
fn LocalTalksDialog(person: u32, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let name = dir.speaker_name(Speaker::Local(person), &prefs);
    let talks = use_signal(|| dir.talks_of(Speaker::Local(person)));
    let mut error = use_signal(|| None::<String>);
    let save = move |_| {
        let r = state.update_directory(|d| d.set_speaker_talks(person, talks()));
        match r {
            Ok(()) => {
                toaster.success(tr("meetings-speakers-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: name,
            description: tr("meetings-speakers-local-dialog-help"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Save, onclick: save }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Field { label: tr("meetings-speakers-talks"), help: tr("meetings-speakers-talks-help"),
                    TalkPicker { selected: talks }
                }
            }
        }
    }
}

/// The talks a speaker gives: chosen from the list of talks (number and title), shown as tags.
#[component]
fn TalkPicker(selected: Signal<std::collections::BTreeSet<u16>>) -> Element {
    let state = use_app_state();
    let dir = state.directory();
    let options: Vec<SelectOption> = dir.talk_numbers().into_iter().map(|n| SelectOption::new(n.to_string(), talk_label(&dir, n))).collect();
    let chosen: Vec<String> = selected().iter().map(u16::to_string).collect();
    rsx! {
        TagSelect {
            options,
            selected: chosen,
            placeholder: tr("meetings-speakers-add-talk"),
            remove_label: tr("action-remove"),
            onchange: move |v: Vec<String>| selected.set(v.iter().filter_map(|x| x.parse().ok()).collect()),
        }
    }
}

/// The text with a capital first letter ("sábado" → "Sábado").
fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// "12. Title" (just the number for a talk without a title).
pub(super) fn talk_label(dir: &crate::people::Directory, n: u16) -> String {
    match dir.talk_title(n) {
        Some(t) => format!("{n}. {t}"),
        None => n.to_string(),
    }
}

/// Adds (`id` None) or changes a visiting speaker.
#[component]
fn VisitingDialog(id: Option<u32>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.visiting_speaker(i).cloned());
    let mut first = use_signal(|| existing.as_ref().map(|s| s.first_name.clone()).unwrap_or_default());
    let mut last = use_signal(|| existing.as_ref().map(|s| s.last_name.clone()).unwrap_or_default());
    let mut congregation = use_signal(|| existing.as_ref().map(|s| s.congregation.to_string()).unwrap_or_default());
    let mut appointment = use_signal(|| existing.as_ref().and_then(|s| s.appointment).map(|a| a.value().to_string()).unwrap_or_default());
    let mut phone = use_signal(|| existing.as_ref().and_then(|s| s.phone.clone()).unwrap_or_default());
    let mut email = use_signal(|| existing.as_ref().and_then(|s| s.email.clone()).unwrap_or_default());
    let talks = use_signal(|| existing.as_ref().map(|s| s.talks.clone()).unwrap_or_default());
    let mut notes = use_signal(|| existing.as_ref().and_then(|s| s.notes.clone()).unwrap_or_default());
    let mut error = use_signal(|| None::<String>);
    let mut confirm_delete = use_signal(|| false);
    let mut congs: Vec<(u32, String)> = dir.other_congregations.iter().map(|c| (c.id, c.name.clone())).collect();
    congs.sort_by_cached_key(|(_, n)| crate::people::fold(n));
    let no_congregations = congs.is_empty();
    let cong_options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("meetings-outgoing-choose-congregation"))).chain(congs.into_iter().map(|(c, n)| SelectOption::new(c.to_string(), n))).collect();
    let appointments = vec![
        SelectOption::new("", tr("common-none")),
        SelectOption::new(Appointment::Elder.value(), Appointment::Elder.label()),
        SelectOption::new(Appointment::MinisterialServant.value(), Appointment::MinisterialServant.label()),
    ];
    let full_name = existing.as_ref().map(|s| format!("{} {}", s.first_name, s.last_name)).unwrap_or_default();
    let save = move |_| {
        let set = talks();
        let d = VisitingSpeakerDraft {
            first_name: first(),
            last_name: last(),
            congregation: congregation().parse().ok(),
            appointment: Appointment::parse(&appointment()),
            phone: phone(),
            email: email(),
            talks: set,
            notes: notes(),
        };
        match state.update_directory(|dir| dir.save_visiting_speaker(id, &d)) {
            Ok(_) => {
                toaster.success(tr("meetings-speakers-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("meetings-speakers-visiting-one") } else { tr("meetings-speakers-add") },
            description: tr("meetings-speakers-visiting-help"),
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm_delete.set(true))),
                }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                if no_congregations {
                    Alert { tone: Tone::Info, {tr("meetings-speakers-needs-congregation")} }
                }
                Grid { cols: 2,
                    Field { label: tr("common-first-name"), required: true,
                        TextInput { value: first(), oninput: move |v| { first.set(v); error.set(None); } }
                    }
                    Field { label: tr("common-last-name"), required: true,
                        TextInput { value: last(), oninput: move |v| { last.set(v); error.set(None); } }
                    }
                }
                Field { label: tr("meetings-outgoing-congregation"), required: true,
                    Select { value: congregation(), options: cong_options, onchange: move |v| { congregation.set(v); error.set(None); } }
                }
                Field { label: tr("common-appointment"),
                    Select { value: appointment(), options: appointments, onchange: move |v| appointment.set(v) }
                }
                Grid { cols: 2,
                    Field { label: tr("common-telephone"),
                        TextInput { kind: InputKind::Tel, value: phone(), oninput: move |v| phone.set(v) }
                    }
                    Field { label: tr("common-email"),
                        TextInput { kind: InputKind::Email, value: email(), oninput: move |v| { email.set(v); error.set(None); } }
                    }
                }
                Field { label: tr("meetings-speakers-talks"), help: tr("meetings-speakers-talks-help"),
                    TalkPicker { selected: talks }
                }
                Field { label: tr("common-notes"),
                    TextArea { value: notes(), rows: 2, oninput: move |v| notes.set(v) }
                }
            }
        }
        ConfirmDialog {
            open: confirm_delete(),
            title: tr!("meetings-speakers-delete-title", name = full_name),
            message: tr("meetings-speakers-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm_delete.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_visiting_speaker(i));
                }
                toaster.success(tr("meetings-speakers-deleted"));
                onclose.call(());
            },
        }
    }
}

/// The other congregations: where visiting speakers come from and where local speakers go.
#[component]
fn CongregationsTab(planner: bool) -> Element {
    let state = use_app_state();
    let mut editing = use_signal(|| None::<Option<u32>>);
    let mut query = use_signal(String::new);
    let dir = state.directory();
    let total = dir.other_congregations.len();
    // The name, number, coordinator and address are searched.
    let tokens: Vec<String> = crate::people::fold(&query()).split_whitespace().map(str::to_string).collect();
    let mut congs: Vec<_> = dir
        .other_congregations
        .iter()
        .filter(|c| {
            let hay = crate::people::fold(&format!("{} {} {} {}", c.name, c.number.clone().unwrap_or_default(), c.coordinator_name.clone().unwrap_or_default(), c.address.clone().unwrap_or_default()));
            tokens.iter().all(|t| hay.contains(t.as_str()))
        })
        .cloned()
        .collect();
    congs.sort_by_cached_key(|c| crate::people::fold(&c.name));
    rsx! {
        Stack {
            if planner {
                Cluster {
                    ActionButton { action: Action::Add, label: tr("meetings-congregations-add"), onclick: move |_| editing.set(Some(None)) }
                }
            }
            if total > 0 {
                TextInput { kind: InputKind::Search, value: query(), icon: Icon::Search, placeholder: tr("meetings-congregations-search"), oninput: move |v| query.set(v) }
                Text { tone: TextTone::Small, {tr!("common-of-total", shown = congs.len(), total = total)} }
            }
            if total == 0 {
                EmptyState { icon: Icon::Congregation, title: tr("meetings-congregations-empty"), description: tr("meetings-congregations-empty-help") }
            } else if congs.is_empty() {
                EmptyState { icon: Icon::Search, title: tr("meetings-congregations-none-found") }
            } else {
                Grid { cols: 3, gap: Gap::Sm,
                    for c in congs {
                        {
                            let id = c.id;
                            let speakers = dir.visiting_speakers.iter().filter(|s| s.congregation == id).count();
                            let outgoing = dir.outgoing_talks.iter().filter(|t| t.congregation == id).count();
                            let mut tags = vec![Tag::new(tr!("meetings-congregations-speakers", count = speakers), Tone::Neutral).with_icon(Icon::Users)];
                            if outgoing > 0 {
                                tags.push(Tag::new(tr!("meetings-congregations-outgoing", count = outgoing), Tone::Neutral).with_icon(Icon::Outgoing));
                            }
                            if let Some(m) = c.meeting_label() {
                                tags.push(Tag::new(m, Tone::Neutral).with_icon(Icon::Clock));
                            }
                            let subtitle = c.coordinator_name.clone().map(|n| tr!("meetings-congregations-coordinator-is", name = n)).or(c.address.clone());
                            rsx! {
                                RecordCard {
                                    key: "{id}",
                                    title: c.name.clone(),
                                    avatar: c.name.clone(),
                                    meta: c.number.clone(),
                                    subtitle,
                                    tags,
                                    onclick: move |_| if planner { editing.set(Some(Some(id))) },
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(id) = editing() {
            CongregationDialog { key: "{id:?}", id, onclose: move |_| editing.set(None) }
        }
    }
}

/// Adds (`id` None) or changes another congregation.
#[component]
fn CongregationDialog(id: Option<u32>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let existing = id.and_then(|i| state.directory().other_congregation(i).cloned());
    let get = |f: fn(&theo_core::talks::OtherCongregation) -> Option<String>| existing.as_ref().and_then(f).unwrap_or_default();
    let mut name = use_signal(|| existing.as_ref().map(|c| c.name.clone()).unwrap_or_default());
    let mut number = use_signal(|| get(|c| c.number.clone()));
    let mut address = use_signal(|| get(|c| c.address.clone()));
    let (day0, hour0) = existing.as_ref().map(|c| c.meeting()).unwrap_or_default();
    let mut meeting_day = use_signal(|| day0.map(|d| d.to_string()).unwrap_or_default());
    let mut meeting_hour = use_signal(|| hour0.unwrap_or_default());
    let mut coordinator = use_signal(|| get(|c| c.coordinator_name.clone()));
    let mut phone = use_signal(|| get(|c| c.coordinator_phone.clone()));
    let mut email = use_signal(|| get(|c| c.coordinator_email.clone()));
    let mut notes = use_signal(|| get(|c| c.notes.clone()));
    let mut error = use_signal(|| None::<String>);
    let mut confirm_delete = use_signal(|| false);
    let title = existing.as_ref().map(|c| c.name.clone()).unwrap_or_else(|| tr("meetings-congregations-add"));
    let save = move |_| {
        let d = OtherCongregationDraft {
            name: name(),
            number: number(),
            address: address(),
            meeting_weekday: meeting_day(),
            meeting_hour: meeting_hour(),
            coordinator_name: coordinator(),
            coordinator_phone: phone(),
            coordinator_email: email(),
            notes: notes(),
        };
        match state.update_directory(|dir| dir.save_other_congregation(id, &d)) {
            Ok(_) => {
                toaster.success(tr("meetings-congregations-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: title.clone(),
            description: tr("meetings-congregations-dialog-help"),
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm_delete.set(true))),
                }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Grid { cols: 2,
                    Field { label: tr("common-name"), required: true,
                        TextInput { value: name(), oninput: move |v| { name.set(v); error.set(None); } }
                    }
                    Field { label: tr("meetings-congregations-number"),
                        TextInput { kind: InputKind::Digits, value: number(), oninput: move |v| number.set(v) }
                    }
                }
                Field { label: tr("common-address"),
                    TextInput { value: address(), oninput: move |v| address.set(v) }
                }
                Grid { cols: 2,
                    Field { label: tr("meetings-congregations-meeting-day"), help: tr("meetings-congregations-meeting-time-help"),
                        Select {
                            value: meeting_day(),
                            // Weekend meetings: Saturday or Sunday (another day saved before stays).
                            options: std::iter::once(SelectOption::new("", tr("common-none")))
                                .chain([6u8, 0].into_iter().chain(meeting_day().parse::<u8>().ok().filter(|d| *d != 6 && *d != 0)).map(|d| SelectOption::new(d.to_string(), capitalized(&theo_core::service_meetings::weekday_label(d)))))
                                .collect(),
                            onchange: move |v| meeting_day.set(v),
                        }
                    }
                    Field { label: tr("common-time"),
                        TextInput { kind: InputKind::Time, value: meeting_hour(), icon: Icon::Clock, oninput: move |v| meeting_hour.set(v) }
                    }
                }
                Divider { label: tr("meetings-congregations-coordinator") }
                Field { label: tr("common-name"),
                    TextInput { value: coordinator(), oninput: move |v| coordinator.set(v) }
                }
                Grid { cols: 2,
                    Field { label: tr("common-telephone"),
                        TextInput { kind: InputKind::Tel, value: phone(), oninput: move |v| phone.set(v) }
                    }
                    Field { label: tr("common-email"),
                        TextInput { kind: InputKind::Email, value: email(), oninput: move |v| { email.set(v); error.set(None); } }
                    }
                }
                Field { label: tr("common-notes"),
                    TextArea { value: notes(), rows: 2, oninput: move |v| notes.set(v) }
                }
            }
        }
        ConfirmDialog {
            open: confirm_delete(),
            title: tr!("meetings-congregations-delete-title", name = title),
            message: tr("meetings-congregations-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm_delete.set(false),
            onconfirm: move |_| {
                confirm_delete.set(false);
                if let Some(i) = id {
                    match state.update_directory(|d| d.delete_other_congregation(i)) {
                        Ok(()) => {
                            toaster.success(tr("meetings-congregations-deleted"));
                            onclose.call(());
                        }
                        Err(e) => error.set(Some(e)),
                    }
                }
            },
        }
    }
}
