# service: English source texts. Ids start with "service-".
# Meetings for field service (M-15), public witnessing (M-08) and duties (M-05).

## Shared by meetings for field service and public witnessing

# "Thursday 3 December"
service-day-title = { $weekday } { $day } { $month }
service-status-not-sent = Not sent
service-status-changed = Changed · not sent
service-status-removed = Removed · not sent
service-presets = Presets
service-preset = Preset
service-add-preset = Add preset
service-preset-on = On
service-preset-saved = Preset saved.
service-preset-deleted = Preset deleted.
service-delete-preset-title = Delete this preset?
service-presets-locked = Only planners can change the presets
service-no-presets-title = No presets yet
service-no-presets-yet = No presets yet.
service-off-not-filled = Off: not filled
service-fill-month = Fill month
service-fill = Fill
service-fill-and-assign = Fill and assign
service-clear-month = Clear the month
service-send = Send
service-send-count = Send ({ $count })
service-send-title = Send { $month }?
service-clear-title = Clear { $month }?
service-month-cleared = The month is cleared.
service-changes-sent = { $count ->
    [one] 1 change sent.
   *[other] { $count } changes sent.
}
service-days-skipped = { $count ->
    [one] 1 day skipped: the congregation is away.
   *[other] { $count } days skipped: the congregation is away.
}
service-view-list = List
service-view-calendar = Calendar
service-view-statistics = Statistics
service-last-months = Last { $count } months
service-nothing-planned = Nothing planned for { $month }
service-appear-when-sent = They appear here when they are sent.
service-not-sent-help = Not sent yet: only planners see it.
service-changed-title = Changed, not sent yet
service-removed-title = Removed, not sent yet
service-keep-it = Keep it
service-delete-sent-message = It was sent: everyone still sees it until you send the month.
service-delete-unsent-message = It was not sent, so nobody else saw it.
service-place = Place
service-place-default = Kingdom Hall
service-place-example-hall = For example: Kingdom Hall
service-place-example-square = For example: Market square
service-start = Start
service-end = End
service-other-baptised = Other baptised publishers
service-warning-away = This person is away that day.
service-warning-not-at-this-time = This person is not available at this time.
service-nobody-has-privilege = Nobody has the privilege yet.
service-availability-per-preset = Availability per preset
service-fewest-first = Fewest available first: these are the hardest to fill.
service-available-of-total = { $count } of { $total } available
service-highlights = Highlights
service-fewest-available = Fewest available: { $preset }
service-most-available = Most available: { $preset }
service-stat-with-privilege = with the privilege
service-stat-on-average = on average

# Who fits a meeting or a shift
service-fit-available = Available
service-fit-not-at-this-time = Not available at this time
service-fit-already-conducts = Already conducts that day
service-fit-already-has-shift = Already has a shift that day
service-fit-away = Away
service-fit-not-supervisor = Not a shift supervisor
service-fit-other-gender = Other gender
service-fit-no-privilege = Without the privilege

# Form errors
service-error-choose-day = Choose a day.
service-error-time = Enter the time, for example 10:00.
service-error-place = Enter the place.
service-error-date = Enter the date.
service-error-preset-exists = There is already a preset for this day, time and place.
service-error-choose-from-list = Choose someone from the list.
service-error-start = Enter the start, for example 09:00.
service-error-end = Enter the end, for example 11:00.
service-error-end-after-start = The end must be after the start.
service-error-shift-needs-someone = A shift needs at least one person.
service-error-add-person = Add at least one person.
service-error-person-twice = Someone is in two places of this shift.

## Meetings for field service

