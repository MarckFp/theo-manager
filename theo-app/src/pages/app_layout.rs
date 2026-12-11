use crate::state::{use_app_state, StorageMode};
use crate::{nav, route_for, Redirect, Route};
use dioxus::prelude::*;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`

/// Active section and page for the shell.
fn active_of(route: &Route) -> (String, Option<String>) {
    match route {
        Route::Me {} => ("me".into(), None),
        // In the dock of members who see only their own pages (nav::main_entries); others are
        // on Home.
        Route::MyMinistryPage {} | Route::MyMinistryToday {} | Route::MyMinistryTimer {} | Route::MyMinistryTimerAction { .. } => ("my-ministry".into(), None),
        Route::MyAssignmentsPage {} => ("my-assignments".into(), None),
        Route::MyAbsencesPage {} => ("my-absences".into(), None),
        Route::MyTerritoriesPage {} => ("my-territories".into(), None),
        Route::UserList {} | Route::UserNew {} | Route::UserDetail { .. } => ("users".into(), Some("all".into())),
        Route::ReportsPage {} => ("ministry".into(), Some("reports".into())),
        Route::ServiceMeetingsPage {} | Route::ServicePresetsPage {} => ("ministry".into(), Some("service-meetings".into())),
        Route::WitnessingPage {} | Route::WitnessingPresetsPage {} => ("ministry".into(), Some("witnessing".into())),
        Route::TerritoriesPage {} | Route::TerritoryNew {} | Route::TerritorySettingsPage {} | Route::TerritoryDetail { .. } | Route::TerritoryEdit { .. } => ("ministry".into(), Some("territories".into())),
        Route::AttendancePage {} | Route::AttendanceMonth { .. } => ("meetings".into(), Some("attendance".into())),
        Route::EventsPage {} => ("meetings".into(), Some("events".into())),
        Route::AnnouncementsPage {} => ("meetings".into(), Some("announcements".into())),
        Route::MidweekPage {} => ("meetings".into(), Some("midweek".into())),
        Route::PermissionsPage {} | Route::PermissionsDetail { .. } => ("users".into(), Some("permissions".into())),
        Route::PrivilegesPage {} => ("users".into(), Some("privileges".into())),
        Route::FamilyDetail { .. } => ("users".into(), Some("all".into())),
        Route::AbsencesPage {} => ("users".into(), Some("absences".into())),
        Route::CustomTasksPage {} => ("departments".into(), Some("custom-tasks".into())),
        Route::ElderlyCarePage {} => ("users".into(), Some("elderly-care".into())),
        Route::OutgoingPage {} => ("meetings".into(), Some("outgoing".into())),
        Route::WeekendPage {} => ("meetings".into(), Some("weekend".into())),
        Route::TalksPage {} => ("meetings".into(), Some("talks".into())),
        Route::AudioVideoPage {} => ("departments".into(), Some("audio-video".into())),
        Route::AttendantsPage {} => ("departments".into(), Some("attendants".into())),
        Route::MicrophonesPage {} => ("departments".into(), Some("microphones".into())),
        Route::CleaningPage {} => ("departments".into(), Some("cleaning".into())),
        Route::MaintenancePage {} => ("departments".into(), Some("maintenance".into())),
        Route::MovedAway {} => ("users".into(), Some("moved-away".into())),
        Route::GroupList {} | Route::GroupNew {} | Route::GroupDetail { .. } => ("ministry".into(), Some("groups".into())),
        Route::SectionHub { section } => (section.clone(), None),
        Route::SectionPage { section, page } => (section.clone(), Some(page.clone())),
        _ => ("home".into(), None),
    }
}

/// Layout of every `/app` page. Guards: signed in, and a congregation unlocked.
#[component]
pub fn AppLayout() -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let route = use_route::<Route>();
    // Every page change counts as activity: *Stay unlocked* starts again from now.
    let current = route.clone();
    use_effect(use_reactive!(|current| {
        let _ = &current;
        state.remember_session();
        // A refused change is reported on the page where it happened only.
        if crate::state::DENIED.peek().is_some() {
            *crate::state::DENIED.write() = None;
        }
    }));
    // Permissions (R-245): a page this account may see but not change is read-only: buttons that
    // change data are left out (theo_ui::ReadOnly), and changes are refused per collection anyway.
    let (section_now, page_now) = active_of(&route);
    let key = crate::nav::permission_key(&section_now, page_now.as_deref());
    // A territory the member has now opens with *My territories* alone (D-102).
    let my_territory = match &route {
        Route::TerritoryDetail { id } => state.sees_own_territories() && state.me().is_some_and(|me| state.directory().has_territory(me, *id)),
        _ => false,
    };
    let readable = my_territory || key.as_deref().is_none_or(|k| state.can_read(k));
    let writable = key.as_deref().is_none_or(|k| state.page_writable(k));
    let read_only = use_context_provider(|| ReadOnly(Signal::new(false)));
    let mut read_only_flag = read_only.0;
    if *read_only_flag.peek() == writable {
        read_only_flag.set(!writable);
    }
    // The timer notification's buttons, while the app is open (crate::timer::notify).
    use_hook(move || crate::timer::listen(state));
    // Reminders of my assignments, every minute while the app is open (crate::reminders).
    use_hook(move || crate::reminders::run(state));
    // Live updates: what other devices (Cloud) or other tabs (the same browser) change shows up
    // here within seconds, so people rarely edit an old copy of the data.
    use_future(move || async move {
        let mut round: u32 = 0;
        loop {
            theo_ui::sleep(std::time::Duration::from_secs(crate::state::LIVE_UPDATE_SECONDS)).await;
            round = round.wrapping_add(1);
            // Plans and reports older than three years go, once per opening.
            if round == 1 {
                state.apply_retention();
            }
            // Permissions changed after joining: the new keys, read every third round.
            if round.is_multiple_of(3) && state.refresh_member_keys().await {
                continue;
            }
            let shared = state.active_congregation().is_some_and(|c| c.stored && (matches!(c.mode, StorageMode::Cloud { .. }) || crate::platform::IS_WEB));
            if shared {
                state.pull_changes().await;
            }
            // Someone used an invite: link them to their person now, not at the next opening, so
            // their permissions count at once.
            if state.manages_cloud()
                && state.has_open_invites()
                && let Err(e) = state.sync_invites().await
            {
                dioxus::logger::tracing::warn!("linking used invites failed: {e}");
            }
            // Someone used a password link and signed in again: their keys, once a minute.
            if round.is_multiple_of(6)
                && state.manages_cloud()
                && let Err(e) = state.sync_resets().await
            {
                dioxus::logger::tracing::warn!("granting keys after a new password failed: {e}");
            }
        }
    });
    // Browsers may clear a site's data when space runs low or after weeks without a visit
    // (Safari); asking for persistent storage keeps Local congregations from being evicted.
    #[cfg(target_arch = "wasm32")]
    use_hook(|| {
        let _ = document::eval("if (navigator.storage && navigator.storage.persist) navigator.storage.persist();");
    });

    if state.session.read().is_none() {
        return rsx! { Redirect { to: Route::Login {} } };
    }
    if state.unlocked.read().is_none() {
        return rsx! { Redirect { to: Route::Unlock {} } };
    }

    let display = state.account().map(|a| a.display_name).unwrap_or_default();
    let congregation = state.active_congregation();
    let main_entries = nav::main_entries(&state);
    let (mut active, active_page) = active_of(&route);
    // A page of its own that is not in this member's dock belongs to Home; a territory of
    // their own to *My territories* when that is in the dock.
    if my_territory && main_entries.iter().any(|n| n.id == "my-territories") {
        active = "my-territories".into();
    } else if active.starts_with("my-") && !main_entries.iter().any(|n| n.id == active) {
        active = "home".into();
    }
    let workspaces: Vec<SwitcherItem> = state
        .my_congregations()
        .into_iter()
        .map(|c| SwitcherItem { id: c.id.clone(), name: c.name, kind_icon: c.mode.icon(), kind_label: c.mode.label() })
        .collect();

    rsx! {
        AppShell {
            brand: theo_i18n::tr("common-app-name"),
            nav: main_entries,
            account: NavEntry::new("me", display, Icon::User),
            account_detail: congregation.as_ref().map(|c| c.mode.label()).unwrap_or_default(),
            active,
            active_page,
            on_navigate: move |id: String| { navigator.push(route_for(&id)); },
            workspaces,
            active_workspace: state.unlocked.read().clone(),
            on_switch_workspace: move |id: String| {
                if state.unlocked.read().as_deref() != Some(id.as_str()) {
                    // Each congregation has its own keys: switching locks the current one.
                    state.unlocked.set(None);
                    state.preselect.set(Some(id));
                    navigator.push(Route::Unlock {});
                }
            },
            on_create_workspace: move |_| { navigator.push(Route::NewCongregation {}); },
            on_workspace_settings: move |_| { navigator.push(Route::SettingsPage {}); },
            transition_key: route.to_string(),
            on_sign_out: move |_| {
                state.sign_out();
                navigator.replace(Route::Landing {});
            },
            if let Some(person) = *state.impersonating.read() {
                Alert { tone: Tone::Warning, title: theo_i18n::tr!("users-viewing-as-title", name = state.with_directory(|d| d.person(person).map(|p| format!("{} {}", p.first_name, p.last_name)).unwrap_or_default())),
                    Stack { gap: Gap::Sm,
                        {theo_i18n::tr("users-viewing-as")}
                        Cluster {
                            ActionButton {
                                action: Action::StopViewAs,
                                onclick: move |_| {
                                    state.impersonate(None);
                                    navigator.push(Route::UserList {});
                                },
                            }
                        }
                    }
                }
            }
            if state.in_demo() {
                Alert { tone: Tone::Info, title: theo_i18n::tr("account-demo-banner-title"),
                    Stack { gap: Gap::Sm,
                        {theo_i18n::tr("account-demo-banner")}
                        Cluster {
                            ActionButton {
                                action: Action::Add,
                                variant: ButtonVariant::Secondary,
                                label: theo_i18n::tr("account-demo-start-own"),
                                onclick: move |_| {
                                    state.sign_out();
                                    navigator.replace(Route::Signup {});
                                },
                            }
                        }
                    }
                }
            }
            if let Some(error) = crate::state::SAVE_ERROR.read().clone() {
                Alert { tone: Tone::Error, title: theo_i18n::tr("account-save-failed-title"),
                    {theo_i18n::tr!("account-save-failed", error = error)}
                }
            }
            if let Some(denied) = crate::state::DENIED.read().clone() {
                Alert { tone: Tone::Warning, title: denied, {theo_i18n::tr("account-change-not-allowed-help")} }
            }
            if readable {
                Outlet::<Route> {}
            } else {
                EmptyState { icon: Icon::Permission, title: theo_i18n::tr("account-no-access-title"),
                    description: theo_i18n::tr("account-no-access"),
                    action: rsx! { ActionButton { action: Action::Back, onclick: move |_| { navigator.replace(Route::Dashboard {}); } } },
                }
            }
        }
    }
}
