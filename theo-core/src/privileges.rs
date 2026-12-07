//! Privileges (M-01): what each person may take part in. Rules:
//! `docs/model/m01-people.md`, "Privileges".
//!
//! Privileges are not app permissions: they say who can be assigned to a part or a duty.
//! Permissions (M-02) say what an account may see and change in the app.

use crate::people::{Directory, Gender, Person, PublisherType};
use theo_i18n::tr;

/// Who may have a privilege. Visitors never have privileges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Baptised brothers.
    BaptisedMale,
    /// Brothers, also Bible students and unbaptised publishers.
    Male,
    /// Baptised publishers (brothers and sisters).
    Baptised,
    /// Everyone except visitors.
    Anyone,
}

impl Rule {
    pub fn label(self) -> String {
        match self {
            Rule::BaptisedMale => tr("people-rule-baptised-male"),
            Rule::Male => tr("people-rule-male"),
            Rule::Baptised => tr("people-rule-baptised"),
            Rule::Anyone => tr("people-rule-anyone"),
        }
    }

    pub fn allows(self, ty: PublisherType, gender: Gender) -> bool {
        if ty == PublisherType::Visitor {
            return false;
        }
        match self {
            Rule::BaptisedMale => ty.is_baptised() && gender == Gender::Male,
            Rule::Male => gender == Gender::Male,
            Rule::Baptised => ty.is_baptised(),
            Rule::Anyone => true,
        }
    }
}

/// Where a privilege is used; also the sections of the privileges dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Section {
    BothMeetings,
    Midweek,
    Weekend,
    Duties,
    Other,
}

