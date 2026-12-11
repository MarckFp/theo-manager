# people: English source texts. Ids start with "people-".
# Families, field service groups, privileges, absences, events.

## Shared in this area

people-all-users = All users
people-members = Members
people-members-count = { $count ->
    [one] { $count } member
   *[other] { $count } members
}
people-people-shown = { $total ->
    [one] { $shown } of { $total } person
   *[other] { $shown } of { $total } people
}
people-whole-congregation = Whole congregation
people-chosen-people = Chosen people
people-first-day = First day
people-last-day = Last day
people-choose = Choose…
people-choose-person = Choose a person…
people-close = Close
people-continue = Continue
people-please-check = Please check
people-check-fields = Check the fields marked in red.
people-delete-named = Delete { $name }?
people-deleted-named = { $name } was deleted.
people-after-saving = After saving
people-when = When
people-when-now = Now
people-when-away-now = Away now
people-when-upcoming = Coming up
people-when-past = Past
people-status-current = Current

## Errors (checked before saving)

people-error-title = Enter a title.
people-error-first-day = Enter the first day.
people-error-last-day = Enter the last day.
people-error-last-before-first = The last day cannot be before the first day.
people-error-person = Choose a person.
people-error-person-or-congregation = Choose a person, or the whole congregation.
people-error-event-people = Choose at least one person, or make it for the whole congregation.

## Families

people-family-of = Family of { $name }
people-families-subtitle = { $congregation } · Families, their head and how members are related
people-families-search = Search by member name
people-families-shown = { $total ->
    [one] { $shown } of { $total } family
   *[other] { $shown } of { $total } families
}
people-families-none = No families yet
people-families-none-help = Add a family, or add a relative on a person’s page.
people-families-none-match = No families match
people-size-5-or-more = 5 or more
people-family-add = Add family
people-family-add-help = Choose two people who are not in a family yet. You can add more members on the family page.
people-family-add-error = Choose the head, another person and how they are related.
people-family-added = Family added.
people-family-head-help = The main contact of the family.
people-family-head-help-named = The main contact of the family. The family is named after the head.
people-family-another-member = Another member
people-family-relation-to-head = This member is the head’s
people-family-not-found = Family not found
people-family-missing = This family does not exist
people-family-missing-help = It may have been removed.
people-family-member = Family member
people-family-head-saved = Family head saved.
people-family-delete = Delete family
people-family-moved-title = This family moved away
people-family-moved-help = All its members moved away. They are kept for 1 year.
people-family-relationships-hint = Relationships are shown from the head’s point of view. To change a relationship, open the person and use their Family card.
people-family-remove-member = Remove from family
people-family-removed-last = Removed. Only one member was left, so the family was removed.
people-family-member-removed = Removed from the family.
people-family-delete-message = The family is removed. Its members and their data stay; they just have no family.
people-family-deleted = Family deleted.
people-family-member-added = Member added.
people-family-add-member = Add member
people-family-add-member-help = Only people who are not in a family are listed.
people-family-relation-to = This person is { $name }’s

## Field service groups

