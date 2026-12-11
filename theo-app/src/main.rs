//! Theo Manager app: routes, screens and wiring.
//!
//! UI rule (REQUIREMENTS.md 8.4, R-431): this crate never writes markup or styles. Screens are
//! built only from `theo-ui` components. `tests/ui_rules.rs` enforces it.

mod assignments;
mod backup;
mod cloud;
mod export;
mod local;
mod mock;
mod nav;
mod pages;
mod password;
mod pdf;
mod people;
mod platform;
mod state;
mod territories;
mod territory_card;
mod reminders;
mod time_zones;
mod timer;
mod widgets;
// The domain lives in theo-core; these keep the `crate::module` paths the screens use.
pub use theo_core::{absences, access, announcements, attendance, elderly, events, midweek, ministry, prefs, privileges, public_witnessing, reports, service_meetings, tasks};
mod workbook;

use dioxus::prelude::*;
use pages::*;
use state::AppState;
use theo_i18n::tr;
use theo_ui::{AuthLayout, Cluster, Justify, Spinner, ThemeRoot};

/// "0.2.0 (abc1234)": the version (release builds take it from the tag) and the commit it was
/// built from (`GITHUB_SHA`, set by GitHub Actions); "dev" for a local build.
fn version_label() -> String {
    let commit = option_env!("GITHUB_SHA").and_then(|s| s.get(..7)).unwrap_or("dev");
    format!("{} ({commit})", env!("CARGO_PKG_VERSION"))
}

fn main() {
    // A panic aborts the app (release profile): first say why in the browser console, which
    // otherwise only shows "unreachable".
    #[cfg(target_arch = "wasm32")]
    std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&format!("Theo Manager stopped: {info}").into())));
    prefs::set_device_locale(&sys_locale::get_locale().unwrap_or_default());
    theo_ui::set_app_version(version_label());
    // Before the router starts: it drops the fragment, where invite links keep their token.
    platform::capture_location_fragment();
    #[cfg(feature = "desktop")]
    {
        let cfg = dioxus::desktop::Config::new().with_custom_head(SPLASH_HEAD.to_string());
        // Windows and Linux: no menu bar (Dioxus adds "Window" and "Edit"; the webview handles
        // Ctrl+C, V, X and Z itself). macOS keeps it: its menu bar makes Cmd+C, V and Q work.
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        let cfg = cfg.with_menu(None::<dioxus::desktop::muda::Menu>);
        dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
    }
    #[cfg(all(feature = "mobile", not(feature = "desktop")))]
    dioxus::LaunchBuilder::mobile().with_cfg(dioxus::mobile::Config::new().with_custom_head(SPLASH_HEAD.to_string())).launch(App);
    #[cfg(not(any(feature = "desktop", feature = "mobile")))]
    dioxus::launch(App);
}

/// Desktop and phone apps: the page the webview shows until the first screen is drawn. Its
/// background is the app's (light or dark, from the system), with the app icon in the middle,
/// so the app does not flash white while it starts. The icon goes once the app fills `#main`.
#[cfg(any(feature = "desktop", feature = "mobile"))]
const SPLASH_HEAD: &str = concat!(
    "<style>html,body{margin:0;background:#ffffff}",
    "@media (prefers-color-scheme: dark){html,body{background:#18181b}}",
    "#main:empty{min-height:100vh;background:center/96px no-repeat url(\"data:image/svg+xml;utf8,",
    "%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1024 1024'%3E%3Cdefs%3E%3ClinearGradient id='g' x1='0' y1='0' x2='1' y2='1'%3E",
    "%3Cstop offset='0' stop-color='%233756d6'/%3E%3Cstop offset='1' stop-color='%2315ba81'/%3E%3C/linearGradient%3E%3C/defs%3E",
    "%3Crect width='1024' height='1024' rx='184' fill='url(%23g)'/%3E",
    "%3Cpath d='M325 379H699M512 379V699M405 699H619' fill='none' stroke='white' stroke-width='60' stroke-linecap='round'/%3E%3C/svg%3E\")}",
    "</style>"
);

/// The routes, in a module of their own: since Rust 1.100 (`Infallible` is `!`) the code the
/// `Routable` derive (dioxus-router 0.7) generates for text parameters warns "unreachable call",
/// and only a module-level allow reaches the generated impls.
mod routes {
    #![allow(unreachable_code)]
    use super::*;

