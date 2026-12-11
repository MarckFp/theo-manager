//! *Users › All users*: the list with filters and export, and the person page (new and edit).
//! Behaviour: `docs/model/m01-people.md` in the meta repo.

use crate::people::LabelTone as _;
use crate::export::{self, Format, Table};
use crate::people::{
    self, AccountLink, Activity, Appointment, Directory, Gender, GroupRole, Person, PersonDraft, PublisherType,
    RelationKind,
};
use crate::prefs::{self, Preferences};
use crate::state::{use_app_state, StorageMode};
use crate::{platform, Route};
use dioxus::prelude::*;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_i18n::tr;

// ---------------------------------------------------------------------------------------------
// List
// ---------------------------------------------------------------------------------------------

/// Labels on a person's card.
fn tags(dir: &Directory, p: &Person) -> Vec<Tag> {
    let ty = p.publisher_type;
    let mut t = vec![Tag::new(ty.label(), if ty.is_pioneer() { Tone::Info } else { Tone::Neutral })];
    if p.moved_away.is_some() {
        t.push(Tag::new(tr("common-moved-away"), Tone::Neutral).with_icon(Icon::MovedAway));
        return t;
    }
    if let Some(a) = p.appointment {
        t.push(Tag::new(a.label(), Tone::Success).with_icon(Icon::Privilege));
    }
    if dir.family_of(p.id).is_some_and(|f| f.head == p.id) {
        t.push(Tag::new(tr("common-family-head"), Tone::Info).with_icon(Icon::FamilyHead));
    }
    if p.anointed {
        t.push(Tag::new(tr("common-anointed"), Tone::Neutral).with_icon(Icon::Sparkles));
    }
    if p.infirm {
        t.push(Tag::new(tr("common-infirm"), Tone::Neutral).with_icon(Icon::Infirm));
    }
    match dir.activity(p) {
        Some(Activity::Irregular) => t.push(Tag::new(Activity::Irregular.label(), Tone::Warning).with_icon(Icon::Warning)),
        Some(Activity::Inactive) => t.push(Tag::new(Activity::Inactive.label(), Tone::Error).with_icon(Icon::Error)),
        _ => {}
    }
    t.extend(label_tags(dir, p));
    t
}

/// The labels of a person as coloured tags.
fn label_tags(dir: &Directory, p: &Person) -> Vec<Tag> {
    p.labels.iter().filter_map(|id| dir.label(*id)).map(|l| Tag::new(l.name.clone(), l.color.tone()).with_icon(Icon::Tag)).collect()
}

/// "Age: 23.5 years" for a date field (`id`: the text, with `$years`), or nothing when the date
/// is empty or invalid.
fn years_text(iso: &str, id: &str) -> Option<String> {
    let years = people::parse_date(iso).and_then(crate::prefs::years_since)?;
    let mut shown = format!("{years:.1}");
    if theo_i18n::language() != "en" {
        shown = shown.replace('.', ",");
    }
    Some(theo_i18n::tr!(id, years = shown))
}

/// A stored `YYYY-MM-DD` date in the user's date format.
fn show_date(prefs: &Preferences, iso: &str) -> String {
    people::parse_date(iso).map(|d| prefs.format_date(d)).unwrap_or_else(|| iso.to_string())
}

