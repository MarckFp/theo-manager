//! The app's navigation model: 5 main sections (sidebar and dock) and their pages.
//!
//! This is a first proposal of the sub-menus; each page gets its data model in phase 3.
//! Ids are used in URLs: `/app/<section>` (hub) and `/app/<section>/<page>`. Labels and
//! descriptions are in the language in use (`theo-i18n`), so the menu is built on every call.

use theo_i18n::tr;
use theo_ui::{Icon, NavEntry};

fn page(id: &str, label: String, icon: Icon, description: String) -> NavEntry {
    NavEntry::new(id, label, icon).with_description(description)
}

pub fn sections() -> Vec<NavEntry> {
    vec![
        NavEntry::new("home", tr("common-home"), Icon::Home),
        NavEntry::new("users", tr("account-nav-users"), Icon::Users).with_description(tr("account-nav-users-desc")).with_children(vec![
            page("all", tr("account-nav-all-users"), Icon::Contact, tr("account-nav-all-users-desc")),
            page("privileges", tr("account-nav-privileges"), Icon::Privilege, tr("account-nav-privileges-desc")),
            page("absences", tr("account-nav-absences"), Icon::Absence, tr("account-nav-absences-desc")),
            page("permissions", tr("account-nav-permissions"), Icon::Permission, tr("account-nav-permissions-desc")),
            page("elderly-care", tr("account-nav-elderly-care"), Icon::Family, tr("account-nav-elderly-care-desc")),
            page("moved-away", tr("common-moved-away"), Icon::MovedAway, tr("account-nav-moved-away-desc")),
        ]),
        NavEntry::new("meetings", tr("common-meetings"), Icon::Meetings).with_description(tr("account-nav-meetings-desc")).with_children(vec![
            page("midweek", tr("common-midweek-meeting"), Icon::BookOpen, tr("account-nav-midweek-desc")),
            page("weekend", tr("common-weekend-meeting"), Icon::Talk, tr("account-nav-weekend-desc")),
            page("talks", tr("account-nav-public-talks"), Icon::PublicTalk, tr("account-nav-public-talks-desc")),
            page("outgoing", tr("account-nav-outgoing-talks"), Icon::Outgoing, tr("account-nav-outgoing-talks-desc")),
            page("attendance", tr("account-nav-attendance"), Icon::Chart, tr("account-nav-attendance-desc")),
            page("events", tr("account-nav-events"), Icon::Calendar, tr("account-nav-events-desc")),
            page("announcements", tr("account-nav-announcements"), Icon::Megaphone, tr("account-nav-announcements-desc")),
        ]),
        NavEntry::new("ministry", tr("account-nav-ministry"), Icon::Ministry).with_description(tr("account-nav-ministry-desc")).with_children(vec![
            page("reports", tr("common-field-service-reports"), Icon::Report, tr("account-nav-reports-desc")),
            page("groups", tr("common-field-service-groups"), Icon::Group, tr("account-nav-groups-desc")),
            page("territories", tr("common-territories"), Icon::Map, tr("account-nav-territories-desc")),
            page("witnessing", tr("common-public-witnessing"), Icon::PublicWitnessing, tr("account-nav-witnessing-desc")),
            page("service-meetings", tr("account-nav-service-meetings"), Icon::Footprints, tr("account-nav-service-meetings-desc")),
        ]),
        NavEntry::new("departments", tr("account-nav-departments"), Icon::Building).with_description(tr("account-nav-departments-desc")).with_children(vec![
            page("audio-video", tr("account-nav-audio-video"), Icon::Video, tr("account-nav-audio-video-desc")),
            page("attendants", tr("account-nav-attendants"), Icon::Attendant, tr("account-nav-attendants-desc")),
            page("microphones", tr("account-nav-microphones"), Icon::Audio, tr("account-nav-microphones-desc")),
            page("cleaning", tr("account-nav-cleaning"), Icon::Cleaning, tr("account-nav-cleaning-desc")),
            page("maintenance", tr("account-nav-maintenance"), Icon::Maintenance, tr("account-nav-maintenance-desc")),
            page("custom-tasks", tr("account-nav-custom-tasks"), Icon::Task, tr("account-nav-custom-tasks-desc")),
        ]),
    ]
}

pub fn section(id: &str) -> Option<NavEntry> {
    sections().into_iter().find(|s| s.id == id)
}

/// The permission key of a page (`"section/page"`) when its access is a permission
/// (`theo_core::access::PAGES`); other pages (home, my settings, ...) are open to everyone.
pub fn permission_key(section: &str, page: Option<&str>) -> Option<String> {
    let key = format!("{section}/{}", page?);
    theo_core::access::PAGES.contains(&key.as_str()).then_some(key)
}

/// [`sections`] without the pages this account may not see, and without sections left empty.
pub fn visible_sections(state: &crate::state::AppState) -> Vec<NavEntry> {
    sections()
        .into_iter()
        .filter_map(|mut s| {
            if s.children.is_empty() {
                return Some(s);
            }
            let id = s.id.clone();
            s.children.retain(|p| permission_key(&id, Some(&p.id)).is_none_or(|k| state.can_read(&k)));
            (!s.children.is_empty()).then_some(s)
        })
        .collect()
}

/// Sees nothing but their own pages and the pages everyone sees (a publisher, D-103): no
/// congregation section is worth a place in the dock, so their own pages take it.
pub fn only_own_pages(state: &crate::state::AppState) -> bool {
    use theo_core::access::{EVERYONE_READS, PAGES};
    !state.i_am_admin() && !PAGES.iter().any(|k| !EVERYONE_READS.contains(k) && state.can_read(k))
}

/// The sidebar and the dock: [`visible_sections`], or Home and the member's own pages when
/// [`only_own_pages`] (the home page then leaves out its buttons to them).
pub fn main_entries(state: &crate::state::AppState) -> Vec<NavEntry> {
    if !only_own_pages(state) {
        return visible_sections(state);
    }
    let mut entries = vec![
        NavEntry::new("home", tr("common-home"), Icon::Home),
        NavEntry::new("my-ministry", tr("account-nav-ministry"), Icon::Footprints),
        NavEntry::new("my-assignments", tr("common-assignments"), Icon::Assignment),
        NavEntry::new("my-absences", tr("account-nav-absences"), Icon::Absence),
    ];
    if state.sees_own_territories() {
        entries.push(NavEntry::new("my-territories", tr("common-territories"), Icon::Map));
    }
    entries
}

/// [`section`], with only the pages this account may see.
pub fn visible_section(state: &crate::state::AppState, id: &str) -> Option<NavEntry> {
    visible_sections(state).into_iter().find(|s| s.id == id)
}

pub fn page_of(section_id: &str, page_id: &str) -> Option<NavEntry> {
    section(section_id)?.children.into_iter().find(|p| p.id == page_id)
}