    /// All routes. Logged-in screens live under `/app` inside `AppLayout`.
    #[derive(Routable, Clone, Debug, PartialEq)]
    #[rustfmt::skip]
    pub enum Route {
        /// Landing page on the web; other platforms go straight to log in (R-063).
        #[route("/")]
        Landing {},
        #[route("/login")]
        Login {},
        #[route("/signup")]
        Signup {},
        #[route("/unlock")]
        Unlock {},
        /// Join a Cloud congregation with an invite link (5.6); the invite is in the fragment.
        #[route("/join")]
        Join {},
        /// Set a new password with a password link (D-93); the link is in the fragment.
        #[route("/reset")]
        ResetPassword {},
        #[route("/congregations/new")]
        NewCongregation {},
        #[nest("/app")]
            #[layout(AppLayout)]
                #[route("/")]
                Dashboard {},
                #[route("/me")]
                Me {},
                /// My ministry (home page button): daily log and sending the report (src/ministry.rs).
                #[route("/me/ministry")]
                MyMinistryPage {},
                /// My ministry with today's log open (a shortcut of the installed app).
                #[route("/me/ministry/today")]
                MyMinistryToday {},
                /// My ministry with the timer started (a shortcut of the installed app).
                #[route("/me/ministry/timer")]
                MyMinistryTimer {},
                /// A button of the timer's notification, while the app was closed.
                #[route("/me/ministry/timer/:action")]
                MyMinistryTimerAction { action: String },
                /// Settings of the open congregation (cog in the congregation switcher).
                #[route("/settings")]
                SettingsPage {},
                /// Everything assigned to me (from the home widget "My assignments").
                #[route("/me/assignments")]
                MyAssignmentsPage {},
                /// My own absences (from the home page).
                #[route("/me/absences")]
                MyAbsencesPage {},
                /// The territories I have now, to read (home button or dock, D-103).
                #[route("/me/territories")]
                MyTerritoriesPage {},
                /// Users › All users: list, new person, one person (docs/model/m01-people.md).
                #[route("/users/all")]
                UserList {},
                #[route("/users/all/new")]
                UserNew {},
                #[route("/users/all/:id")]
                UserDetail { id: u32 },
                #[route("/users/moved-away")]
                MovedAway {},
                /// Users › Permissions (docs/model/m02-users-and-access.md).
                #[route("/users/permissions")]
                PermissionsPage {},
                #[route("/users/permissions/:id")]
                PermissionsDetail { id: u32 },
                /// Users › Privileges (docs/model/m01-people.md, "Privileges").
                #[route("/users/privileges")]
                PrivilegesPage {},
                /// Users › Absences (docs/model/m01-people.md, "Absences").
                #[route("/users/absences")]
                AbsencesPage {},
                /// A family, opened from the Families tab of All users (docs/model/m01-people.md, "Family").
                #[route("/users/families/:id")]
                FamilyDetail { id: u32 },
                /// Meetings › Events (docs/model/m12-events.md).
                #[route("/meetings/events")]
                EventsPage {},
                /// Meetings › Announcements, the notice board (D-98).
                #[route("/meetings/announcements")]
                AnnouncementsPage {},
                /// Meetings › Meeting attendance (docs/model/m11-meeting-attendance.md).
                #[route("/meetings/attendance")]
                AttendancePage {},
                /// One month of attendance, `month` as `YYYY-MM`.
                #[route("/meetings/attendance/:month")]
                AttendanceMonth { month: String },
                /// Meetings › Midweek meeting (docs/model/m03-midweek-meeting.md).
                #[route("/meetings/midweek")]
                MidweekPage {},
                /// Departments › Audio, video and stage, Attendants, Microphones (docs/model/m05-duties.md).
                #[route("/departments/audio-video")]
                AudioVideoPage {},
                #[route("/departments/attendants")]
                AttendantsPage {},
                #[route("/departments/microphones")]
                MicrophonesPage {},
                #[route("/departments/cleaning")]
                CleaningPage {},
                #[route("/departments/maintenance")]
                MaintenancePage {},
                /// Meetings › Public talks (docs/model/m06-public-talks.md).
                #[route("/meetings/talks")]
                TalksPage {},
                /// Meetings › Outgoing talks (docs/model/m06-public-talks.md).
                #[route("/meetings/outgoing")]
                OutgoingPage {},
                /// Meetings › Weekend meeting (docs/model/m04-weekend-meeting.md).
                #[route("/meetings/weekend")]
                WeekendPage {},
                /// Ministry › Field service reports (docs/model/m10-field-service-reports.md).
                #[route("/ministry/reports")]
                ReportsPage {},
                /// Ministry › Public witnessing (docs/model/m16-public-witnessing.md).
                #[route("/ministry/witnessing")]
                WitnessingPage {},
                #[route("/ministry/witnessing/presets")]
                WitnessingPresetsPage {},
                /// Ministry › Meetings for field service (docs/model/m15-field-service-meetings.md).
                #[route("/ministry/service-meetings")]
                ServiceMeetingsPage {},
                #[route("/ministry/service-meetings/presets")]
                ServicePresetsPage {},
                /// Ministry › Territories (docs/model/m07-territories.md).
                #[route("/ministry/territories")]
                TerritoriesPage {},
                #[route("/ministry/territories/new")]
                TerritoryNew {},
                #[route("/ministry/territories/settings")]
                TerritorySettingsPage {},
                #[route("/ministry/territories/:id")]
                TerritoryDetail { id: u32 },
                #[route("/ministry/territories/:id/edit")]
                TerritoryEdit { id: u32 },
                /// Ministry › Field service groups (docs/model/m09-field-service-groups.md).
                #[route("/ministry/groups")]
                GroupList {},
                #[route("/ministry/groups/new")]
                GroupNew {},
                #[route("/ministry/groups/:id")]
                GroupDetail { id: u32 },
                /// Users › Elderly care (docs/model/m14-elderly-care.md).
                #[route("/users/elderly-care")]
                ElderlyCarePage {},
                /// Departments › Custom tasks (docs/model/m01-people.md, "Custom tasks").
                #[route("/departments/custom-tasks")]
                CustomTasksPage {},
                /// Section hub: big tiles for the section's pages.
                #[route("/:section")]
                SectionHub { section: String },
                /// A page of a section.
                #[route("/:section/:page")]
                SectionPage { section: String, page: String },
            #[end_layout]
        #[end_nest]
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
    }
}
pub use routes::Route;

