//! *Meetings › Public talks*: the list of public talks (number and title, built in and editable),
//! when each was last given here, and which are not in use. Rules: `docs/model/m06-public-talks.md`.

use crate::people::{parse_date, today_iso, Directory};
use crate::prefs::Preferences;
use crate::state::use_app_state;
use dioxus::prelude::*;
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
    let mut query = use_signal(String::new);
    let mut editing = use_signal(|| None::<Option<u16>>);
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
                    ActionButton { action: Action::Add, label: tr("meetings-talks-add"), onclick: move |_| editing.set(Some(None)) }
                }
            },
            StickyBar {
                TextInput { kind: InputKind::Search, value: query(), icon: Icon::Search, placeholder: tr("meetings-talks-search"), oninput: move |v| query.set(v) }
                Text { tone: TextTone::Small, {tr!("common-of-total", shown = rows.len(), total = total)} }
            }
            if entries.is_empty() {
                EmptyState { icon: Icon::PublicTalk, title: tr("meetings-talks-no-match"), description: tr("meetings-talks-no-match-help") }
            } else {
                Card {
                    ItemList { items: entries, on_select: move |i: usize| if planner { editing.set(ids.get(i).map(|n| Some(*n))) } }
                }
            }
            Text { tone: TextTone::Small, {tr("meetings-talks-list-help")} }
        }
        if let Some(n) = editing() {
            TalkTitleDialog { key: "{n:?}", number: n, onclose: move |_| editing.set(None) }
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