people-group-role = Role
people-group-assistant-named = Assistant: { $name }
people-group-no-leaders = No overseer or assistant yet
people-groups-export-title = { $congregation } · Field service groups
people-groups-export-subtitle = { $groups ->
    [one] { $groups } group
   *[other] { $groups } groups
} · { $people ->
    [one] { $people } person
   *[other] { $people } people
}
people-group-no-overseer = No overseer
people-group-no-assistant = No assistant
people-group-irregular-count = { $count } irregular or inactive
people-groups-nothing-to-export = There are no groups to export yet.
people-groups-subtitle = { $congregation } · Groups, overseers and assistants
people-groups-csv-description = All groups, one row per person
people-group-add = Add group
people-groups-unassigned = { $count ->
    [one] { $count } publisher is not in a group
   *[other] { $count } publishers are not in a group
}
people-groups-unassigned-help = Every publisher should belong to a field service group.
people-groups-show-unassigned = Show them
people-groups-none = No field service groups yet
people-groups-none-help = Create the groups of { $congregation }, then add their publishers.
people-groups-search = Search by group or member name
people-groups-shown = { $total ->
    [one] { $shown } of { $total } group
   *[other] { $shown } of { $total } groups
}
people-groups-none-match = No groups match
people-groups-none-match-help = Try another search.
people-group-not-found = Group not found
people-group-missing = This group does not exist
people-group-missing-help = It may have been deleted.
people-group-new = New group
people-group-new-subtitle = A group of publishers with an overseer and an assistant.
people-group-delete-consequence = { $count ->
    [one] { $count } person will have no field service group, unless they lead another group.
   *[other] { $count } people will have no field service group, unless they lead another group.
}
people-group-added = Group added. Now add its members.
people-group-name-help = For example the area or the place where the group meets.
people-group-overseer = Group overseer
people-group-assistant = Group assistant
people-group-leaders-help = Only baptised brothers. Elders and ministerial servants are listed first. The overseer and the assistant are always members of the group.
people-group-no-members = No members yet.
people-group-remove-member = Remove from group
people-group-member-removed = Removed from the group.
people-activity-active-help = A report every month
people-activity-irregular-help = Some months without a report
people-activity-inactive-help = No report in 6 months
people-activity-period = Field service reports of the last 6 complete months.
people-age-years = { $age } years
people-group-all-birthdays = All members have a birthday
people-group-birthdays = { $total ->
    [one] { $count } of { $total } member has a birthday
   *[other] { $count } of { $total } members have a birthday
}
people-group-in-numbers = Members in numbers
people-appointed = Appointed
people-group-pioneers-help = Regular and special pioneers, missionaries
people-group-continuous-auxiliary = Continuous auxiliary pioneers
people-every-month = Every month
people-average-age = Average age
people-group-after-saving-help = You can add the members of the group.
people-group-delete-message = The group is removed. Its members and their data stay.
people-group-now-in = now in { $group }
people-group-leads = leads { $group }
people-group-candidate-no-group = { $kind } · no group
people-group-add-members = Add members
people-group-add-members-help = Only publishers without a group are listed. To move someone, remove them from their group first.
people-group-add-members-count = { $count ->
    [one] Add { $count } member
   *[other] Add { $count } members
}
people-group-members-added = { $count ->
    [one] { $count } member added.
   *[other] { $count } members added.
}
people-group-everyone-has-group = Every publisher is already in a group.
people-group-no-candidates-match = Nobody without a group matches this search.

## Privileges

people-privileges-title = Privileges
people-privileges-subtitle = { $congregation } · What each person may take part in
people-privilege = Privilege
people-no-privileges = No privileges
people-by-person = By person
people-by-privilege = By privilege
people-privileges-open-person-hint = To open a person’s page instead, use Users › All users.
people-privilege-holders-title = Who has this privilege
people-privilege-who-may = Who may have it: { $rule }. { $holders ->
    [one] { $holders } of { $eligible } has it.
   *[other] { $holders } of { $eligible } have it.
}
people-privilege-nobody-eligible = Nobody here may have this privilege
people-privilege-nobody-eligible-help = Change the filters, or choose another privilege.
people-privilege-hidden = { $count ->
    [one] { $count } person in the list may not have this privilege, so they are not shown.
   *[other] { $count } people in the list may not have this privilege, so they are not shown.
}
people-privileges-not-shown = { $count ->
    [one] { $count } privilege is not shown: the type “{ $kind }” may not have it.
   *[other] { $count } privileges are not shown: the type “{ $kind }” may not have them.
}
people-privileges-dialog-title = Privileges · { $name }
people-privileges-dialog-help = Tap to give or take a privilege. Changes are saved at once.
people-privileges-visitors = Visitors have no privileges.
people-privileges-none-yet = No privileges yet.
people-privileges-edit = Edit privileges

# Who may have a privilege
people-rule-baptised-male = Baptised brothers
people-rule-male = Brothers, also Bible students
people-rule-baptised = Baptised publishers
people-rule-anyone = Everyone except visitors

# Sections of the privileges
people-section-both-meetings = Both meetings
people-section-duties = Duties
people-section-other = Ministry and care

# The privileges
people-privilege-mw-chairman-full = Chairman (midweek meeting)
people-privilege-we-chairman-full = Chairman (weekend meeting)
people-privilege-aux-chairman = Auxiliary classroom chairman
people-privilege-treasures = Treasures From God’s Word
people-privilege-gems = Spiritual gems
people-privilege-bible-reading = Bible reading
people-privilege-ministry-discussion = Field ministry discussion
people-privilege-starting = Starting a conversation
people-privilege-following-up = Following up
people-privilege-making-disciples = Making disciples
people-privilege-assistant = Assistant
people-privilege-student-talk = Student talk
people-privilege-living = Living as Christians
people-privilege-cbs-conductor = Congregation Bible Study
people-privilege-cbs-reader = Congregation Bible Study reader
people-privilege-public-talk-away = Public talk in other congregations
people-privilege-wt-conductor = Watchtower Study conductor
people-privilege-wt-reader = Watchtower Study reader
people-privilege-interpreter = Interpreter
people-privilege-attendant = Attendant
people-privilege-zoom = Zoom attendant
people-privilege-entrance = Entrance attendant
people-privilege-stage = Stage
people-privilege-audio = Audio
people-privilege-video = Video
people-privilege-microphones = Microphones
people-privilege-cleaning = Cleaning
people-privilege-hospitality = Hospitality
people-privilege-elderly-care = Elderly care