impl Section {
    pub const ALL: [Section; 5] = [Section::BothMeetings, Section::Midweek, Section::Weekend, Section::Duties, Section::Other];
    pub fn label(self) -> String {
        match self {
            Section::BothMeetings => tr("people-section-both-meetings"),
            Section::Midweek => tr("common-midweek-meeting"),
            Section::Weekend => tr("common-weekend-meeting"),
            Section::Duties => tr("people-section-duties"),
            Section::Other => tr("people-section-other"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Privilege {
    Prayer,
    MidweekChairman,
    AuxiliaryChairman,
    Treasures,
    SpiritualGems,
    BibleReading,
    FieldMinistryDiscussion,
    StartingConversation,
    FollowingUp,
    MakingDisciples,
    Assistant,
    StudentTalk,
    LivingAsChristians,
    BibleStudyConductor,
    BibleStudyReader,
    WeekendChairman,
    PublicTalk,
    PublicTalkAway,
    WatchtowerConductor,
    WatchtowerReader,
    Attendant,
    ZoomAttendant,
    EntranceAttendant,
    Stage,
    Audio,
    Video,
    Microphones,
    Cleaning,
    Hospitality,
    Interpreter,
    FieldServiceMeeting,
    PublicWitnessing,
    ElderlyCare,
    /// Kingdom Hall maintenance tasks (only people with it take part).
    Maintenance,
}

use Privilege as P;

/// (privilege, stored value, section, rule), in display order.
const TABLE: [(Privilege, &str, Section, Rule); 34] = [
    (P::Prayer, "prayer", Section::BothMeetings, Rule::BaptisedMale),
    (P::MidweekChairman, "mw-chairman", Section::Midweek, Rule::BaptisedMale),
    (P::AuxiliaryChairman, "aux-chairman", Section::Midweek, Rule::BaptisedMale),
    (P::Treasures, "treasures", Section::Midweek, Rule::BaptisedMale),
    (P::SpiritualGems, "gems", Section::Midweek, Rule::BaptisedMale),
    (P::BibleReading, "bible-reading", Section::Midweek, Rule::Male),
    (P::FieldMinistryDiscussion, "ministry-discussion", Section::Midweek, Rule::BaptisedMale),
    (P::StartingConversation, "starting", Section::Midweek, Rule::Anyone),
    (P::FollowingUp, "following-up", Section::Midweek, Rule::Anyone),
    (P::MakingDisciples, "making-disciples", Section::Midweek, Rule::Anyone),
    (P::Assistant, "assistant", Section::Midweek, Rule::Anyone),
    (P::StudentTalk, "student-talk", Section::Midweek, Rule::BaptisedMale),
    (P::LivingAsChristians, "living", Section::Midweek, Rule::BaptisedMale),
    (P::BibleStudyConductor, "cbs-conductor", Section::Midweek, Rule::BaptisedMale),
    (P::BibleStudyReader, "cbs-reader", Section::Midweek, Rule::BaptisedMale),
    (P::WeekendChairman, "we-chairman", Section::Weekend, Rule::BaptisedMale),
    (P::PublicTalk, "public-talk", Section::Weekend, Rule::BaptisedMale),
    (P::PublicTalkAway, "public-talk-away", Section::Weekend, Rule::BaptisedMale),
    (P::WatchtowerConductor, "wt-conductor", Section::Weekend, Rule::BaptisedMale),
    (P::WatchtowerReader, "wt-reader", Section::Weekend, Rule::Baptised),
    (P::Interpreter, "interpreter", Section::Weekend, Rule::Baptised),
    (P::Attendant, "attendant", Section::Duties, Rule::Baptised),
    (P::ZoomAttendant, "zoom", Section::Duties, Rule::Baptised),
    (P::EntranceAttendant, "entrance", Section::Duties, Rule::Baptised),
    (P::Stage, "stage", Section::Duties, Rule::Baptised),
    (P::Audio, "audio", Section::Duties, Rule::Baptised),
    (P::Video, "video", Section::Duties, Rule::Baptised),
    (P::Microphones, "microphones", Section::Duties, Rule::Baptised),
    (P::Cleaning, "cleaning", Section::Duties, Rule::Anyone),
    (P::Maintenance, "maintenance", Section::Duties, Rule::Anyone),
    (P::Hospitality, "hospitality", Section::Other, Rule::Baptised),
    (P::FieldServiceMeeting, "fs-meeting", Section::Other, Rule::Baptised),
    (P::PublicWitnessing, "public-witnessing", Section::Other, Rule::Baptised),
    (P::ElderlyCare, "elderly-care", Section::Other, Rule::Anyone),
];

impl Privilege {
    pub fn all() -> impl Iterator<Item = Privilege> {
        TABLE.iter().map(|t| t.0)
    }
    fn row(self) -> &'static (Privilege, &'static str, Section, Rule) {
        TABLE.iter().find(|t| t.0 == self).unwrap_or(&TABLE[0])
    }
    pub fn value(self) -> &'static str {
        self.row().1
    }
    /// The name of the privilege, in the language in use.
    pub fn label(self) -> String {
        match self {
            P::Prayer => tr("common-prayer"),
            P::MidweekChairman | P::WeekendChairman => tr("common-chairman"),
            P::AuxiliaryChairman => tr("people-privilege-aux-chairman"),
            P::Treasures => tr("people-privilege-treasures"),
            P::SpiritualGems => tr("people-privilege-gems"),
            P::BibleReading => tr("people-privilege-bible-reading"),
            P::FieldMinistryDiscussion => tr("people-privilege-ministry-discussion"),
            P::StartingConversation => tr("people-privilege-starting"),
            P::FollowingUp => tr("people-privilege-following-up"),
            P::MakingDisciples => tr("people-privilege-making-disciples"),
            P::Assistant => tr("people-privilege-assistant"),
            P::StudentTalk => tr("people-privilege-student-talk"),
            P::LivingAsChristians => tr("people-privilege-living"),
            P::BibleStudyConductor => tr("people-privilege-cbs-conductor"),
            P::BibleStudyReader => tr("people-privilege-cbs-reader"),
            P::PublicTalk => tr("common-public-talk"),
            P::PublicTalkAway => tr("people-privilege-public-talk-away"),
            P::WatchtowerConductor => tr("people-privilege-wt-conductor"),
            P::WatchtowerReader => tr("people-privilege-wt-reader"),
            P::Interpreter => tr("people-privilege-interpreter"),
            P::Attendant => tr("people-privilege-attendant"),
            P::ZoomAttendant => tr("people-privilege-zoom"),
            P::EntranceAttendant => tr("people-privilege-entrance"),
            P::Stage => tr("people-privilege-stage"),
            P::Audio => tr("people-privilege-audio"),
            P::Video => tr("people-privilege-video"),
            P::Microphones => tr("people-privilege-microphones"),
            P::Cleaning => tr("people-privilege-cleaning"),
            P::Maintenance => tr("people-privilege-maintenance"),
            P::Hospitality => tr("people-privilege-hospitality"),
            P::FieldServiceMeeting => tr("common-meeting-for-field-service"),
            P::PublicWitnessing => tr("common-public-witnessing"),
            P::ElderlyCare => tr("people-privilege-elderly-care"),
        }
    }
    pub fn section(self) -> Section {
        self.row().2
    }
    pub fn rule(self) -> Rule {
        self.row().3
    }
    /// The label with its meeting where the label alone is ambiguous ("Chairman").
    pub fn full_label(self) -> String {
        match self {
            P::MidweekChairman => tr("people-privilege-mw-chairman-full"),
            P::WeekendChairman => tr("people-privilege-we-chairman-full"),
            _ => self.label(),
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        TABLE.iter().find(|t| t.1 == s).map(|t| t.0)
    }
    pub fn allowed_for(self, ty: PublisherType, gender: Gender) -> bool {
        self.rule().allows(ty, gender)
    }
}

impl Directory {
    /// Current people who may have the privilege.
    pub fn eligible_for(&self, privilege: Privilege) -> Vec<&Person> {
        self.people.iter().filter(|p| p.moved_away.is_none() && privilege.allowed_for(p.publisher_type, p.gender)).collect()
    }

    /// Gives or takes a privilege. Ignored when the person may not have it.
    pub fn set_privilege(&mut self, person: u32, privilege: Privilege, on: bool) {
        if let Some(p) = self.people.iter_mut().find(|p| p.id == person) {
            if on && privilege.allowed_for(p.publisher_type, p.gender) {
                p.privileges.insert(privilege);
            } else {
                p.privileges.remove(&privilege);
            }
        }
    }

    /// Privileges a person would lose with this type and gender (shown before saving).
    pub fn privileges_lost(&self, person: u32, ty: PublisherType, gender: Gender) -> Vec<Privilege> {
        self.person(person).map(|p| p.privileges.iter().copied().filter(|x| !x.allowed_for(ty, gender)).collect()).unwrap_or_default()
    }

    /// Removes privileges the person no longer qualifies for (after a change of type or gender).
    pub(crate) fn prune_privileges(&mut self, person: u32) {
        if let Some(p) = self.people.iter_mut().find(|p| p.id == person) {
            let (ty, g) = (p.publisher_type, p.gender);
            p.privileges.retain(|x| x.allowed_for(ty, g));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_follow_the_list() {
        use PublisherType as T;
        let (m, f) = (Gender::Male, Gender::Female);
        // Baptised brothers only.
        assert!(P::Prayer.allowed_for(T::BaptisedPublisher, m));
        assert!(!P::Prayer.allowed_for(T::BaptisedPublisher, f));
        assert!(!P::Prayer.allowed_for(T::UnbaptisedPublisher, m));
        // Bible reading: every brother, also Bible students, but not visitors.
        assert!(P::BibleReading.allowed_for(T::Student, m));
        assert!(!P::BibleReading.allowed_for(T::Student, f));
        assert!(!P::BibleReading.allowed_for(T::Visitor, m));
        // Student parts: everyone except visitors.
        assert!(P::StartingConversation.allowed_for(T::Student, f));
        assert!(!P::StartingConversation.allowed_for(T::Visitor, f));
        // Duties: baptised publishers, brothers and sisters.
        assert!(P::Audio.allowed_for(T::RegularPioneer, f));
        assert!(!P::Audio.allowed_for(T::UnbaptisedPublisher, m));
        assert_eq!(Privilege::all().count(), 34);
    }

    #[test]
    fn privileges_are_removed_when_the_person_no_longer_qualifies() {
        let mut d = crate::demo::demo_directory(40);
        d.set_privilege(1, P::Prayer, true);
        assert!(d.person(1).is_some_and(|p| p.privileges.contains(&P::Prayer)));
        assert!(d.privileges_lost(1, PublisherType::UnbaptisedPublisher, Gender::Male).contains(&P::Prayer));
        // A sister cannot be given a brothers' privilege.
        d.set_privilege(2, P::Prayer, true);
        assert!(d.person(2).is_some_and(|p| !p.privileges.contains(&P::Prayer)));
    }
}
