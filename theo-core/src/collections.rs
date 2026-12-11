//! Collections and key domains (`REQUIREMENTS.md` 5.x and 6.2): every collection a congregation
//! stores belongs to exactly **one** key domain, and its records are encrypted with that domain's
//! keys (`theo_crypto::envelope`). The mapping is fixed here; `theo-db` only sees collection
//! names and envelopes.
//!
//! A collection is a field of [`crate::people::Directory`] with the same name. A test checks that
//! every field has a domain, so a new module cannot forget it.

use theo_crypto::DomainId;

/// One collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Collection {
    /// The collection name (the `Directory` field, and the name `theo-db` stores).
    pub name: &'static str,
    pub domain: DomainId,
}

const fn c(name: &'static str, domain: DomainId) -> Collection {
    Collection { name, domain }
}

const SCHEDULE: DomainId = DomainId::SCHEDULE;
const PEOPLE: DomainId = DomainId::PEOPLE;
const REPORTS: DomainId = DomainId::REPORTS;
const TERRITORIES: DomainId = DomainId::TERRITORIES;

/// Every collection and its key domain.
pub const COLLECTIONS: &[Collection] = &[
    // The congregation's details.
    c(DETAILS, SCHEDULE),
    // People (M-01, M-02, M-09): contact details, families, groups, privileges, permissions.
    c("people", PEOPLE),
    c("families", PEOPLE),
    c("groups", PEOPLE),
    c("labels", PEOPLE),
    c("absences", PEOPLE),
    c("own_absences", PEOPLE),
    c("access", PEOPLE),
    c("owner", PEOPLE),
    c("log", PEOPLE),
    c("custom_tasks", PEOPLE),
    // Elderly care (M-14): who is helped is personal, so with the people.
    c("care_kinds", PEOPLE),
    c("care_tasks", PEOPLE),
    c("care_turns", PEOPLE),
    // Reports (M-10, M-11, My ministry).
    c("reports", REPORTS),
    c("aux_short_months", REPORTS),
    c("aux_plans", REPORTS),
    c("attendance", REPORTS),
    c("ministry_log", REPORTS),
    c("ministry_carried", REPORTS),
    c("personal_goals", REPORTS),
    // Schedule: meetings, duties, public talks, public witnessing, calendar, notices.
    c("events", SCHEDULE),
    c("service_presets", SCHEDULE),
    c("service_meetings", SCHEDULE),
    c("notices", SCHEDULE),
    c("witnessing", SCHEDULE),
    c("shift_presets", SCHEDULE),
    c("shifts", SCHEDULE),
    c("midweek_weeks", SCHEDULE),
    c("midweek_settings", SCHEDULE),
    c("weekend_weeks", SCHEDULE),
    c("weekend_settings", SCHEDULE),
    c("talk_settings", SCHEDULE),
    c("other_congregations", SCHEDULE),
    c("visiting_speakers", SCHEDULE),
    c("speaker_talks", SCHEDULE),
    c("outgoing_talks", SCHEDULE),
    c("duty_types", SCHEDULE),
    c("duty_meetings", SCHEDULE),
    c("cleaning", SCHEDULE),
    c("maintenance_tasks", SCHEDULE),
    c("maintenance_settings", SCHEDULE),
    c("maintenance_reports", SCHEDULE),
    // The notice board; its files (`store::FILES`) are sealed with the same domain.
    c("announcements", SCHEDULE),
    // Territories (M-07).
    c("territories", TERRITORIES),
    c("territory_assignments", TERRITORIES),
    c("territory_settings", TERRITORIES),
    c("territory_categories", TERRITORIES),
    c("territory_labels", TERRITORIES),
    c("assignment_labels", TERRITORIES),
];

/// The congregation's own details (name, meeting times, display defaults): not a `Directory`
/// field, stored next to it.
pub const DETAILS: &str = "congregation";