/// The app icon (the only icon source; platform icons are generated from it: scripts/icons.sh).
/// Through `asset!` the link gets the base path, so the favicon also works on GitHub Pages.
const FAVICON: Asset = asset!("/icons/icon.svg");

#[component]
fn App() -> Element {
    let state = use_context_provider(AppState::new);
    // The effective language (the user's choice, else the congregation's, else the device's),
    // set before anything below renders. Every text reads it (theo-i18n).
    theo_i18n::set_language(&state.preferences().language);
    let lang = theo_i18n::language();
    // `<html lang>` for screen readers (R-437); cheap, so on every language change.
    platform::set_document_language(lang);
    rsx! {
        document::Link { rel: "icon", r#type: "image/svg+xml", href: FAVICON }
        ThemeRoot { theme: (state.theme)(), light: (state.light_theme)(), dark: (state.dark_theme)(),
            // *Stay unlocked* reopens the congregation after a reload before any screen decides
            // where to go (otherwise the router would send you to log in first).
            if (state.restoring)() {
                AuthLayout { title: tr("account-opening-congregation"),
                    Cluster { justify: Justify::Center, Spinner {} }
                }
            } else {
                // Another language draws every screen again (the route stays: it is in the address).
                for l in [lang] {
                    Router::<Route> { key: "{l}" }
                }
            }
        }
    }
}

/// Navigates to `to` after the first render (used by route guards). Renders nothing.
#[component]
pub fn Redirect(to: Route) -> Element {
    let nav = navigator();
    use_effect(move || {
        nav.replace(to.clone());
    });
    rsx! {}
}

/// Where a signed-in user should go next.
pub fn next_after_sign_in(state: &AppState) -> Route {
    if state.my_congregations().is_empty() { Route::NewCongregation {} } else { Route::Unlock {} }
}

/// Route for a navigation id from the shell: `"home"`, `"me"`, `"users"` or `"users/reports"`.
pub fn route_for(id: &str) -> Route {
    match id.split_once('/') {
        Some(("users", "all")) => Route::UserList {},
        Some(("users", "moved-away")) => Route::MovedAway {},
        Some(("users", "absences")) => Route::AbsencesPage {},
        Some(("departments", "custom-tasks")) => Route::CustomTasksPage {},
        Some(("users", "elderly-care")) => Route::ElderlyCarePage {},
        Some(("users", "privileges")) => Route::PrivilegesPage {},
        Some(("users", "permissions")) => Route::PermissionsPage {},
        Some(("ministry", "groups")) => Route::GroupList {},
        Some(("ministry", "reports")) => Route::ReportsPage {},
        Some(("ministry", "service-meetings")) => Route::ServiceMeetingsPage {},
        Some(("ministry", "witnessing")) => Route::WitnessingPage {},
        Some(("ministry", "territories")) => Route::TerritoriesPage {},
        Some(("meetings", "attendance")) => Route::AttendancePage {},
        Some(("meetings", "events")) => Route::EventsPage {},
        Some(("meetings", "announcements")) => Route::AnnouncementsPage {},
        Some(("meetings", "midweek")) => Route::MidweekPage {},
        Some(("meetings", "weekend")) => Route::WeekendPage {},
        Some(("meetings", "talks")) => Route::TalksPage {},
        Some(("meetings", "outgoing")) => Route::OutgoingPage {},
        Some(("departments", "audio-video")) => Route::AudioVideoPage {},
        Some(("departments", "attendants")) => Route::AttendantsPage {},
        Some(("departments", "microphones")) => Route::MicrophonesPage {},
        Some(("departments", "cleaning")) => Route::CleaningPage {},
        Some(("departments", "maintenance")) => Route::MaintenancePage {},
        Some((section, page)) => Route::SectionPage { section: section.into(), page: page.into() },
        None => match id {
            "home" => Route::Dashboard {},
            "my-ministry" => Route::MyMinistryPage {},
            "my-assignments" => Route::MyAssignmentsPage {},
            "my-absences" => Route::MyAbsencesPage {},
            "my-territories" => Route::MyTerritoriesPage {},
            "me" => Route::Me {},
            "settings" => Route::SettingsPage {},
            section => Route::SectionHub { section: section.into() },
        },
    }
}
