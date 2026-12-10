//! *Meetings › Outgoing talks*: local speakers giving public talks in other congregations, by
//! month; planning, warnings and sending. Rules: `docs/model/m06-public-talks.md`.

use crate::people::{parse_date, today_iso, Directory};
use crate::prefs::Preferences;
use crate::reports::{month_label, Ym};
use crate::service_meetings::SendStatus;
use crate::state::use_app_state;
use crate::Route;
use dioxus::prelude::*;
use theo_core::talks::{OutgoingDraft, OutgoingTalk, Speaker};
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

const PAGE: &str = "meetings/outgoing";
/// The talk choice for a talk without a number (its title is typed).
const OTHER: &str = "other";

fn this_month() -> Ym {
    let (y, m, _) = crate::prefs::today();
    (y, m)
}

fn month_key((y, m): Ym) -> String {
    format!("{y:04}-{m:02}")
}

fn day_text(prefs: &Preferences, iso: &str) -> String {
    parse_date(iso).map(|d| prefs.format_date(d)).unwrap_or_else(|| iso.to_string())
}

fn status_tag(s: SendStatus) -> Option<Tag> {
    match s {
        SendStatus::Sent => Some(Tag::new(tr("meetings-status-sent"), Tone::Success).with_icon(Icon::Check)),
        SendStatus::NotSent => Some(Tag::new(tr("meetings-status-not-sent"), Tone::Warning).with_icon(Icon::Clock)),
        SendStatus::Changed => Some(Tag::new(tr("meetings-status-changed"), Tone::Warning).with_icon(Icon::Edit)),
        SendStatus::Removed => None,
    }
}

/// The talks of a month, by date. Planners see the plan; the others only what was sent.
fn talks_in(dir: &Directory, month: Ym, planner: bool) -> Vec<OutgoingTalk> {
    let key = month_key(month);
    let mut v: Vec<OutgoingTalk> = dir.outgoing_talks.iter().filter(|t| t.date.starts_with(&key) && (planner || t.sent.is_some())).cloned().collect();
    v.sort_by(|a, b| (&a.date, &a.time).cmp(&(&b.date, &b.time)));
    v
}

