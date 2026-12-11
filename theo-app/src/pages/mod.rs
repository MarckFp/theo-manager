//! Screens. Each one is built from `theo-ui` page templates and components only.

mod absences;
mod announcements;
mod app_layout;
mod attendance;
mod auth;
mod cleaning;
mod dashboard;
mod elderly;
mod departments;
mod events;
mod families;
mod groups;
mod join;
mod landing;
mod maintenance;
mod midweek;
mod ministry;
mod my_absences;
mod my_assignments;
mod permissions;
mod person_extras;
mod privileges;
mod reset;
mod territories;
mod witnessing;
mod reports;
mod sections;
mod service_meetings;
mod source_needed;
mod talks;
mod tasks;
mod unlock;
mod users;
mod weekend;
mod wizard;

pub use absences::AbsencesPage;
pub use announcements::AnnouncementsPage;
pub use app_layout::AppLayout;
pub use attendance::{AttendanceMonth, AttendancePage};
pub use auth::{Login, Signup};
pub use dashboard::Dashboard;
pub use elderly::ElderlyCarePage;
pub use events::EventsPage;
pub use families::FamilyDetail;
pub use groups::{GroupDetail, GroupList, GroupNew};
pub use join::Join;
pub use landing::Landing;
pub use midweek::MidweekPage;
pub use weekend::WeekendPage;
pub use talks::TalksPage;
mod outgoing;
pub use outgoing::OutgoingPage;
pub use departments::{AttendantsPage, AudioVideoPage, MicrophonesPage};
pub use cleaning::CleaningPage;
pub use maintenance::MaintenancePage;
pub use ministry::{MyMinistryPage, MyMinistryTimer, MyMinistryTimerAction, MyMinistryToday};
pub use my_absences::MyAbsencesPage;
pub use my_assignments::MyAssignmentsPage;
pub use permissions::{PermissionsDetail, PermissionsPage};
pub use privileges::PrivilegesPage;
pub use territories::{MyTerritoriesPage, TerritoriesPage, TerritoryDetail, TerritoryEdit, TerritoryNew, TerritorySettingsPage};
pub use witnessing::{WitnessingPage, WitnessingPresetsPage};
pub use reports::ReportsPage;
pub use reset::ResetPassword;
pub use tasks::CustomTasksPage;
pub use service_meetings::{ServiceMeetingsPage, ServicePresetsPage};
pub use sections::{Me, NotFound, SectionHub, SectionPage, SettingsPage};
pub use unlock::Unlock;
pub use users::{MovedAway, UserDetail, UserList, UserNew};
pub use wizard::NewCongregation;

use dioxus::prelude::*;
use theo_ui::{use_toaster, ActionButton, ButtonVariant};

/// Copies `text` (a generated password) to the clipboard, and says so.
#[component]
pub(crate) fn CopyButton(text: String) -> Element {
    let toaster = use_toaster();
    rsx! {
        ActionButton {
            action: theo_ui::Action::Copy,
            variant: ButtonVariant::Secondary,
            onclick: move |_| {
                let text = text.clone();
                spawn(async move {
                    if crate::platform::copy_text(&text).await {
                        toaster.success(theo_i18n::tr("account-copied-keep-safe"));
                    } else {
                        toaster.error(theo_i18n::tr("account-copy-failed"));
                    }
                });
            },
        }
    }
}