/// The name of a collection in words, in the language in use (the server log names them).
/// An unknown name is shown as it is, with spaces for underscores.
pub fn label(collection: &str) -> String {
    use theo_i18n::tr;
    match collection {
        DETAILS => tr("settings-collection-congregation"),
        "people" => tr("settings-collection-people"),
        "families" => tr("settings-collection-families"),
        "groups" => tr("settings-collection-groups"),
        "labels" => tr("settings-collection-labels"),
        "absences" => tr("settings-collection-absences"),
        "access" => tr("settings-collection-access"),
        "owner" => tr("settings-collection-owner"),
        "log" => tr("settings-collection-log"),
        "custom_tasks" => tr("settings-collection-custom-tasks"),
        "care_kinds" => tr("settings-collection-care-kinds"),
        "care_tasks" => tr("settings-collection-care-tasks"),
        "care_turns" => tr("settings-collection-care-turns"),
        "own_absences" => tr("settings-collection-own-absences"),
        "reports" => tr("settings-collection-reports"),
        "aux_short_months" => tr("settings-collection-aux-short-months"),
        "aux_plans" => tr("settings-collection-aux-plans"),
        "attendance" => tr("settings-collection-attendance"),
        "ministry_log" => tr("settings-collection-ministry-log"),
        "ministry_carried" => tr("settings-collection-ministry-carried"),
        "personal_goals" => tr("settings-collection-personal-goals"),
        "events" => tr("settings-collection-events"),
        "service_presets" => tr("settings-collection-service-presets"),
        "service_meetings" => tr("settings-collection-service-meetings"),
        "notices" => tr("settings-collection-notices"),
        "witnessing" => tr("settings-collection-witnessing"),
        "shift_presets" => tr("settings-collection-shift-presets"),
        "shifts" => tr("settings-collection-shifts"),
        "midweek_weeks" => tr("settings-collection-midweek-weeks"),
        "midweek_settings" => tr("settings-collection-midweek-settings"),
        "weekend_weeks" => tr("settings-collection-weekend-weeks"),
        "weekend_settings" => tr("settings-collection-weekend-settings"),
        "talk_settings" => tr("settings-collection-talk-settings"),
        "other_congregations" => tr("settings-collection-other-congregations"),
        "visiting_speakers" => tr("settings-collection-visiting-speakers"),
        "speaker_talks" => tr("settings-collection-speaker-talks"),
        "outgoing_talks" => tr("settings-collection-outgoing-talks"),
        "duty_types" => tr("settings-collection-duty-types"),
        "duty_meetings" => tr("settings-collection-duty-meetings"),
        "cleaning" => tr("settings-collection-cleaning"),
        "maintenance_tasks" => tr("settings-collection-maintenance-tasks"),
        "maintenance_settings" => tr("settings-collection-maintenance-settings"),
        "maintenance_reports" => tr("settings-collection-maintenance-reports"),
        "announcements" => tr("settings-collection-announcements"),
        "files" => tr("settings-collection-files"),
        "territories" => tr("settings-collection-territories"),
        "territory_assignments" => tr("settings-collection-territory-assignments"),
        "territory_settings" => tr("settings-collection-territory-settings"),
        "territory_categories" => tr("settings-collection-territory-categories"),
        "territory_labels" => tr("settings-collection-territory-labels"),
        "assignment_labels" => tr("settings-collection-assignment-labels"),
        other => other.replace('_', " "),
    }
}

/// The key domain of a collection. Announcement files (`store::FILES`) are not a `Directory`
/// field but are sealed with the announcements' domain.
pub fn domain_of(collection: &str) -> Option<DomainId> {
    if collection == crate::store::FILES {
        return Some(SCHEDULE);
    }
    COLLECTIONS.iter().find(|c| c.name == collection).map(|c| c.domain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_directory_field_has_exactly_one_domain() {
        let json = serde_json::to_value(crate::people::Directory::default()).unwrap_or_default();
        let fields: std::collections::BTreeSet<String> = json.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
        let named: std::collections::BTreeSet<String> = COLLECTIONS.iter().filter(|c| c.name != DETAILS).map(|c| c.name.to_string()).collect();
        assert_eq!(named.len() + 1, COLLECTIONS.len(), "a collection is listed twice");
        assert_eq!(fields, named, "Directory fields and collections differ");
        assert_eq!(domain_of("weekend_weeks"), Some(DomainId::SCHEDULE));
        assert_eq!(domain_of("nope"), None);
        assert_eq!(domain_of(crate::store::FILES), domain_of("announcements"));
    }

    #[test]
    fn every_collection_has_a_name() {
        for c in COLLECTIONS {
            // A missing text shows its id.
            assert!(!label(c.name).starts_with("settings-"), "{} has no name", c.name);
        }
    }
}