## Absences

people-absences-title = Absences
people-absences-subtitle = { $congregation } · Who is away when. Schedules do not assign people while they are away.
people-absence = Absence
people-absence-add = Add absence
people-absence-who = Who
people-absence-one-person = One person
people-absences-shown = { $total ->
    [one] { $shown } of { $total } absence
   *[other] { $shown } of { $total } absences
}
people-absences-none = No absences here
people-absences-none-help = Add one, or change the filters.
people-absence-everyone-tag = Everyone
people-absence-event-tag = Event
people-absence-event-title = Absence from an event
people-absence-event-alert = Changed with its event
people-absence-from-event = It comes from the event “{ $title }” ({ $period }). It changes with the event: open Events to change or delete it.
people-absence-from-hidden-event = It comes from an event you cannot see. It changes with the event.
people-open-events = Open events
people-absence-saved = { $count ->
    [one] Absence saved.
   *[other] Absence saved for { $count } people.
}
people-absences-deleted = { $count ->
    [one] Absence deleted.
   *[other] { $count } absences deleted.
}
people-absence-family-title = Is the family away too?
people-absence-family-help = { $name } is away { $period }. Choose the family members who are away too.
people-absence-only = Only { $name }
people-absence-save-for = Save for { $count } people
people-absence-dialog-help = From the first to the last day (both included), for one person or the whole congregation.
people-absence-notes-help = Optional. Only shown here, not in the list.
people-absence-delete-title = Delete this absence?
people-absence-delete-family-help = These family members have the same absence. Choose whose absence to delete too.
people-absence-delete-message = Schedules can assign them again on these days.

## Events

people-events-title = Events
people-events-subtitle = { $congregation } · Conventions, assemblies, the Memorial, the circuit overseer’s visit and more
people-event = Event
people-event-add = Add event
people-view-list = List
people-view-calendar = Calendar
people-event-for = For
people-events-search = Search events
people-events-shown = { $total ->
    [one] { $shown } of { $total } event
   *[other] { $shown } of { $total } events
}
people-events-none = No events yet
people-events-none-match = No events match
people-events-none-help = Add an event, or change the filters.
people-event-away-tag = Away from meetings
people-events-none-in-month = No events in this month.
people-event-absence-help-everyone = The whole congregation is away from its own meetings on these days (for example at a convention or an assembly). It shows in Users › Absences.
people-event-absence-help-people = The chosen people are away from the meetings on these days. It shows in Users › Absences.
people-event-private-help = Only these people and the administrators see this event. { $count } chosen.
people-event-saved = Event saved.
people-event-added = Event added.
people-event-dialog-help = Choose a type to fill in the usual title and days, then change what you need.
people-event-title-placeholder = For example: Kingdom Hall cleaning day
people-event-absence-everyone = Create an absence for the whole congregation
people-event-absence-people = Create an absence for the chosen people
people-event-delete-title = Delete this event?
people-event-delete-with-absences = The event and the absences it created are removed.
people-event-delete-message = The event is removed.
people-event-deleted = Event deleted.

# Kinds of event; also the title a new event starts with.
people-event-kind-regional-convention = Regional convention
people-event-kind-circuit-assembly = Circuit assembly
people-event-kind-memorial = Memorial
people-event-kind-co-visit = Circuit overseer’s visit
people-event-kind-custom = Custom event
people-privilege-maintenance = Maintenance
people-limit-reached = A congregation keeps at most { $max } people, those who moved away too. Delete someone who moved away first.
people-error-absence-not-yours = You can change only the absences you added yourself.
people-my-absences = My absences
people-my-absences-subtitle = When you are away, so nobody gives you an assignment then
people-my-absences-none = No absences
people-my-absences-none-help = Add the days you will be away (holidays, a trip, a hospital stay). Planners then leave you out on those days.
people-my-absences-others-help = Absences the congregation added for you change only on the Absences page.
people-my-absence-dialog-help = The days you are away, both included. Planners see them; notes only they read.
people-absence-by-congregation = Added by the congregation
people-absence-own-tag = Added by them
people-absence-own-title = { $name } added this absence
people-absence-own-help = They added it in My absences, and only they can change it there.
people-absence-witnessing-only = Only public witnessing and field service meetings
people-absence-witnessing-only-help = They still get meeting parts and other duties. Only public witnessing shifts and field service meetings leave them out.
people-absence-witnessing-tag = Witnessing only