/// `/app/meetings/outgoing`
#[component]
pub fn OutgoingPage() -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let mut chosen = use_signal(|| None::<Ym>);
    let mut editing = use_signal(|| None::<Option<u32>>);
    let mut confirm_send = use_signal(|| false);
    if !state.can_read(PAGE) {
        return rsx! {
            Page { title: tr("account-nav-outgoing-talks"),
                EmptyState { icon: Icon::Lock, title: tr("meetings-no-access"), description: tr("meetings-no-access-help") }
            }
        };
    }
    let planner = state.can_write(PAGE);
    let prefs = state.preferences();
    let dir = state.directory();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let month = chosen().unwrap_or_else(this_month);
    let talks = talks_in(&dir, month, planner);
    let unsent: Vec<u32> = talks.iter().filter(|t| matches!(dir.outgoing_status(t), SendStatus::NotSent | SendStatus::Changed)).map(|t| t.id).collect();
    let n_unsent = unsent.len();
    rsx! {
        Page {
            title: tr("account-nav-outgoing-talks"),
            subtitle: tr!("meetings-outgoing-subtitle", congregation = congregation),
            actions: rsx! {
                if planner {
                    ActionButton { action: Action::Add, label: tr("meetings-outgoing-add"), onclick: move |_| editing.set(Some(None)) }
                    ActionButton {
                        action: Action::Send,
                        label: if n_unsent == 0 { tr("meetings-send") } else { tr!("meetings-send-count", count = n_unsent) },
                        disabled: n_unsent == 0,
                        onclick: move |_| confirm_send.set(true),
                    }
                }
            },
            StickyBar {
                MonthPicker { value: month, min: crate::reports::shift(this_month(), -24), max: crate::reports::shift(this_month(), 12), today: this_month(), full_width: true, onchange: move |m| chosen.set(Some(m)) }
            }
            if talks.is_empty() {
                EmptyState {
                    icon: Icon::Outgoing,
                    title: tr("meetings-outgoing-empty-title"),
                    description: tr(if planner { "meetings-outgoing-empty-help" } else { "meetings-outgoing-empty-reader" }),
                    action: if planner {
                        Some(rsx! { ActionButton { action: Action::Add, label: tr("meetings-outgoing-add"), onclick: move |_| editing.set(Some(None)) } })
                    } else {
                        None
                    },
                }
            } else {
                Grid { cols: 3, gap: Gap::Sm,
                    for t in talks.iter() {
                        {
                            let id = t.id;
                            let speaker = dir.speaker_name(Speaker::Local(t.speaker), &prefs);
                            let cong = dir.other_congregation(t.congregation).map(|c| c.name.clone()).unwrap_or_else(|| tr("common-unknown"));
                            let when = match &t.time {
                                Some(time) => format!("{} · {time}", day_text(&prefs, &t.date)),
                                None => day_text(&prefs, &t.date),
                            };
                            let mut tags = vec![Tag::new(when, Tone::Neutral).with_icon(Icon::Calendar)];
                            if let Some(n) = t.talk {
                                let title = dir.talk_title(n).map(|x| format!(" · {x}")).unwrap_or_default();
                                tags.push(Tag::new(format!("{}{title}", tr!("meetings-weekend-talk-number", number = n)), Tone::Info).with_icon(Icon::PublicTalk));
                            } else if let Some(title) = &t.title {
                                tags.push(Tag::new(title.clone(), Tone::Info).with_icon(Icon::PublicTalk));
                            }
                            if planner {
                                tags.extend(status_tag(dir.outgoing_status(t)));
                                for w in dir.outgoing_warnings(t) {
                                    tags.push(Tag::new(w, Tone::Warning).with_icon(Icon::Warning));
                                }
                            }
                            rsx! {
                                RecordCard {
                                    key: "{id}",
                                    title: speaker.clone(),
                                    avatar: speaker,
                                    subtitle: Some(cong),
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
            OutgoingDialog { key: "{id:?}", id, month, onclose: move |_| editing.set(None) }
        }
        ConfirmDialog {
            open: confirm_send(),
            title: tr!("meetings-outgoing-send-title", month = month_label(month)),
            message: tr("meetings-outgoing-send-message"),
            confirm: Action::Send,
            oncancel: move |_| confirm_send.set(false),
            onconfirm: move |_| {
                let ids = unsent.clone();
                let n = state.update_directory(|d| d.send_outgoing_talks(&ids));
                confirm_send.set(false);
                toaster.success(tr!("meetings-outgoing-sent", count = n));
            },
        }
    }
}

/// Adds (`id` None) or changes an outgoing talk.
#[component]
fn OutgoingDialog(id: Option<u32>, month: Ym, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let nav = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.outgoing_talk(i).cloned());
    // A new talk starts on the first day of the month shown (today in this month).
    let first_day = {
        let today = today_iso();
        if today.starts_with(&month_key(month)) { today } else { format!("{}-01", month_key(month)) }
    };
    let mut date = use_signal(|| existing.as_ref().map(|t| t.date.clone()).unwrap_or(first_day));
    let mut time = use_signal(|| existing.as_ref().and_then(|t| t.time.clone()).unwrap_or_default());
    let mut speaker = use_signal(|| existing.as_ref().map(|t| t.speaker.to_string()).unwrap_or_default());
    let mut congregation = use_signal(|| existing.as_ref().map(|t| t.congregation.to_string()).unwrap_or_default());
    // The talk: a number from the list, or OTHER with a title typed (a funeral or wedding talk).
    let mut talk = use_signal(|| match existing.as_ref() {
        Some(t) if t.talk.is_some() => t.talk.map(|n| n.to_string()).unwrap_or_default(),
        Some(t) if t.title.is_some() => OTHER.to_string(),
        _ => String::new(),
    });
    let mut custom_title = use_signal(|| existing.as_ref().and_then(|t| t.title.clone()).unwrap_or_default());
    let mut notes = use_signal(|| existing.as_ref().and_then(|t| t.notes.clone()).unwrap_or_default());
    let mut error = use_signal(|| None::<String>);
    let mut confirm_delete = use_signal(|| false);

    let number: Option<u16> = talk().trim().parse().ok();
    let other = talk() == OTHER;
    let draft = OutgoingDraft {
        date: date(),
        time: time(),
        speaker: speaker().parse().ok(),
        congregation: congregation().parse().ok(),
        talk: number,
        title: if other { custom_title() } else { String::new() },
        notes: notes(),
    };
    let warnings = dir.outgoing_draft_warnings(id, &draft);
    // His talks; all talks when he has no list yet. The current one stays (even if not in it).
    let his: Vec<u16> = draft.speaker.map(|p| dir.talks_of(Speaker::Local(p)).into_iter().collect()).unwrap_or_default();
    let mut listed: Vec<u16> = if his.is_empty() { dir.talk_numbers() } else { his.clone() };
    if let Some(n) = number.filter(|n| !listed.contains(n)) {
        listed.push(n);
    }
    let talk_options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("meetings-outgoing-choose-talk")))
        .chain(listed.into_iter().map(|n| SelectOption::new(n.to_string(), super::talks::talk_label(&dir, n))))
        .chain(std::iter::once(SelectOption::new(OTHER, tr("meetings-outgoing-other-talk"))))
        .collect();
    let talk_help = if draft.speaker.is_some() && his.is_empty() { tr("meetings-outgoing-talk-no-list") } else { tr("meetings-outgoing-talk-help") };

    // The speakers with the privilege, and the current one even without it (so it shows).
    let mut speaker_ids = dir.outgoing_speakers();
    if let Some(p) = existing.as_ref().map(|t| t.speaker).filter(|p| !speaker_ids.contains(p)) {
        speaker_ids.push(p);
    }
    let mut speakers: Vec<(u32, String)> = speaker_ids.iter().map(|p| (*p, dir.speaker_name(Speaker::Local(*p), &prefs))).collect();
    speakers.sort_by_cached_key(|(_, n)| crate::people::fold(n));
    let no_speakers = speakers.is_empty();
    let speaker_options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("meetings-weekend-choose-speaker"))).chain(speakers.into_iter().map(|(p, n)| SelectOption::new(p.to_string(), n))).collect();
    let mut congs: Vec<(u32, String)> = dir.other_congregations.iter().map(|c| (c.id, c.name.clone())).collect();
    congs.sort_by_cached_key(|(_, n)| crate::people::fold(n));
    let no_congregations = congs.is_empty();
    let cong_options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("meetings-outgoing-choose-congregation"))).chain(congs.into_iter().map(|(c, n)| SelectOption::new(c.to_string(), n))).collect();
    let meeting_time = draft.congregation.and_then(|c| dir.other_congregation(c)).and_then(|c| c.meeting_label());
    let privilege = crate::privileges::Privilege::PublicTalkAway.label();
    let was_sent = existing.as_ref().is_some_and(|t| t.sent.is_some());

    let save = move |_| {
        if talk() == OTHER && custom_title().trim().is_empty() {
            error.set(Some(tr("meetings-outgoing-enter-title")));
            return;
        }
        let d = OutgoingDraft {
            date: date(),
            time: time(),
            speaker: speaker().parse().ok(),
            congregation: congregation().parse().ok(),
            talk: talk().trim().parse().ok(),
            title: if talk() == OTHER { custom_title() } else { String::new() },
            notes: notes(),
        };
        match state.update_directory(|dir| dir.save_outgoing_talk(id, &d)) {
            Ok(_) => {
                toaster.success(tr("meetings-outgoing-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("meetings-outgoing-talk") } else { tr("meetings-outgoing-add") },
            description: tr("meetings-outgoing-dialog-help"),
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
                if no_speakers {
                    Alert { tone: Tone::Info, {tr!("meetings-outgoing-no-speakers", privilege = privilege.clone())} }
                }
                if no_congregations {
                    Alert { tone: Tone::Info, {tr("meetings-outgoing-no-congregations")} }
                    Cluster {
                        ActionButton { action: Action::Add, variant: ButtonVariant::Secondary, label: tr("meetings-congregations-add"), onclick: move |_| { nav.push(Route::TalksPage {}); } }
                    }
                }
                Grid { cols: 2,
                    Field { label: tr("common-date"), required: true,
                        TextInput { kind: InputKind::Date, value: date(), oninput: move |v| { date.set(v); error.set(None); } }
                    }
                    Field { label: tr("common-time"), help: meeting_time.map(|m| tr!("meetings-outgoing-their-meeting", time = m)).unwrap_or_default(),
                        TextInput { kind: InputKind::Time, value: time(), oninput: move |v| { time.set(v); error.set(None); } }
                    }
                }
                Field { label: tr("meetings-weekend-speaker"), required: true, help: tr!("meetings-outgoing-speaker-help", privilege = privilege),
                    Select { value: speaker(), options: speaker_options, onchange: move |v| { speaker.set(v); error.set(None); } }
                }
                Field { label: tr("meetings-outgoing-congregation"), required: true,
                    Select {
                        value: congregation(),
                        options: cong_options,
                        onchange: move |v: String| {
                            // Their meeting day (in the week of the date) and time.
                            let meeting = v.parse::<u32>().ok().and_then(|c| state.directory().other_congregation(c).map(|c| c.meeting()));
                            if let Some((day, hour)) = meeting {
                                if let Some(d) = day.and_then(|d| theo_core::talks::date_in_week(&date(), d)) {
                                    date.set(d);
                                }
                                if let Some(h) = hour {
                                    time.set(h);
                                }
                            }
                            congregation.set(v);
                            error.set(None);
                        },
                    }
                }
                Field { label: tr("meetings-outgoing-talk-label"), help: talk_help,
                    Select { value: talk(), options: talk_options, onchange: move |v| { talk.set(v); error.set(None); } }
                }
                if other {
                    Field { label: tr("meetings-outgoing-talk-title"), required: true, help: tr("meetings-outgoing-talk-title-help"),
                        TextInput { value: custom_title(), oninput: move |v| { custom_title.set(v); error.set(None); } }
                    }
                }
                for (i, text) in warnings.iter().enumerate() {
                    Alert { key: "{i}", tone: Tone::Warning, "{text}" }
                }
                Field { label: tr("common-notes"),
                    TextArea { value: notes(), rows: 2, oninput: move |v| notes.set(v) }
                }
            }
        }
        ConfirmDialog {
            open: confirm_delete(),
            title: tr("meetings-outgoing-delete-title"),
            message: tr(if was_sent { "meetings-outgoing-delete-sent-message" } else { "meetings-outgoing-delete-message" }),
            confirm: Action::Delete,
            oncancel: move |_| confirm_delete.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_outgoing_talk(i));
                }
                toaster.success(tr("meetings-outgoing-deleted"));
                onclose.call(());
            },
        }
    }
}
