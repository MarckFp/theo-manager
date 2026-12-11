//! The home widgets: which exist, their first size, and who sees them. **Personal** widgets
//! (*For you*) are about the signed-in person and everyone has them. **Congregation** widgets
//! need read access to the page they summarise (M-02).

use theo_ui::{Icon, WidgetLayout};

pub struct WidgetDef {
    pub id: &'static str,
    /// The English title; [`title`] gives it in the language in use.
    pub title: &'static str,
    pub icon: Icon,
    pub cols: u8,
    pub rows: u8,
    /// About me (shown first, to everyone).
    pub personal: bool,
    /// The pages of a congregation widget: it shows when the user may read any of them (empty
    /// for personal widgets).
    pub pages: &'static [&'static str],
}

const fn def(id: &'static str, title: &'static str, icon: Icon, cols: u8, rows: u8, pages: &'static [&'static str]) -> WidgetDef {
    WidgetDef { id, title, icon, cols, rows, personal: pages.is_empty(), pages }
}

/// The departments whose duties the "Duties this week" widget lists (each only for people who
/// may read its page).
const DEPARTMENTS: &[&str] = &["departments/audio-video", "departments/attendants", "departments/microphones"];

/// Every widget, in the default order.
pub const ALL: [WidgetDef; 14] = [
    // For you
    def("assignments", "My assignments", Icon::Assignment, 1, 2, &[]),
    def("my-reports", "My field service reports", Icon::Footprints, 1, 1, &[]),
    def("my-goal", "My goal", Icon::Sparkles, 1, 1, &[]),
    def("timer", "Ministry timer", Icon::Timer, 1, 1, &[]),
    def("my-territories", "My territories", Icon::Map, 1, 1, &[]),
    def("next-meeting", "Midweek meeting", Icon::BookOpen, 2, 2, &[]),
    def("service-meetings", "Meetings for field service", Icon::Group, 1, 1, &[]),
    def("events", "Upcoming events", Icon::Calendar, 1, 1, &[]),
    // Congregation
    def("publishers", "Publishers", Icon::Users, 1, 1, &["users/all"]),
    def("reports", "Field service reports", Icon::Report, 1, 1, &["ministry/reports"]),
    def("territories", "Territories", Icon::Map, 1, 1, &["ministry/territories"]),
    def("away", "Away this week", Icon::Absence, 1, 1, &["users/absences"]),
    def("attendance", "Meeting attendance", Icon::Chart, 2, 1, &["meetings/attendance"]),
    def("duties", "Duties this week", Icon::Audio, 2, 1, DEPARTMENTS),
];

pub fn find(id: &str) -> Option<&'static WidgetDef> {
    ALL.iter().find(|d| d.id == id)
}

/// The title of a widget, in the language in use (`WidgetDef::title` is the English one).
pub fn title(id: &str) -> String {
    let key = match id {
        "assignments" => "common-my-assignments",
        "my-reports" => "reports-widget-my-reports",
        "my-goal" => "reports-my-goal",
        "timer" => "reports-timer",
        "my-territories" => "reports-widget-my-territories",
        "next-meeting" => "common-midweek-meeting",
        "service-meetings" => "reports-widget-service-meetings",
        "events" => "reports-widget-events",
        "publishers" => "common-publishers",
        "reports" => "common-field-service-reports",
        "territories" => "common-territories",
        "away" => "reports-widget-away",
        "attendance" => "reports-widget-attendance",
        "duties" => "reports-widget-duties",
        other => return find(other).map(|d| d.title.to_string()).unwrap_or_default(),
    };
    theo_i18n::tr(key)
}

pub fn layout_of(d: &WidgetDef) -> WidgetLayout {
    WidgetLayout::new(d.id, title(d.id), d.icon, d.cols, d.rows)
}

/// The layout a new user starts with: every widget.
pub fn default_layout() -> Vec<WidgetLayout> {
    ALL.iter().map(layout_of).collect()
}

/// May this user see the widget? `can_read` answers for a page.
pub fn allowed(id: &str, can_read: impl Fn(&str) -> bool) -> bool {
    find(id).is_some_and(|d| d.personal || d.pages.iter().any(|p| can_read(p)))
}

pub fn is_personal(id: &str) -> bool {
    find(id).is_some_and(|d| d.personal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_widgets_come_first_and_need_no_permission() {
        let first_admin = ALL.iter().position(|d| !d.personal).unwrap_or(ALL.len());
        assert!(ALL[first_admin..].iter().all(|d| !d.personal));
        assert!(allowed("my-reports", |_| false));
        assert!(!allowed("publishers", |_| false));
        assert!(allowed("publishers", |p| p == "users/all"));
        assert!(!allowed("unknown", |_| true));
        // Duties: any department, not only Audio/Video.
        assert!(allowed("duties", |p| p == "departments/attendants"));
        assert!(!allowed("duties", |p| p == "users/all"));
    }
}