/// "North · Overseer"… under the name (family head is a tag).
fn card_subtitle(dir: &Directory, p: &Person, prefs: &Preferences) -> Option<String> {
    if let Some(d) = &p.moved_away {
        return Some(theo_i18n::tr!("users-card-moved", moved = show_date(prefs, d), removed = show_date(prefs, &people::removal_date(d))));
    }
    let parts: Vec<String> = dir
        .groups_of(p.id)
        .into_iter()
        .map(|(g, role)| match role {
            GroupRole::Overseer => format!("{} · {}", g.name, tr("common-group-overseer")),
            GroupRole::Assistant => format!("{} · {}", g.name, tr("common-group-assistant")),
            GroupRole::Member => g.name.clone(),
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

fn group_names(dir: &Directory, n: u32) -> String {
    dir.groups_of(n).iter().map(|(g, _)| g.name.clone()).collect::<Vec<_>>().join(", ")
}

/// The export table. CSV gets every field; DOCX and PDF a printable list.
fn export_table(dir: &Directory, list: &[Person], prefs: &Preferences, format: Format, filters: String, congregation: &str) -> Table {
    let s = |o: &Option<String>| o.clone().unwrap_or_default();
    let yes = |b: bool| tr(if b { "common-yes" } else { "common-no" });
    let title = format!("{congregation} · {}", tr("users-all-users"));
    if format == Format::Csv {
        let columns = [
            "common-first-name", "common-last-name", "common-gender", "users-birthday", "common-email", "common-telephone",
            "common-mobile-phone", "users-baptism-date", "common-type", "common-infirm", "users-pioneer-number", "common-appointment",
            "common-anointed", "users-address-line-1", "users-address-line-2", "users-postal-code", "users-city", "users-consent-date",
            "common-notes", "common-field-service-group", "common-family-head", "common-activity", "common-moved-away", "common-labels",
            "users-emergency-contacts",
        ];
        let rows = list
            .iter()
            .map(|p| {
                let head = dir.family_of(p.id).and_then(|f| dir.person(f.head)).map(|h| h.display_name(prefs)).unwrap_or_default();
                vec![
                    p.first_name.clone(),
                    p.last_name.clone(),
                    p.gender.label(),
                    s(&p.birthday),
                    s(&p.email),
                    s(&p.telephone),
                    s(&p.mobile_phone),
                    s(&p.baptism_date),
                    p.publisher_type.label(),
                    yes(p.infirm),
                    s(&p.pioneer_number),
                    p.appointment.map(|a| a.label()).unwrap_or_default(),
                    yes(p.anointed),
                    s(&p.address_line_1),
                    s(&p.address_line_2),
                    s(&p.postal_code),
                    s(&p.city),
                    s(&p.consent_date),
                    s(&p.notes),
                    group_names(dir, p.id),
                    head,
                    dir.activity(p).map(|a| a.label()).unwrap_or_default(),
                    s(&p.moved_away),
                    p.labels.iter().filter_map(|id| dir.label(*id)).map(|l| l.name.clone()).collect::<Vec<_>>().join(", "),
                    p.emergency_contacts
                        .iter()
                        .map(|c| {
                            let phone = c.mobile_phone.clone().or_else(|| c.telephone.clone()).unwrap_or_default();
                            if phone.is_empty() { c.name() } else { format!("{} ({phone})", c.name()) }
                        })
                        .collect::<Vec<_>>()
                        .join("; "),
                ]
            })
            .collect();
        return Table { title, subtitle: filters, columns: columns.iter().map(|c| tr(c)).collect(), widths: vec![1.0; columns.len()], rows };
    }
    let rows = list
        .iter()
        .map(|p| {
            vec![
                p.display_name(prefs),
                p.publisher_type.label(),
                p.appointment.map(|a| a.label()).unwrap_or_default(),
                group_names(dir, p.id),
                s(&p.mobile_phone),
                s(&p.email),
            ]
        })
        .collect();
    let (y, m, d) = prefs::today();
    Table {
        title,
        subtitle: theo_i18n::tr!("users-export-subtitle", filters = filters, count = list.len(), date = prefs.format_date((y, m, d))),
        columns: ["common-name", "common-type", "common-appointment", "common-group", "common-mobile-phone", "common-email"].iter().map(|c| tr(c)).collect(),
        widths: vec![2.2, 2.1, 1.5, 1.0, 1.7, 2.6],
        rows,
    }
}

/// The export menu of every list page (same entries, same warning: R-066).
#[component]
pub(super) fn ExportMenu(csv_description: String, onselect: EventHandler<String>) -> Element {
    rsx! {
        MenuButton {
            label: Action::Export.label(),
            icon: Icon::Download,
            note: tr("users-export-note"),
            items: vec![
                MenuItem::new("pdf", "PDF", Icon::FilePdf).with_description(tr("users-export-pdf-help")),
                MenuItem::new("docx", "Word (DOCX)", Icon::FileDocx).with_description(tr("users-export-docx-help")),
                MenuItem::new("csv", "CSV", Icon::FileCsv).with_description(csv_description),
            ],
            onselect: move |id| onselect.call(id),
        }
    }
}

/// Renders and saves an export, then tells the user where it went.
pub(super) fn save_export(table: &Table, format: Format, congregation: &str, what: &str, toaster: Toaster) {
    let bytes = export::render(table, format);
    let name = format!("{}-{what}.{}", people::fold(congregation).replace(' ', "-"), format.extension());
    match platform::save_file(&name, format.mime(), &bytes) {
        Ok(msg) => toaster.success(msg),
        Err(msg) => toaster.error(msg),
    }
}

/// The tabs of All users: people and families.
#[component]
pub(super) fn UsersTabs() -> Element {
    let mut state = use_app_state();
    rsx! {
        Segmented {
            value: (state.users_tab)(),
            options: vec![
                Segment { value: "people".into(), label: tr("common-people"), icon: Some(Icon::Users) },
                Segment { value: "families".into(), label: tr("common-families"), icon: Some(Icon::Family) },
            ],
            onchange: move |v: String| state.users_tab.set(v),
        }
    }
}

/// `/app/users/all`: the People tab, or the Families tab.
#[component]
pub fn UserList() -> Element {
    let state = use_app_state();
    if (state.users_tab)() == "families" {
        rsx! { super::families::FamiliesTab {} }
    } else {
        rsx! { PeopleTab {} }
    }
}

#[component]
fn PeopleTab() -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let query = (state.user_query)();
    let sel = (state.user_filters)();
    let list: Vec<Person> = people::filtered(&dir, &query, &sel, &prefs).into_iter().cloned().collect();
    let facets = people::facets(&dir, &query, &sel);
    let total = dir.people.len();
    let summary = theo_i18n::tr!("users-count", shown = list.len(), total = total);
    let me = state.me();
    let cards: Vec<(u32, String, Option<String>, Vec<Tag>)> = list
        .iter()
        .map(|p| {
            let mut t = tags(&dir, p);
            if Some(p.id) == me {
                t.insert(0, Tag::new(tr("users-you"), Tone::Info).with_icon(Icon::User));
            }
            (p.id, p.display_name(&prefs), card_subtitle(&dir, p, &prefs), t)
        })
        .collect();
    let mut managing = use_signal(|| false);

    let on_export = {
        let (dir, list, prefs, congregation) = (dir.clone(), list.clone(), state.report_preferences(), congregation.clone());
        move |id: String| {
            let Some(format) = Format::parse(&id) else { return };
            if list.is_empty() {
                toaster.error(tr("users-export-nothing"));
                return;
            }
            let filters = people::describe(&dir, &(state.user_query)(), &(state.user_filters)());
            let table = export_table(&dir, &list, &prefs, format, filters, &congregation);
            save_export(&table, format, &congregation, "users", toaster);
        }
    };

    rsx! {
        Page {
            title: tr("users-all-users"),
            subtitle: theo_i18n::tr!("users-all-users-subtitle", congregation = &congregation),
            actions: rsx! {
                ActionButton { action: Action::ManageLabels, onclick: move |_| managing.set(true) }
                ExportMenu { csv_description: tr("users-export-csv-help"), onselect: on_export }
                ActionButton { action: Action::Add, label: tr("users-add-user"), onclick: move |_| { navigator.push(Route::UserNew {}); } }
            },
            if total == 0 {
                StickyBar { UsersTabs {} }
                EmptyState {
                    icon: Icon::Users,
                    title: tr("users-empty-title"),
                    description: theo_i18n::tr!("users-empty-description", congregation = &congregation),
                    action: rsx! { ActionButton { action: Action::Add, label: tr("users-add-user"), onclick: move |_| { navigator.push(Route::UserNew {}); } } },
                }
            } else {
                StickyBar {
                    UsersTabs {}
                    FilterBar {
                        query,
                        on_query: move |v| state.user_query.set(v),
                        search_placeholder: tr("common-search-by-name"),
                        facets,
                        selected: sel,
                        on_select: move |s| state.user_filters.set(s),
                        summary,
                        defaults: people::default_filters(),
                    }
                }
                if cards.is_empty() {
                    EmptyState {
                        icon: Icon::Search,
                        title: tr("users-no-match"),
                        description: tr("common-nothing-matches-help"),
                        action: rsx! {
                            ActionButton {
                                action: Action::ClearFilters,
                                onclick: move |_| {
                                    state.user_query.set(String::new());
                                    state.user_filters.set(people::default_filters());
                                },
                            }
                        },
                    }
                } else {
                    Grid { cols: 3, gap: Gap::Sm,
                        for (n, name, subtitle, tags) in cards {
                            RecordCard {
                                key: "{n}",
                                title: name.clone(),
                                avatar: name,
                                subtitle,
                                tags,
                                onclick: move |_| { navigator.push(Route::UserDetail { id: n }); },
                            }
                        }
                    }
                }
            }
        }
        if managing() {
            super::person_extras::ManageLabelsDialog { onclose: move |_| managing.set(false) }
        }
    }
}

/// `/app/users/moved-away`: people who moved away, kept for 1 year (m01-people.md).
#[component]
pub fn MovedAway() -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut query = use_signal(String::new);
    let mut sel = use_signal(FilterSelection::new);
    let pool = people::moved_away(&dir);
    let total = pool.len();
    // The All users filters that still mean something after a move (no status, group or activity).
    let defs = people::standard_facets(
        &dir,
        &[
            people::FACET_LABELS,
            people::FACET_TYPE,
            people::FACET_APPOINTMENT,
            people::FACET_GENDER,
            people::FACET_ANOINTED,
            people::FACET_CONSENT,
            people::FACET_EMERGENCY,
        ],
    );
    let facets = people::facets_for(&dir, &pool, &query(), &sel(), defs, &[]);
    let mut list: Vec<&Person> = people::filter_pool(&dir, &pool, &query(), &sel(), &[], &prefs);
    list.sort_by(|a, b| b.moved_away.cmp(&a.moved_away));
    let cards: Vec<(u32, String, Option<String>, Vec<Tag>)> =
        list.iter().map(|p| (p.id, p.display_name(&prefs), card_subtitle(&dir, p, &prefs), tags(&dir, p))).collect();
    rsx! {
        Page {
            title: tr("common-moved-away"),
            subtitle: tr("users-moved-away-subtitle"),
            if total == 0 {
                EmptyState {
                    icon: Icon::MovedAway,
                    title: tr("users-moved-away-empty-title"),
                    description: tr("users-moved-away-empty-description"),
                }
            } else {
                StickyBar {
                    FilterBar {
                        query: query(),
                        on_query: move |v| query.set(v),
                        search_placeholder: tr("common-search-by-name"),
                        facets,
                        selected: sel(),
                        on_select: move |v| sel.set(v),
                        summary: theo_i18n::tr!("users-people-of-total", shown = cards.len(), total = total),
                    }
                }
                Grid { cols: 3, gap: Gap::Sm,
                    for (n, name, subtitle, tags) in cards {
                        RecordCard {
                            key: "{n}",
                            title: name.clone(),
                            avatar: name,
                            subtitle,
                            tags,
                            onclick: move |_| { navigator.push(Route::UserDetail { id: n }); },
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Person page
// ---------------------------------------------------------------------------------------------

/// `/app/users/all/new`
#[component]
pub fn UserNew() -> Element {
    rsx! { PersonEditor { id: None } }
}

/// `/app/users/all/:id`
#[component]
pub fn UserDetail(id: u32) -> Element {
    rsx! { PersonEditor { key: "{id}", id: Some(id) } }
}

fn options(pairs: &[(&str, String)]) -> Vec<SelectOption> {
    pairs.iter().map(|(v, l)| SelectOption::new(*v, l.clone())).collect()
}

/// Full access, then the permission presets (M-02).
fn invite_options() -> Vec<SelectOption> {
    let mut out = vec![SelectOption::new("admin", tr("users-invite-admin-option"))];
    out.extend(crate::access::PRESETS.iter().rev().map(|p| SelectOption::new(p.id, format!("{}: {}", p.label, p.description))));
    out
}

/// The current month (a type starts at the latest in it).
fn this_month() -> (i32, u32) {
    let (y, m, _) = crate::prefs::today();
    (y, m)
}

/// The "Type since" field of an existing person: shown when the type is being changed, or when it
/// changed before. (previous type, month the current one started.)
fn type_since_view(existing: Option<&Person>, d: &PersonDraft) -> Option<(String, (i32, u32))> {
    let p = existing?;
    let ty = PublisherType::parse(&d.publisher_type)?;
    let since = crate::people::parse_month(&d.type_since).or(p.type_since()).unwrap_or_else(this_month);
    let previous = if p.publisher_type != ty {
        p.publisher_type
    } else {
        // The type before the current stretch.
        let before = crate::reports::shift(since, -1);
        let prev = p.type_in(before);
        if prev == ty {
            return None;
        }
        prev
    };
    Some((previous.label().to_string(), since))
}

/// What a save also changes (values that no longer apply, roles and privileges that are lost).
/// "overseer of North" and the like: the group roles of a person.
fn leads_of(dir: &Directory, id: Option<u32>) -> Vec<String> {
    id
        .map(|n| {
            dir.groups_of(n)
                .into_iter()
                .filter_map(|(g, r)| match r {
                    GroupRole::Overseer => Some(theo_i18n::tr!("users-lead-overseer-of", group = &g.name)),
                    GroupRole::Assistant => Some(theo_i18n::tr!("users-lead-assistant-of", group = &g.name)),
                    GroupRole::Member => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn cleanup_for(dir: &Directory, id: Option<u32>, d: &PersonDraft) -> Vec<String> {
    let leads = leads_of(dir, id);
    let mut cleanup = d.cleanup_notes(&leads);
    if let (Some(n), Some(g)) = (id, people::Gender::parse(&d.gender)) {
        let lost = dir.privileges_lost(n, d.ty(), g);
        if !lost.is_empty() {
            let names: Vec<String> = lost.iter().map(|x| x.full_label()).collect();
            cleanup.push(theo_i18n::tr!("users-cleanup-privileges", count = lost.len(), names = names.join(", ")));
        }
    }
    cleanup
}

#[component]
fn PersonEditor(id: Option<u32>) -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let cloud = state.active_congregation().is_some_and(|c| matches!(c.mode, StorageMode::Cloud { .. }));
    let existing = id.and_then(|n| dir.person(n).cloned());

    let mut draft = use_signal(|| existing.as_ref().map(|p| PersonDraft::from_person(p, &dir)).unwrap_or_default());
    let mut errors = use_signal(Vec::<(&'static str, String)>::new);
    let mut confirm_delete = use_signal(|| false);
    let mut invite_open = use_signal(|| false);
    let mut invite_preset = use_signal(|| "publisher".to_string());
    let mut invite_link = use_signal(|| None::<String>);
    let mut invite_busy = use_signal(|| false);
    let mut invite_error = use_signal(|| None::<String>);
    let mut revoke_busy = use_signal(|| false);
    let mut remove_open = use_signal(|| false);
    let mut remove_busy = use_signal(|| false);
    let mut remove_error = use_signal(|| None::<String>);
    // Their role on the server (asked when the dialog opens): full access needs a new password.
    let mut remove_role = use_signal(|| None::<String>);
    let mut new_password = use_signal(crate::password::generate);
    let manages = state.manages_cloud();
    let invite_states = state.invite_states.read().clone();
    // Real invites need a stored Cloud congregation; the demo makes sample links.
    let real_invites = cloud && state.active_congregation().is_some_and(|c| c.stored);
    let mut move_open = use_signal(|| false);
    let mut move_date = use_signal(people::today_iso);
    let mut move_family = use_signal(|| true);
    let mut move_error = use_signal(|| None::<String>);
    let moved = existing.as_ref().and_then(|p| p.moved_away.clone());

    let back = if moved.is_some() {
        (tr("common-moved-away"), EventHandler::new(move |_| { navigator.push(Route::MovedAway {}); }))
    } else {
        (tr("users-all-users"), EventHandler::new(move |_| { navigator.push(Route::UserList {}); }))
    };
    if id.is_some() && existing.is_none() {
        return rsx! {
            Page { title: tr("users-not-found-title"), back,
                EmptyState { icon: Icon::Search, title: tr("users-not-found-heading"), description: tr("users-not-found-description") }
            }
        };
    }

    // Existing people save as you type (like the cards next to the form). A change that also
    // removes something (privileges, roles, values that no longer apply) waits for "Apply".
    let mut saved = use_signal(|| draft.peek().clone());
    use_effect(move || {
        let d = draft();
        let Some(n) = id else { return };
        if d == *saved.peek() {
            return;
        }
        // Check before writing: a write, even a failed save, would run this effect again.
        let invalid = d.validate();
        if !invalid.is_empty() {
            errors.set(invalid);
            return;
        }
        let dir = state.directory();
        if !cleanup_for(&dir, id, &d).is_empty() {
            return;
        }
        match state.update_directory(|dir| dir.save(Some(n), &d)) {
            Ok(_) => {
                errors.set(Vec::new());
                saved.set(d);
            }
            Err(e) => errors.set(e),
        }
    });

    let d = draft();
    let ty = d.ty();
    let err = move |f: &str| errors.read().iter().find(|(k, _)| *k == f).map(|(_, m)| m.clone());
    let cleanup = cleanup_for(&dir, id, &d);
    let leads = leads_of(&dir, id);
    let unsaved_errors = id.is_some() && !errors.read().is_empty();
    let name = existing.as_ref().map(|p| p.display_name(&prefs));
    let title = name.clone().unwrap_or_else(|| tr("users-new-title"));
    let subtitle = match &existing {
        Some(p) => p.publisher_type.label(),
        None => tr("users-new-subtitle"),
    };

    let type_options: Vec<SelectOption> = PublisherType::ALL.iter().map(|t| SelectOption::new(t.value(), t.label())).collect();
    let mut group_options = vec![SelectOption::new("", tr("common-no-group"))];
    group_options.extend(dir.groups.iter().map(|g| SelectOption::new(g.id.to_string(), g.name.clone())));

    let mut save = move |_: ()| {
        let d = draft();
        match state.update_directory(|dir| dir.save(id, &d)) {
            Ok(n) => {
                errors.set(Vec::new());
                if id.is_none() {
                    toaster.success(tr("users-added"));
                    navigator.replace(Route::UserDetail { id: n });
                } else {
                    toaster.success(tr("common-changes-saved"));
                    let dir = state.directory();
                    if let Some(p) = dir.person(n) {
                        let fresh = PersonDraft::from_person(p, &dir);
                        saved.set(fresh.clone());
                        draft.set(fresh);
                    }
                }
            }
            Err(e) => {
                errors.set(e);
                toaster.error(tr("users-check-fields"));
            }
        }
    };

    let form_actions = if id.is_none() {
        rsx! {
            ActionButton { action: Action::Cancel, onclick: move |_| { navigator.push(Route::UserList {}); } }
            ActionButton { action: Action::Save, kind: ButtonKind::Submit }
        }
    } else {
        rsx! {
            Text { tone: TextTone::Small, {tr("users-autosave")} }
        }
    };
    let delete_consequences = id.map(|n| dir.delete_consequences(n, &prefs)).unwrap_or_default();
    // Deleting yourself removes your access to the congregation. Not possible on a Local
    // congregation (one user) or for the only administrator.
    let is_me = id.is_some() && id == state.me();
    // An administrator can see the app as this person sees it (to check their permissions).
    let can_view_as = id.is_some() && !is_me && moved.is_none() && state.impersonating.read().is_none() && state.really_admin();
    let local = state.active_congregation().is_some_and(|c| matches!(c.mode, StorageMode::Local));
    let admins = dir.accounts().iter().filter(|p| dir.access(p.id).admin).count();
    let self_block: Option<String> = if !is_me {
        None
    } else if local {
        Some(tr("users-delete-self-local"))
    } else if state.i_am_admin() && admins <= 1 {
        Some(tr("users-delete-self-only-admin"))
    } else {
        None
    };
    // In a Cloud congregation, someone with an account must lose it before they leave the data.
    let account_block = id.filter(|_| !is_me).and_then(|n| state.account_still_member(&[n]));
    let congregation_name = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let delete_name = name.clone().unwrap_or_default();
    let invite_name = name.clone().unwrap_or_default();
    let move_name = name.clone().unwrap_or_default();
    let back_name = name.clone().unwrap_or_default();
    let family_names: Vec<String> = id
        .map(|n| dir.family_to_move(n).into_iter().filter_map(|m| dir.person(m)).map(|p| p.display_name(&prefs)).collect())
        .unwrap_or_default();
    let move_consequences = id.map(|n| dir.move_away_consequences(n, move_family() && !family_names.is_empty(), &prefs)).unwrap_or_default();
    let moved_banner = moved.as_ref().map(|d| (show_date(&prefs, d), show_date(&prefs, &people::removal_date(d))));

    rsx! {
        Page {
            title,
            subtitle,
            back,
            actions: rsx! {
                if id.is_some() {
                    if moved.is_some() {
                        ActionButton {
                            action: Action::MoveBack,
                            onclick: move |_| {
                                if let Some(n) = id {
                                    state.update_directory(|d| d.move_back(n));
                                    toaster.success(theo_i18n::tr!("users-moved-back", name = &back_name));
                                }
                            },
                        }
                    } else {
                        ActionButton { action: Action::MoveAway, onclick: move |_| { move_error.set(None); move_open.set(true); } }
                    }
                    if can_view_as {
                        ActionButton {
                            action: Action::ViewAs,
                            onclick: move |_| {
                                state.impersonate(id);
                                navigator.push(Route::Dashboard {});
                            },
                        }
                    }
                    ActionButton { action: Action::Delete, onclick: move |_| confirm_delete.set(true) }
                }
            },
            if let Some((on, removed)) = moved_banner {
                Alert { tone: Tone::Info, title: theo_i18n::tr!("users-moved-banner-title", date = &on),
                    {theo_i18n::tr!("users-moved-banner-text", date = &removed)}
                }
            }
            Split {
                main: rsx! {
                    Form {
                        onsubmit: move |_| if id.is_none() { save(()) },
                        floating_save: id.is_none(),
                        actions: form_actions,
                        Card { title: tr("users-card-personal"), icon: Icon::User,
                            Grid { cols: 2,
                                Field { label: tr("common-first-name"), required: true, error: err("first_name"),
                                    TextInput { value: d.first_name.clone(), autocomplete: "off", invalid: err("first_name").is_some(), oninput: move |v| draft.write().first_name = v }
                                }
                                Field { label: tr("common-last-name"), required: true, error: err("last_name"),
                                    TextInput { value: d.last_name.clone(), autocomplete: "off", invalid: err("last_name").is_some(), oninput: move |v| draft.write().last_name = v }
                                }
                                Field { label: tr("users-alias"), help: tr("users-alias-help"),
                                    TextInput { value: d.alias.clone(), autocomplete: "off", oninput: move |v| draft.write().alias = v }
                                }
                                Field { label: tr("common-gender"), required: true, error: err("gender"),
                                    Select {
                                        value: d.gender.clone(),
                                        invalid: err("gender").is_some(),
                                        options: options(&[("", tr("users-choose")), (Gender::Male.value(), Gender::Male.label()), (Gender::Female.value(), Gender::Female.label())]),
                                        onchange: move |v| draft.write().gender = v,
                                    }
                                }
                                Field { label: tr("users-birthday"), error: err("birthday"), help: years_text(&d.birthday, "users-age-years"),
                                    TextInput { kind: InputKind::Date, value: d.birthday.clone(), invalid: err("birthday").is_some(), oninput: move |v| draft.write().birthday = v }
                                }
                            }
                        }
                        Card { title: tr("users-card-contact"), icon: Icon::Phone,
                            Grid { cols: 2,
                                Field { label: tr("common-mobile-phone"),
                                    TextInput { kind: InputKind::Tel, value: d.mobile_phone.clone(), autocomplete: "off", oninput: move |v| draft.write().mobile_phone = v }
                                }
                                Field { label: tr("common-telephone"),
                                    TextInput { kind: InputKind::Tel, value: d.telephone.clone(), autocomplete: "off", oninput: move |v| draft.write().telephone = v }
                                }
                                Field { label: tr("common-email"), error: err("email"),
                                    TextInput { kind: InputKind::Email, value: d.email.clone(), autocomplete: "off", invalid: err("email").is_some(), oninput: move |v| draft.write().email = v }
                                }
                            }
                        }
                        Card { title: tr("common-address"), icon: Icon::Address,
                            Grid { cols: 2,
                                Field { label: tr("common-address"),
                                    TextInput { value: d.address_line_1.clone(), autocomplete: "off", oninput: move |v| draft.write().address_line_1 = v }
                                }
                                Field { label: tr("users-address-line-2"),
                                    TextInput { value: d.address_line_2.clone(), autocomplete: "off", oninput: move |v| draft.write().address_line_2 = v }
                                }
                                Field { label: tr("users-postal-code"),
                                    TextInput { value: d.postal_code.clone(), autocomplete: "off", oninput: move |v| draft.write().postal_code = v }
                                }
                                Field { label: tr("users-city"),
                                    TextInput { value: d.city.clone(), autocomplete: "off", oninput: move |v| draft.write().city = v }
                                }
                            }
                        }
                        Card { title: tr("common-congregation"), icon: Icon::Congregation,
                            Grid { cols: 2,
                                Field { label: tr("common-type"), required: true,
                                    Select { value: d.publisher_type.clone(), options: type_options, onchange: move |v| draft.write().publisher_type = v }
                                }
                                // Since when (existing people whose type changed): field service
                                // reports of the months before follow the previous type (D-52).
                                if let Some((previous, since)) = type_since_view(existing.as_ref(), &d) {
                                    Field { label: tr("users-type-since"), error: err("type_since"),
                                        help: theo_i18n::tr!("users-type-since-help", previous = &previous),
                                        MonthPicker {
                                            value: since,
                                            min: crate::reports::shift(this_month(), -12 * 10),
                                            max: this_month(),
                                            today: this_month(),
                                            full_width: true,
                                            onchange: move |(y, m): (i32, u32)| draft.write().type_since = format!("{y}-{m:02}"),
                                        }
                                    }
                                }
                                if ty.is_baptised() {
                                    Field { label: tr("users-baptism-date"), error: err("baptism_date"), help: years_text(&d.baptism_date, "users-baptised-years"),
                                        TextInput { kind: InputKind::Date, value: d.baptism_date.clone(), invalid: err("baptism_date").is_some(), oninput: move |v| draft.write().baptism_date = v }
                                    }
                                }
                                if ty.has_pioneer_number() {
                                    Field { label: tr("users-pioneer-number"),
                                        TextInput { value: d.pioneer_number.clone(), autocomplete: "off", oninput: move |v| draft.write().pioneer_number = v }
                                    }
                                }
                                if d.may_be_appointed() {
                                    Field { label: tr("common-appointment"),
                                        Select {
                                            value: d.appointment.clone(),
                                            options: options(&[("", tr("common-none")), (Appointment::Elder.value(), Appointment::Elder.label()), (Appointment::MinisterialServant.value(), Appointment::MinisterialServant.label())]),
                                            onchange: move |v| draft.write().appointment = v,
                                        }
                                    }
                                }
                                if ty.is_publisher() && moved.is_none() {
                                    Field {
                                        label: tr("common-field-service-group"),
                                        help: if leads.is_empty() { None } else { Some(theo_i18n::tr!("users-group-help-leads", roles = leads.join(&tr("users-list-and")))) },
                                        Select { value: d.group.clone(), options: group_options, onchange: move |v| draft.write().group = v }
                                    }
                                }
                            }
                            if !ty.is_publisher() {
                                Text { tone: TextTone::Small, {tr("users-group-only-publishers")} }
                            }
                            if ty.is_baptised() {
                                Switch { checked: d.anointed, label: tr("common-anointed"), onchange: move |v| draft.write().anointed = v }
                            }
                            // Only for those with a yearly hour goal: it frees them from it.
                            if ty.has_pioneer_number() {
                                Switch {
                                    checked: d.infirm,
                                    label: tr("common-infirm"),
                                    description: tr("users-infirm-help"),
                                    onchange: move |v| draft.write().infirm = v,
                                }
                            }
                        }
                        Card { title: tr("users-card-data-protection"), icon: Icon::Shield,
                            Grid { cols: 2,
                                Field { label: tr("users-consent-date-field"), error: err("consent_date"), help: tr("users-consent-date-help"),
                                    TextInput { kind: InputKind::Date, value: d.consent_date.clone(), invalid: err("consent_date").is_some(), oninput: move |v| draft.write().consent_date = v }
                                }
                            }
                            Field { label: tr("common-notes"), error: err("notes"), help: tr("users-notes-help"),
                                TextArea { value: d.notes.clone(), invalid: err("notes").is_some(), oninput: move |v| draft.write().notes = v }
                            }
                        }
                        if !cleanup.is_empty() {
                            Alert { tone: Tone::Warning, title: if id.is_some() { tr("users-cleanup-title-existing") } else { tr("users-cleanup-title-new") },
                                Stack { gap: Gap::Xs,
                                    for (i, c) in cleanup.iter().enumerate() {
                                        Text { key: "{i}", "{c}" }
                                    }
                                    if id.is_some() {
                                        Cluster { gap: Gap::Sm,
                                            ActionButton { action: Action::Apply, onclick: move |_| save(()) }
                                            ActionButton { action: Action::Undo, onclick: move |_| { errors.set(Vec::new()); draft.set(saved()); } }
                                        }
                                    }
                                }
                            }
                        }
                        if unsaved_errors {
                            Alert { tone: Tone::Error, title: tr("users-not-saved-title"),
                                {tr("users-not-saved-text")}
                            }
                        }
                    }
                },
                side: rsx! {
                    if let Some(p) = existing.clone() {
                        if p.publisher_type.is_publisher() && p.moved_away.is_none() {
                            super::reports::PersonReportsCard { person: p.id }
                        }
                        if p.moved_away.is_none() && p.publisher_type != PublisherType::Visitor {
                            super::privileges::PersonPrivilegesCard { person: p.id }
                        }
                        super::person_extras::LabelsCard { person: p.id }
                        FamilyCard { id: p.id }
                        super::person_extras::EmergencyContactsCard { person: p.id }
                        if is_me {
                            Card { title: tr("users-this-is-you"), icon: Icon::User,
                                Text { tone: TextTone::Muted, {tr("users-this-is-you-text")} }
                            }
                        }
                        if cloud && p.moved_away.is_none() {
                            AccountCard {
                                account: p.account.clone(),
                                person: p.id,
                                permissions: super::permissions::access_summary(&dir.access(p.id)),
                                busy: revoke_busy(),
                                invite_expires: match &p.account {
                                    AccountLink::Invited { invite, .. } => invite_states.get(invite).map(|s| (s.expired, s.expires.get(..10).unwrap_or(&s.expires).to_string())),
                                    _ => None,
                                },
                                can_remove: manages && !is_me && !dir.is_owner(p.id),
                                can_reset: manages && !is_me && !dir.is_owner(p.id),
                                on_remove: move |_| {
                                    let Some(n) = id else { return };
                                    remove_error.set(None);
                                    remove_role.set(None);
                                    new_password.set(crate::password::generate());
                                    remove_open.set(true);
                                    spawn(async move {
                                        let role = state.member_role(n).await;
                                        remove_role.set(Some(role.unwrap_or_else(|| "member".into())));
                                    });
                                },
                                on_invite: move |_| { invite_link.set(None); invite_error.set(None); invite_open.set(true); },
                                on_revoke: move |_| {
                                    let Some(n) = id else { return };
                                    revoke_busy.set(true);
                                    spawn(async move {
                                        let result = state.revoke_invite(n).await;
                                        revoke_busy.set(false);
                                        match result {
                                            Ok(()) => toaster.success(tr("users-invite-cancelled")),
                                            Err(e) => toaster.error(e),
                                        }
                                    });
                                },
                            }
                        }
                    } else {
                        Card { title: tr("users-after-saving"), icon: Icon::Info,
                            Text { tone: TextTone::Muted,
                                if cloud { {tr("users-after-saving-cloud")} } else { {tr("users-after-saving-local")} }
                            }
                        }
                    }
                },
            }
        }
        Dialog {
            open: move_open(),
            onclose: move |_| move_open.set(false),
            title: theo_i18n::tr!("users-move-title", name = &move_name),
            description: tr("users-move-description"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| move_open.set(false) }
                ActionButton {
                    action: Action::MoveAway,
                    variant: ButtonVariant::Primary,
                    onclick: move |_| {
                        let date = move_date();
                        if people::parse_date(&date).is_none() || date > people::today_iso() {
                            move_error.set(Some(tr("users-move-date-error")));
                            return;
                        }
                        if let Some(n) = id {
                            let with_family = move_family();
                            let mut leaving = vec![n];
                            if with_family {
                                leaving.extend(state.directory().family_to_move(n));
                            }
                            // Their accounts must end first, or they would keep access.
                            if let Some(reason) = state.account_still_member(&leaving) {
                                move_error.set(Some(reason));
                                return;
                            }
                            spawn(async move {
                                if let Err(e) = state.cancel_invites(&leaving).await {
                                    move_error.set(Some(theo_i18n::tr!("users-move-invite-error", error = e)));
                                    return;
                                }
                                state.update_directory(|d| d.move_away(n, &date, with_family));
                                move_open.set(false);
                                toaster.success(tr("users-moved-away-done"));
                            });
                        }
                    },
                }
            },
            Stack {
                Field { label: tr("users-move-date"), required: true, error: move_error(),
                    TextInput { kind: InputKind::Date, value: move_date(), oninput: move |v| move_date.set(v) }
                }
                if !family_names.is_empty() {
                    Switch {
                        checked: move_family(),
                        label: tr("users-move-family"),
                        description: theo_i18n::tr!("users-move-family-help", names = family_names.join(", ")),
                        onchange: move |v| move_family.set(v),
                    }
                }
                if !move_consequences.is_empty() {
                    Alert { tone: Tone::Warning, title: tr("users-move-consequences-title"),
                        Stack { gap: Gap::Xs,
                            for (i, c) in move_consequences.iter().enumerate() {
                                Text { key: "{i}", "{c}" }
                            }
                        }
                    }
                }
            }
        }
        if let Some(reason) = self_block {
            Dialog {
                open: confirm_delete(),
                onclose: move |_| confirm_delete.set(false),
                title: tr("users-delete-self-title"),
                actions: rsx! { ActionButton { action: Action::Done, onclick: move |_| confirm_delete.set(false) } },
                Alert { tone: Tone::Warning, "{reason}" }
            }
        } else if is_me {
            ConfirmDialog {
                open: confirm_delete(),
                title: theo_i18n::tr!("users-delete-self-confirm-title", congregation = &congregation_name),
                message: theo_i18n::tr!("users-delete-self-message", congregation = &congregation_name),
                confirm: Action::Delete,
                consequences: delete_consequences,
                oncancel: move |_| confirm_delete.set(false),
                onconfirm: move |_| {
                    if let Some(n) = id {
                        state.update_directory(|d| d.delete(n));
                        state.leave_congregation();
                        toaster.success(tr("users-left-congregation"));
                        navigator.replace(Route::Unlock {});
                    }
                },
            }
        } else if let Some(reason) = account_block.clone() {
            Dialog {
                open: confirm_delete(),
                onclose: move |_| confirm_delete.set(false),
                title: tr("users-remove-account-first"),
                actions: rsx! { ActionButton { action: Action::Done, onclick: move |_| confirm_delete.set(false) } },
                Alert { tone: Tone::Warning, "{reason}" }
            }
        } else {
            ConfirmDialog {
                open: confirm_delete(),
                title: theo_i18n::tr!("users-delete-title", name = &delete_name),
                message: tr("users-delete-message"),
                confirm: Action::Delete,
                consequences: delete_consequences,
                oncancel: move |_| confirm_delete.set(false),
                onconfirm: move |_| {
                    if let Some(n) = id {
                        let name = delete_name.clone();
                        spawn(async move {
                            if let Err(e) = state.cancel_invites(&[n]).await {
                                toaster.error(theo_i18n::tr!("users-delete-invite-error", error = e));
                                return;
                            }
                            state.update_directory(|d| d.delete(n));
                            toaster.success(theo_i18n::tr!("users-deleted", name = name));
                            navigator.replace(Route::UserList {});
                        });
                    }
                },
            }
        }
        Dialog {
            open: remove_open(),
            onclose: move |_| remove_open.set(false),
            title: theo_i18n::tr!("users-remove-account-title", name = &invite_name),
            description: tr("users-remove-account-description"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| remove_open.set(false) }
                ActionButton {
                    action: Action::Remove,
                    label: tr("users-remove-account"),
                    loading: remove_busy() || remove_role().is_none(),
                    onclick: move |_| {
                        let Some(n) = id else { return };
                        let full = remove_role().is_some_and(|r| r != "member");
                        let pw = full.then(|| new_password.read().clone());
                        remove_busy.set(true);
                        remove_error.set(None);
                        spawn(async move {
                            let result = state.remove_member(n, pw.as_deref()).await;
                            remove_busy.set(false);
                            match result {
                                Ok(()) => {
                                    remove_open.set(false);
                                    toaster.success(if full { tr("users-account-removed-full") } else { tr("users-account-removed") });
                                }
                                Err(e) => remove_error.set(Some(e)),
                            }
                        });
                    },
                }
            },
            Stack {
                if let Some(e) = remove_error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Text { tone: TextTone::Muted, {tr("users-remove-account-keys")} }
                match remove_role() {
                    None => rsx! { Text { tone: TextTone::Muted, {tr("users-checking-access")} } },
                    Some(r) if r != "member" => rsx! {
                        Alert { tone: Tone::Warning, title: tr("users-full-access-title"),
                            {tr("users-full-access-text")}
                        }
                        Field { label: tr("users-new-congregation-password"),
                            Code { "{new_password}" }
                        }
                        Cluster { gap: Gap::Sm,
                            super::CopyButton { text: new_password() }
                            ActionButton { action: Action::Regenerate, variant: ButtonVariant::Secondary, onclick: move |_| new_password.set(crate::password::generate()) }
                        }
                    },
                    Some(_) => rsx! {},
                }
            }
        }
        Dialog {
            open: invite_open(),
            onclose: move |_| invite_open.set(false),
            title: theo_i18n::tr!("users-invite-title", name = &invite_name),
            description: tr("users-invite-description"),
            actions: rsx! {
                if let Some(link) = invite_link() {
                    ActionButton {
                        action: Action::CopyLink,
                        variant: ButtonVariant::Secondary,
                        onclick: move |_| {
                            let link = link.clone();
                            spawn(async move {
                                if crate::platform::copy_text(&link).await {
                                    toaster.success(tr("users-link-copied"));
                                } else {
                                    toaster.error(tr("users-link-copy-failed"));
                                }
                            });
                        },
                    }
                    ActionButton { action: Action::Done, onclick: move |_| { invite_link.set(None); invite_open.set(false); } }
                } else {
                    ActionButton { action: Action::Cancel, onclick: move |_| invite_open.set(false) }
                    ActionButton {
                        action: Action::Invite,
                        label: tr("users-create-invitation"),
                        loading: invite_busy(),
                        onclick: move |_| {
                            let Some(n) = id else { return };
                            if !real_invites {
                                let link = format!("https://app.example.org/join#t={}", crate::mock::token());
                                state.update_directory(|d| d.set_account(n, AccountLink::Invited { link, invite: String::new() }));
                                invite_open.set(false);
                                toaster.success(tr("users-invitation-created"));
                                return;
                            }
                            invite_busy.set(true);
                            invite_error.set(None);
                            spawn(async move {
                                let result = state.create_invite(n, &invite_preset()).await;
                                invite_busy.set(false);
                                match result {
                                    Ok(link) => invite_link.set(Some(link)),
                                    Err(e) => invite_error.set(Some(e)),
                                }
                            });
                        },
                    }
                }
            },
            if let Some(link) = invite_link() {
                Stack {
                    Alert { tone: Tone::Success, title: theo_i18n::tr!("users-invite-send-title", name = &invite_name),
                        {tr("users-invite-send-text")}
                    }
                    Code { "{link}" }
                }
            } else {
                Stack {
                    if let Some(e) = invite_error() {
                        Alert { tone: Tone::Error, "{e}" }
                    }
                    Field { label: tr("users-invite-preset"), help: tr("users-invite-preset-help"),
                        Select { value: invite_preset(), options: invite_options(), onchange: move |v| invite_preset.set(v) }
                    }
                    if invite_preset() == "admin" {
                        Alert { tone: Tone::Warning, {tr("users-invite-admin-warning")} }
                    } else {
                        Text { tone: TextTone::Small, {tr("users-invite-member-note")} }
                    }
                    Text { tone: TextTone::Small, {tr("users-invite-link-note")} }
                }
            }
        }
    }
}

/// Family: relatives, head, add or leave.
#[component]
fn FamilyCard(id: u32) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut relative = use_signal(String::new);
    let mut kind = use_signal(|| RelationKind::Spouse.value().to_string());
    let mut error = use_signal(|| None::<String>);

    let family = dir.family_of(id).cloned();
    let is_head = family.as_ref().is_some_and(|f| f.head == id);
    let head_name = family.as_ref().and_then(|f| dir.person(f.head)).map(|h| h.display_name(&prefs));
    let entries: Vec<ListEntry> = dir
        .relatives(id)
        .into_iter()
        .filter_map(|r| {
            let p = dir.person(r.id)?;
            Some(ListEntry {
                icon: if r.is_head { Icon::FamilyHead } else { Icon::User },
                title: p.display_name(&prefs),
                subtitle: {
                    let kind = r.kind.map(|k| k.label()).unwrap_or_else(|| tr("users-family-member"));
                    if r.is_head { format!("{kind} · {}", tr("common-family-head")) } else { kind }
                },
                meta: String::new(),
            })
        })
        .collect();
    // Never someone in another family: nobody ends up in two families.
    let mut others: Vec<(String, String)> = dir.relative_candidates(id).into_iter().map(|p| (p.id.to_string(), p.display_name(&prefs))).collect();
    others.sort_by_key(|(_, n)| people::fold(n));
    let mut person_options = vec![SelectOption::new("", tr("users-choose-person"))];
    person_options.extend(others.into_iter().map(|(v, l)| SelectOption::new(v, l)));
    let kind_options: Vec<SelectOption> = RelationKind::ALL.iter().map(|k| SelectOption::new(k.value(), k.label())).collect();
    let new_head = dir.proposed_new_head(id).and_then(|h| dir.person(h)).map(|h| h.display_name(&prefs));

    let add = {
        let prefs = prefs.clone();
        move |_| {
            let (Ok(r), Some(k)) = (relative().parse::<u32>(), RelationKind::parse(&kind())) else {
                error.set(Some(tr("users-relative-error")));
                return;
            };
            match state.update_directory(|d| d.add_relationship(id, r, k, &prefs)) {
                Ok(()) => {
                    error.set(None);
                    relative.set(String::new());
                    toaster.success(tr("users-relative-added"));
                }
                Err(e) => error.set(Some(e)),
            }
        }
    };

    rsx! {
        Card { title: tr("common-family"), icon: Icon::Family,
            if let Some(head) = head_name {
                Text { tone: TextTone::Muted, if is_head { {tr("users-family-is-head")} } else { {theo_i18n::tr!("users-family-of", head = &head)} } }
                ItemList { items: entries }
                Cluster { gap: Gap::Sm,
                    if !is_head {
                        ActionButton { action: Action::MakeFamilyHead, onclick: move |_| { state.update_directory(|d| d.make_head(id)); toaster.success(tr("users-family-head-changed")); } }
                    }
                    ActionButton {
                        action: Action::Remove,
                        label: tr("users-leave-family"),
                        onclick: {
                            let new_head = new_head.clone();
                            move |_| {
                                state.update_directory(|d| d.remove_from_family(id));
                                match &new_head {
                                    Some(h) => toaster.success(theo_i18n::tr!("users-left-family-new-head", name = h)),
                                    None => toaster.success(tr("users-left-family")),
                                }
                            }
                        },
                    }
                }
                Divider {}
            } else {
                Text { tone: TextTone::Muted, {tr("users-no-family")} }
            }
            Field { label: tr("users-relative"), error: error(),
                Select { value: relative(), options: person_options, onchange: move |v| relative.set(v) }
            }
            Field { label: tr("users-relative-kind"),
                Select { value: kind(), options: kind_options, onchange: move |v| kind.set(v) }
            }
            ActionButton { action: Action::Add, variant: ButtonVariant::Secondary, label: tr("users-add-relative"), onclick: add }
        }
    }
}

/// Account and invitation (Cloud congregations only).
#[component]
fn AccountCard(
    account: AccountLink,
    person: u32,
    permissions: String,
    busy: bool,
    /// (expired, expiry date) of an open invite, when the server was asked.
    invite_expires: Option<(bool, String)>,
    can_remove: bool,
    /// May send a password link (managers, for someone else's account; the server allows it only
    /// for a member account of this congregation only, D-93).
    can_reset: bool,
    on_invite: EventHandler<()>,
    on_revoke: EventHandler<()>,
    on_remove: EventHandler<()>,
) -> Element {
    let navigator = navigator();
    let mut state = crate::state::use_app_state();
    let toaster = use_toaster();
    let mut reset_link = use_signal(|| None::<String>);
    let mut reset_busy = use_signal(|| false);
    let make_reset = move |_| {
        reset_busy.set(true);
        spawn(async move {
            let result = state.create_reset_link(person).await;
            reset_busy.set(false);
            match result {
                Ok(link) => reset_link.set(Some(link)),
                Err(e) => toaster.error(e),
            }
        });
    };
    rsx! {
        Card { title: tr("users-account"), icon: Icon::Key,
            match account {
                AccountLink::None => rsx! {
                    Text { tone: TextTone::Muted, {tr("users-account-none")} }
                    ActionButton { action: Action::Invite, variant: ButtonVariant::Secondary, onclick: move |_| on_invite.call(()) }
                },
                AccountLink::Invited { link, .. } => rsx! {
                    if let Some((true, date)) = invite_expires.clone() {
                        Cluster { gap: Gap::Sm, Badge { tone: Tone::Warning, icon: Icon::Invitation, {tr("users-invite-expired")} } }
                        Text { tone: TextTone::Small, {theo_i18n::tr!("users-invite-expired-text", date = &date)} }
                        Cluster { gap: Gap::Sm,
                            ActionButton { action: Action::Remove, variant: ButtonVariant::Secondary, label: tr("users-cancel-invite"), loading: busy, onclick: move |_| on_revoke.call(()) }
                        }
                    } else if link.is_empty() {
                        Cluster { gap: Gap::Sm, Badge { tone: Tone::Info, icon: Icon::Invitation, {tr("users-invited")} } }
                        Text { tone: TextTone::Small,
                            match invite_expires.clone() {
                                Some((_, date)) => theo_i18n::tr!("users-invite-waiting-until", date = date),
                                None => tr("users-invite-waiting"),
                            }
                        }
                        Cluster { gap: Gap::Sm,
                            ActionButton { action: Action::Remove, variant: ButtonVariant::Secondary, label: tr("users-cancel-invite"), loading: busy, onclick: move |_| on_revoke.call(()) }
                        }
                    } else {
                        Cluster { gap: Gap::Sm, Badge { tone: Tone::Info, icon: Icon::Invitation, {tr("users-invited")} } }
                        Text { tone: TextTone::Small, {tr("users-invite-send-sample")} }
                        Code { "{link}" }
                    }
                },
                AccountLink::Linked { username } => rsx! {
                    Cluster { gap: Gap::Sm, Badge { tone: Tone::Success, icon: Icon::Check, {tr("users-linked")} } }
                    Text { tone: TextTone::Muted, {theo_i18n::tr!("users-linked-text", username = &username, permissions = &permissions)} }
                    Cluster { gap: Gap::Sm,
                        ActionButton { action: Action::Edit, variant: ButtonVariant::Secondary, label: tr("users-edit-permissions"), onclick: move |_| { navigator.push(Route::PermissionsDetail { id: person }); } }
                        if can_reset {
                            Button { variant: ButtonVariant::Secondary, icon: Icon::Key, loading: reset_busy(), disabled: reset_busy(), onclick: make_reset, {tr("users-reset-password-link")} }
                        }
                        if can_remove {
                            ActionButton { action: Action::Remove, variant: ButtonVariant::Ghost, label: tr("users-remove-account"), onclick: move |_| on_remove.call(()) }
                        }
                    }
                    if let Some(link) = reset_link() {
                        Alert { tone: Tone::Info, title: tr("users-reset-link-ready"),
                            Stack { gap: Gap::Sm,
                                Text { {tr("users-reset-link-text")} }
                                Code { "{link}" }
                                Cluster { gap: Gap::Sm,
                                    ActionButton {
                                        action: Action::CopyLink,
                                        variant: ButtonVariant::Secondary,
                                        onclick: move |_| {
                                            let link = link.clone();
                                            spawn(async move {
                                                if crate::platform::copy_text(&link).await {
                                                    toaster.success(tr("users-link-copied"));
                                                } else {
                                                    toaster.error(tr("users-link-copy-failed"));
                                                }
                                            });
                                        },
                                    }
                                }
                            }
                        }
                    } else if can_reset {
                        Text { tone: TextTone::Small, {tr("users-reset-password-help")} }
                    }
                },
            }
        }
    }
}
