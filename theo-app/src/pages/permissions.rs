//! *Users › Permissions*: what each account may see and change in the app. Only people who joined
//! the app (a linked account) are listed. Rules: `docs/model/m02-users-and-access.md`.

use crate::access::{preset, Access, Level, ADMIN_ONLY_PAGES, PRESETS};
use crate::people::{self, AccountLink, Person};
use crate::state::{use_app_state, StorageMode};
use crate::{nav, Route};
use dioxus::prelude::*;
use theo_ui::*;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`

fn username(p: &Person) -> String {
    match &p.account {
        AccountLink::Linked { username } => format!("@{username}"),
        _ => String::new(),
    }
}

/// `/app/users/permissions`
#[component]
pub fn PermissionsPage() -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let congregation = state.active_congregation();
    let local = congregation.as_ref().is_some_and(|c| c.mode == StorageMode::Local);
    let name = congregation.map(|c| c.name).unwrap_or_default();
    let mut query = use_signal(String::new);

    let tokens: Vec<String> = people::fold(&query()).split_whitespace().map(str::to_string).collect();
    let mut accounts: Vec<&Person> = dir.accounts();
    accounts.sort_by_cached_key(|p| (!dir.is_owner(p.id), people::fold(&p.display_name(&prefs))));
    let total = accounts.len();
    let shown: Vec<&Person> = accounts
        .into_iter()
        .filter(|p| {
            let hay = people::fold(&format!("{} {} {}", p.first_name, p.last_name, username(p)));
            tokens.iter().all(|t| hay.contains(t.as_str()))
        })
        .collect();
    let invited = dir.people.iter().filter(|p| matches!(p.account, AccountLink::Invited { .. })).count();
    let without = dir.people.iter().filter(|p| p.moved_away.is_none() && p.account == AccountLink::None).count();
    let subtitle = theo_i18n::tr!("settings-permissions-subtitle", congregation = name.as_str());
    let listed = theo_i18n::tr!("settings-permissions-listed", invited = invited, without = without);
    let summary = theo_i18n::tr!("settings-accounts-count", shown = shown.len(), total = total);

    rsx! {
        Page {
            title: tr("settings-permissions"),
            subtitle,
            if local {
                Alert { tone: Tone::Info, title: tr("settings-permissions-local-title"),
                    {tr("settings-permissions-local")}
                }
            } else {
                Text { tone: TextTone::Muted, "{listed}" }
                StickyBar {
                    FilterBar {
                        query: query(),
                        on_query: move |q| query.set(q),
                        search_placeholder: tr("settings-permissions-search"),
                        facets: Vec::new(),
                        selected: FilterSelection::new(),
                        on_select: move |_| {},
                        summary,
                    }
                }
                if total == 0 {
                    EmptyState { icon: Icon::Invitation, title: tr("settings-nobody-joined"), description: tr("settings-nobody-joined-help") }
                } else {
                    Grid { cols: 3, gap: Gap::Sm,
                        for p in shown.iter() {
                            {
                                let id = p.id;
                                let access = dir.access(id);
                                let mut tags = vec![Tag::new(access.summary(), if access.admin { Tone::Info } else { Tone::Neutral }).with_icon(Icon::Permission)];
                                if dir.is_owner(id) {
                                    tags.push(Tag::new(tr("settings-created-congregation"), Tone::Neutral));
                                }
                                let title = p.display_name(&prefs);
                                rsx! {
                                    RecordCard {
                                        key: "{id}",
                                        title: title.clone(),
                                        avatar: title,
                                        subtitle: username(p),
                                        tags,
                                        onclick: move |_| { navigator.push(Route::PermissionsDetail { id }); },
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

/// `/app/users/permissions/:id`
#[component]
pub fn PermissionsDetail(id: u32) -> Element {
    rsx! { PermissionsEditor { key: "{id}", id } }
}

#[component]
fn PermissionsEditor(id: u32) -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut draft = use_signal(|| dir.access(id));
    let mut chosen_preset = use_signal(String::new);
    let back = (tr("settings-permissions"), EventHandler::new(move |_| { navigator.push(Route::PermissionsPage {}); }));
    let Some(p) = dir.person(id).cloned() else {
        return rsx! { Page { title: tr("settings-not-found"), back, EmptyState { icon: Icon::Search, title: tr("settings-person-not-found") } } };
    };
    if !dir.has_account(id) {
        return rsx! {
            Page { title: p.display_name(&prefs), back,
                EmptyState {
                    icon: Icon::Permission,
                    title: tr("settings-no-account"),
                    description: tr("settings-no-account-help"),
                }
            }
        };
    }
    let owner = dir.is_owner(id);
    let d = draft();
    let sections: Vec<NavEntry> = nav::sections().into_iter().filter(|s| !s.children.is_empty()).collect();
    let save = move |_| {
        let a = draft();
        let actor = state.account().map(|x| x.display_name).unwrap_or_default();
        match state.update_directory(|dir| dir.set_access(id, a, &actor)) {
            Ok(()) if state.manages_cloud() => {
                // Cloud: what the server lets them write, and the keys of what they now read.
                spawn(async move {
                    match state.sync_member(id).await {
                        Ok(()) => toaster.success(tr("settings-permissions-saved")),
                        Err(e) => toaster.error(theo_i18n::tr!("settings-permissions-not-synced", error = e)),
                    }
                });
            }
            Ok(()) => toaster.success(tr("settings-permissions-saved")),
            Err(e) => toaster.error(e),
        }
    };

    rsx! {
        Page {
            title: p.display_name(&prefs),
            subtitle: theo_i18n::tr!("settings-permissions-of", username = username(&p)),
            back,
            Form {
                onsubmit: save,
                floating_save: true,
                actions: rsx! {
                    ActionButton { action: Action::Cancel, onclick: move |_| { navigator.push(Route::PermissionsPage {}); } }
                    ActionButton { action: Action::Save, kind: ButtonKind::Submit }
                },
                if !owner {
                    Card { title: tr("settings-start-from-preset"), icon: Icon::Magic,
                        Field {
                            label: tr("settings-preset"),
                            help: preset(&chosen_preset()).map(|p| theo_i18n::tr!("settings-preset-chosen-help", description = p.description())).unwrap_or_else(|| tr("settings-preset-help")),
                            Select {
                                value: chosen_preset(),
                                options: std::iter::once(SelectOption::new("", tr("settings-choose-preset"))).chain(PRESETS.iter().map(|p| SelectOption::new(p.id, p.label()))).collect(),
                                onchange: move |v: String| {
                                    if let Some(p) = preset(&v) {
                                        draft.set((p.access)());
                                    }
                                    chosen_preset.set(v);
                                },
                            }
                        }
                    }
                }
                Card { title: tr("settings-administrator"), icon: Icon::Shield,
                    if owner {
                        Text { tone: TextTone::Muted, {tr("settings-owner-admin")} }
                    } else {
                        Switch {
                            checked: d.admin,
                            label: tr("settings-administrator"),
                            description: tr("settings-administrator-help"),
                            onchange: move |v| draft.write().admin = v,
                        }
                    }
                }
                if !d.admin {
                    Card { title: tr("settings-groups-and-reports"), icon: Icon::Group,
                        Switch {
                            checked: d.own_group_read,
                            label: tr("settings-own-group-read"),
                            description: tr("settings-own-group-read-help"),
                            onchange: move |v| draft.write().own_group_read = v,
                        }
                        Switch {
                            checked: d.all_groups_read,
                            label: tr("settings-all-groups-read"),
                            description: tr("settings-all-groups-read-help"),
                            onchange: move |v| draft.write().all_groups_read = v,
                        }
                        Switch {
                            checked: d.own_group_reports,
                            label: tr("settings-own-group-reports"),
                            description: tr("settings-own-group-reports-help"),
                            onchange: move |v| draft.write().own_group_reports = v,
                        }
                    }
                    Card { title: tr("common-territories"), icon: Icon::Map,
                        Switch {
                            checked: d.own_territories,
                            label: tr("settings-own-territories"),
                            description: tr("settings-own-territories-help"),
                            onchange: move |v| draft.write().own_territories = v,
                        }
                    }
                    for s in sections {
                        Card { key: "{s.id}", title: "{s.label}", icon: s.icon,
                            Grid { cols: 2, gap: Gap::Md,
                                for page in s.children.iter().filter(|c| !ADMIN_ONLY_PAGES.contains(&format!("{}/{}", s.id, c.id).as_str())) {
                                    {
                                        let key = format!("{}/{}", s.id, page.id);
                                        let level = d.level(&key);
                                        let k2 = key.clone();
                                        rsx! {
                                            Field { key: "{key}", label: page.label.clone(),
                                                Segmented {
                                                    value: level.value(),
                                                    options: vec![
                                                        Segment { value: "none".into(), label: tr("settings-option-no-access"), icon: None },
                                                        Segment { value: "read".into(), label: tr("settings-option-read"), icon: Some(Icon::Show) },
                                                        Segment { value: "write".into(), label: tr("settings-option-write"), icon: Some(Icon::Edit) },
                                                    ],
                                                    onchange: move |v: String| { draft.write().pages.insert(k2.clone(), Level::parse(&v)); },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    {
                        let level = d.level("settings");
                        rsx! {
                            Card { title: tr("common-congregation"), icon: Icon::Congregation,
                                Field { label: tr("common-settings"), help: tr("settings-settings-permission-help"),
                                    Segmented {
                                        value: level.value(),
                                        options: vec![
                                            Segment { value: "none".into(), label: tr("settings-option-no-access"), icon: None },
                                            Segment { value: "read".into(), label: tr("settings-option-read"), icon: Some(Icon::Show) },
                                            Segment { value: "write".into(), label: tr("settings-option-write"), icon: Some(Icon::Edit) },
                                        ],
                                        onchange: move |v: String| { draft.write().pages.insert("settings".into(), Level::parse(&v)); },
                                    }
                                }
                            }
                        }
                    }
                    Text { tone: TextTone::Small, {tr("settings-permissions-footnote")} }
                }
            }
        }
    }
}

/// Summary used by the person page's account card.
pub(super) fn access_summary(access: &Access) -> String {
    access.summary()
}