service-meetings-title = Meetings for field service
service-meetings-subtitle = { $congregation } · Where and when to meet for the ministry, and who conducts
service-meetings-intro = The meetings for field service of { $month }. Changes appear here when they are sent.
# "Every Monday at 10:00"
service-preset-label = Every { $weekday } at { $time }
service-conductor = Conductor
service-no-conductor = No conductor
service-no-conductor-lower = no conductor
service-no-conductor-yet = No conductor yet
service-meetings-add = Add meeting
service-meetings-add-presets-first = Add the weekly meetings first (Presets).
service-meetings-filled-none = The month already has every meeting of the presets.
service-meetings-added = { $count ->
    [one] 1 meeting added.
   *[other] { $count } meetings added.
}
service-meetings-with-conductor = { $count ->
    [one] 1 with a conductor.
   *[other] { $count } with a conductor.
}
service-meetings-without-conductor = { $count ->
    [one] 1 without a conductor: nobody is available.
   *[other] { $count } without a conductor: nobody is available.
}
service-conductors-assigned = { $count ->
    [one] 1 conductor assigned.
   *[other] { $count } conductors assigned.
}
service-meetings-left-without = { $count ->
    [one] 1 meeting without a conductor: nobody is available.
   *[other] { $count } meetings without a conductor: nobody is available.
}
service-meetings-all-have-conductor = Every meeting already has a conductor.
service-meetings-export-empty = There are no meetings to export in this month.
service-meetings-export-csv = The meetings of the month, for spreadsheets
service-meetings-fill-help = Every preset on its days, without conductors
service-meetings-fill-assign-help = Every preset, and a conductor for each meeting
service-meetings-assign = Assign the empty ones
service-meetings-assign-help = A conductor for meetings that have none
service-meetings-clear-help = Delete every meeting of the month
service-meetings-send-new = { $count } new
service-meetings-send-changed = { $count } changed
service-meetings-send-removed = { $count } removed
# $changes: "2 new, 1 changed"
service-meetings-send-message = { $changes }. Everyone who can see the meetings for field service will see them as they are now.
service-meetings-clear-message = Every meeting of the month is deleted. Meetings that were sent stay visible to everyone until you send again.
service-meetings-nothing-help = Use Fill month to add the weekly meetings, or Add meeting for a single one.
service-meetings-nothing-help-no-presets = Add the weekly meetings in Presets, then use Fill month.
service-meetings-unsent = { $count ->
    [one] 1 change is not sent yet: only planners see it. Send when the month is ready.
   *[other] { $count } changes are not sent yet: only planners see them. Send when the month is ready.
}
service-meetings-no-conductor-count = { $count ->
    [one] 1 meeting has no conductor.
   *[other] { $count } meetings have no conductor.
}
service-meetings-all-sent = { $count ->
    [one] Everything is sent: everyone sees this meeting.
   *[other] Everything is sent: everyone sees these { $count } meetings.
}
service-meetings-empty-title = No meetings for field service this month
service-meetings-empty-planner = Fill the month from the presets, or add a meeting.
service-meetings-calendar-legend = Blue: sent. Yellow: not sent yet. Red: no conductor.
service-meetings-calendar-empty = No meetings for field service in this month.
service-meetings-presets-locked-help = Ask an administrator for write access to Meetings for field service.
service-meetings-presets-subtitle = { $congregation } · Meetings for field service: the weekly meetings and who can conduct them
service-stat-meetings = Meetings
service-stat-sent-meetings = sent meetings
service-stat-with-conductor = With a conductor
service-stat-conducted = Conducted
service-meetings-per-conductor = Meetings per conductor
service-meetings-count = { $count ->
    [one] 1 meeting
   *[other] { $count } meetings
}
service-most-meetings = Most meetings: { $name }
service-meetings-in-last-months = { $count ->
    [one] 1 meeting in the last { $months } months
   *[other] { $count } meetings in the last { $months } months
}
service-without-conductor-count = { $count } without a conductor
service-sent-nobody-conducted = Sent meetings that nobody conducted
service-without-meeting-count = { $count } without a meeting
service-meetings-presets-intro = The usual meetings of a week. Fill month adds them to every matching day, and assigns only people who can conduct that meeting.
service-meetings-nobody-can-conduct = Nobody can conduct yet
service-meetings-give-privilege = Give the privilege “Meeting for field service” in Users › Privileges.
service-meetings-presets-example = For example: every Monday at 10:00 at the Kingdom Hall.
service-can-conduct-count = { $count } of { $total } can conduct
service-meetings-preset-title = Weekly meeting
service-meetings-preset-description = A meeting for field service that happens every week.
service-meetings-preset-off-help = Off: Fill month skips it, for example for a few weeks. Meetings already made stay. Switch it on again when it is back.
service-who-can-conduct = Who can conduct it
service-who-can-conduct-help = { $count } of { $total } with the privilege. Tick who is available at this time: only they are assigned.
service-meetings-nobody-has-privilege = Nobody has the privilege “Meeting for field service” yet.
service-meetings-delete-preset-message = Meetings already made from it stay. Fill month no longer adds it.
service-meetings-preset-none = None: a one-off meeting
service-meetings-warning-no-privilege = This person does not have the privilege “Meeting for field service”.
service-meetings-warning-busy = This person already conducts another meeting that day.
service-meetings-saved = Meeting saved. Send it when the month is ready.
service-meetings-added-one = Meeting added. Send it when the month is ready.
service-meetings-dialog-description = When and where, and who conducts.
# $version: "Monday 2 November · 10:00 · Kingdom Hall · John Smith"
service-meetings-still-sees-sent = Everyone still sees the sent version: { $version }.
service-meetings-removed-help = Everyone still sees this meeting until you send the month.
service-meetings-kept = The meeting is kept.
service-meetings-delete-title = Delete this meeting?
service-meetings-deleted = Meeting deleted.

## Public witnessing

service-witnessing-subtitle = { $congregation } · Shifts at the carts and stands, and who takes part
service-witnessing-intro = The public witnessing shifts of { $month }. Changes appear here when they are sent.
# "Every Monday 09:00–11:00"
service-shift-preset-label = Every { $weekday } { $start }–{ $end }
service-role-supervisor = Shift supervisor
service-role-supervisor-short = Supervisor
service-role-supervisors = Shift supervisors
service-role-supervisors-short = Supervisors
service-role-brothers = Brothers
service-role-sisters = Sisters
service-role-anyone = Brothers or sisters
service-role-anyone-short = Anyone
service-needs-supervisors = { $count ->
    [one] 1 supervisor
   *[other] { $count } supervisors
}
service-needs-brothers = { $count ->
    [one] 1 brother
   *[other] { $count } brothers
}
service-needs-sisters = { $count ->
    [one] 1 sister
   *[other] { $count } sisters
}
service-needs-anyone = { $count ->
    [one] 1 brother or sister
   *[other] { $count } brothers or sisters
}
service-choose-supervisor = Choose a shift supervisor
service-choose-brother = Choose a brother
service-choose-sister = Choose a sister
service-choose-publisher = Choose a publisher
service-nobody-yet = Nobody yet
service-people-filled = { $count } of { $total } people
service-no-supervisor = No supervisor
service-shifts-add = Add shift
service-shifts-add-presets-first = Add the weekly shifts first (Presets), or switch one on.
service-shifts-filled-none = The month already has every shift of the presets.
service-shifts-added = { $count ->
    [one] 1 shift added.
   *[other] { $count } shifts added.
}
service-places-filled = { $count ->
    [one] 1 place filled.
   *[other] { $count } places filled.
}
service-places-empty = { $count ->
    [one] 1 place empty: nobody fits.
   *[other] { $count } places empty: nobody fits.
}
service-places-still-empty = { $count ->
    [one] 1 still empty: nobody fits.
   *[other] { $count } still empty: nobody fits.
}
service-every-place-filled = Every place already has someone.
service-shifts-export-empty = There are no shifts to export in this month.
service-shifts-export-csv = The shifts of the month, for spreadsheets
service-shifts-fill-help = Every preset on its days, without people
service-shifts-fill-assign-help = Every preset, and people for every place
service-shifts-assign = Assign the empty places
service-shifts-assign-help = People for places that have nobody
service-shifts-clear-help = Delete every shift of the month
service-shifts-send-new = { $count } new
service-shifts-send-changed = { $count } changed
service-shifts-send-removed = { $count } removed
# $changes: "2 new, 1 changed"
service-shifts-send-message = { $changes }. Everyone who can see public witnessing will see the shifts as they are now, and the people concerned get a notice.
service-shifts-clear-message = Every shift of the month is deleted. Shifts that were sent stay visible to everyone until you send again.
service-shifts-nothing-help = Use Fill month to add the weekly shifts from the presets, or Add shift for a single one.
service-shifts-unsent = { $count ->
    [one] 1 change is not sent yet: only planners see it.
   *[other] { $count } changes are not sent yet: only planners see them.
}
service-places-without-anyone = { $count ->
    [one] 1 place is without anyone.
   *[other] { $count } places are without anyone.
}
service-shifts-without-supervisor = { $count ->
    [one] 1 shift has no shift supervisor.
   *[other] { $count } shifts have no shift supervisor.
}
service-shifts-all-done = Everything is sent and every place is filled.
service-shifts-empty-title = No shifts this month
service-shifts-empty-planner = Fill the month from the presets, or add a shift.
service-shifts-calendar-legend = Blue: sent and full. Yellow: not sent yet or places empty. Red: nobody yet.
service-shifts-calendar-empty = No shifts in this month.
service-people-per-shift = People per shift
service-shifts-presets-locked-help = Ask an administrator for write access to Public witnessing.
service-shifts-presets-subtitle = { $congregation } · Public witnessing: the weekly shifts and the shift supervisors
service-shifts-presets-intro = The usual shifts of a week. Fill month adds them to every matching day, and assigns only people who are ticked as available.
service-shifts-nobody-can-take-part = Nobody can take part yet
service-shifts-give-privilege = Give the privilege “Public witnessing” in Users › Privileges.
service-supervisors-switch = Shifts have a supervisor
service-supervisors-switch-help = A brother or sister responsible for the people of the shift. Each preset says how many.
service-supervisors-count = { $count } of { $total } can be a shift supervisor.
service-choose-who = Choose who
service-shifts-presets-example = For example: every Tuesday 09:00–11:00 at the market square, with 1 supervisor and 2 publishers.
service-supervisors-dialog-description = Who can be a shift supervisor. Only people with the privilege “Public witnessing”.
service-supervisors-saved = Shift supervisors saved.
service-chosen-count = { $count } chosen.
service-shifts-preset-title = Weekly shift
service-shifts-preset-description = A public witnessing shift that happens every week.
service-shifts-preset-off-help = Off: Fill month skips it, for example for a few weeks. Shifts already made stay.
service-who-is-available = Who is available
service-who-is-available-help = { $count } of { $total } with the privilege. Tick who can take part at this time: only they are assigned.
service-shifts-nobody-has-privilege = Nobody has the privilege “Public witnessing” yet.
service-shifts-delete-preset-message = Shifts already made from it stay. Fill month no longer adds it.
service-shifts-preset-none = None: a one-off shift
service-place-empty = Empty
service-shifts-saved = Shift saved. Send it when the month is ready.
service-shifts-added-one = Shift added. Send it when the month is ready.
service-shifts-dialog-title = Public witnessing shift
service-shifts-dialog-description = When and where, and who takes part.
service-shifts-still-sees-sent = Everyone still sees the version you sent until you send the month.
service-shifts-removed-help = Everyone still sees this shift until you send the month.
service-shifts-kept = The shift is kept.
service-who-takes-part = Who takes part
service-who-takes-part-help = Tap someone to change them. × takes them out (an empty place goes away). How many of each kind a shift needs is set in its preset.
service-add-person = Add person
service-add-supervisor = Add supervisor
service-no-shift-supervisor = No shift supervisor
service-no-shift-supervisor-help = Shift supervisors are on, but nobody in this shift is one. Add a supervisor, or save it as it is.
service-shifts-delete-title = Delete this shift?
service-shifts-deleted = Shift deleted.
service-nobody-leave-empty = Nobody (leave empty)
service-stat-shifts = Shifts
service-stat-sent-shifts = sent shifts
service-stat-places-filled = Places filled
service-stat-took-part = Took part
service-shifts-per-person = Shifts per person
service-as-supervisor-count = { $count } as shift supervisor
service-shifts-count = { $count ->
    [one] 1 shift
   *[other] { $count } shifts
}
service-not-enough-for-shift = { $place } · not enough for one shift
service-most-shifts = Most shifts: { $name }
service-shifts-in-last-months = { $count ->
    [one] 1 shift in the last { $months } months
   *[other] { $count } shifts in the last { $months } months
}
service-without-shift-count = { $count } without a shift

## Duties (Departments)

service-department-audio-video = Audio, video and stage
service-department-attendants = Attendants
service-department-microphones = Microphones
service-department-cleaning = Cleaning
service-department-maintenance = Maintenance
# Names of the duty types a new congregation starts with (they can be renamed).
service-duty-audio = Audio
service-duty-video = Video
service-duty-stage = Stage
service-duty-zoom-host = Zoom host
service-duty-zoom-attendant = Zoom attendant
service-duty-entrance = Entrance
service-duty-hall = Hall
service-duty-roving-microphones = Roving microphones
# A duty with more people: "Hall 2"
service-duty-numbered = { $name } { $number }
service-duty-removed = Removed duty
# Title of the notices about duties: "Duties · Midweek meeting"
service-duties-notice-title = Duties · { $meeting }
service-error-duty-name = Enter a name for the duty.
service-error-duty-not-scheduled = Cleaning and maintenance are not scheduled per meeting.
service-error-duty-name-taken = This department already has a duty with this name.
service-error-duty-slots = A duty has 1 to { $max } people per meeting.
service-error-duty-meeting = Choose at least one meeting.
service-error-duty-gone = This duty no longer exists.
service-error-duty-fewer-places = This duty has fewer places.
service-error-may-not-do-duty = { $name } may not do this duty.
service-error-cleaning-weeks = Each group cleans at least one week.
service-error-cleaning-start = Enter the first week of the rota.
service-error-maintenance-title = Enter what has to be done.
service-error-maintenance-due = Enter the due date as a date.
service-error-maintenance-every = A repeating task repeats after at least one day.
