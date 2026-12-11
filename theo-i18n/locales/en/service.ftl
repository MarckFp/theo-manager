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
service-shifts-add-presets-first = Add the weekly shifts first (Schedules), or switch one on.
service-shifts-filled-none = The month already has every shift of the schedules.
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
service-shifts-fill-help = Every schedule on its days, without people
service-shifts-fill-assign-help = Every schedule, and people for every place
service-shifts-assign = Assign the empty places
service-shifts-assign-help = People for places that have nobody
service-shifts-clear-help = Delete every shift of the month
service-shifts-send-new = { $count } new
service-shifts-send-changed = { $count } changed
service-shifts-send-removed = { $count } removed
# $changes: "2 new, 1 changed"
service-shifts-send-message = { $changes }. Everyone who can see public witnessing will see the shifts as they are now, and the people concerned get a notice.
service-shifts-clear-message = Every shift of the month is deleted. Shifts that were sent stay visible to everyone until you send again.
service-shifts-nothing-help = Use Fill month to add the weekly shifts from the schedules, or Add shift for a single one.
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
service-shifts-empty-planner = Fill the month from the schedules, or add a shift.
service-shifts-calendar-legend = Blue: sent and full. Yellow: not sent yet or places empty. Red: nobody yet.
service-shifts-calendar-empty = No shifts in this month.
service-people-per-shift = People per shift
service-shifts-presets-locked-help = Ask an administrator for write access to Public witnessing.
service-shifts-presets-subtitle = { $congregation } · Public witnessing: the weekly shifts and the shift supervisors
service-shifts-presets-intro = The usual shifts of a week. Fill month adds them to every matching day, and assigns only people who are ticked as available.
service-shifts-nobody-can-take-part = Nobody can take part yet
service-shifts-give-privilege = Give the privilege “Public witnessing” in Users › Privileges.
service-supervisors-switch = Shifts have a supervisor
service-supervisors-switch-help = A brother or sister responsible for the people of the shift. Each schedule says how many.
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
service-who-takes-part-help = Tap someone to change them. × takes them out (an empty place goes away). How many of each kind a shift needs is set in its schedule.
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
service-duty-busy-other = { $meeting }: { $what }
service-duties-notice-title-department = { $meeting } · { $department }

# Departments (duties, cleaning, maintenance)
service-duties-subtitle = { $congregation } · both meetings of each week
service-duties-fill-help = The best free candidate for every empty place (who has nothing else that week first)
service-duties-send-message = Everyone who can see { $department } sees the duties as they are now, and only the people whose duties are new, changed or removed get a notice. Other departments are sent on their own pages.
service-duties-sent = { $count ->
    [one] 1 meeting sent.
   *[other] { $count } meetings sent.
}
service-duties-count = { $count ->
    [one] 1 duty
   *[other] { $count } duties
}
service-week-of = Week of { $date }
service-no-duty-types = No duties yet
service-no-duty-types-help = Add the duties of this department in Duty types (Settings).
service-no-duties-at-meeting = No duties of this department at this meeting.
service-place-number = Place { $number }
service-duty-optional = Optional
service-duty-optional-help = An empty place is fine (for example a Zoom attendant when nobody follows online): it does not count as missing.
service-choose-duty-help = { $meeting } · { $day } · Who has nothing else that week and has gone longest without this duty first.
service-choose-nobody = Nobody may do this duty. Give the privilege in Users › Privileges, or change who may do it in Duty types.
service-group-busy-week = Already has something that week
service-last-this-duty = This duty { $when }
service-never-this-duty = Never had this duty
service-last-duty = Last duty { $when }
service-never-duty = Never had a duty here
service-duty-types = Duty types
service-duty-types-help = What is done at the meetings, by how many people, and who may do it. The order here is the order on the page.
service-duty-add = Add a duty
service-duty-edit = Change the duty
service-duty-people = People per meeting
service-duty-people-help = 1 to 10.
service-duty-who = Who may do it
service-duty-who-people = Chosen people
service-duty-who-privilege = Privilege { $privilege }
service-duty-who-nobody = Nobody chosen
service-duty-both-meetings = Both meetings
service-duty-saved = Duty saved.
service-duty-deleted = Duty deleted.
service-duty-delete-title = Delete this duty?
service-duty-delete-message = Its places are removed from meetings that are not sent. Sent meetings keep what was sent.
service-stat-with-duty = Had a duty
service-stat-who-may = of those who may
service-stat-per-person = Duties per person
service-stat-never = Never had one
service-stat-never-help = in this period
service-stat-nobody = Nobody may do these duties yet.
service-stat-per-duty = Places filled per duty
service-stat-longest = Longest without a duty
service-cleaning-subtitle = { $congregation } · who cleans and when
service-cleaning-add = Add a schedule
service-cleaning-edit = Change the schedule
service-cleaning-times = Times
service-cleaning-schedules = Schedules
service-cleaning-none = No cleaning schedules yet
service-cleaning-none-help = They appear here when the cleaning is planned.
service-cleaning-none-help-planner = Add a schedule: after the meetings, every few weeks or once a month, by the field service groups in turn, by chosen people or by anyone.
service-cleaning-no-times = No cleaning this month.
service-cleaning-cancelled = No cleaning
service-cleaning-changed = Changed
service-cleaning-past = Past
service-cleaning-away = { $count ->
    [one] 1 away
   *[other] { $count } away
}
service-cleaning-group-people = { $group } ({ $count })
service-cleaning-change-help = { $schedule } · Another group or other people for this time only, or no cleaning.
service-cleaning-change-saved = This time is changed.
service-cleaning-group = Group
service-cleaning-cancel-time = No cleaning this time
service-cleaning-undo-change = Back to the schedule
service-cleaning-when = When
service-cleaning-who = Who
service-cleaning-when-after = After the meetings
service-cleaning-when-weeks = Every few weeks
service-cleaning-when-monthly = Once a month
service-cleaning-after-both = After the midweek and weekend meetings
service-cleaning-after-midweek = After the midweek meeting
service-cleaning-after-weekend = After the weekend meeting
service-cleaning-every-week = Every { $weekday }
service-cleaning-every-weeks = Every { $count } weeks on { $weekday }
service-cleaning-monthly = Every { $nth } { $weekday } of the month
service-cleaning-nth-1 = first
service-cleaning-nth-2 = second
service-cleaning-nth-3 = third
service-cleaning-nth-4 = fourth
service-cleaning-nth-last = last
service-cleaning-every-how-many = Every how many weeks
service-cleaning-weekday = Day
service-cleaning-which = Which
service-cleaning-time-help = Optional.
service-cleaning-who-groups-short = Groups in turn
service-cleaning-who-people-short = Chosen people
service-cleaning-who-everyone-short = Anyone
service-cleaning-who-groups = { $count ->
    [one] The group { $names }
   *[other] { $count } groups in turn: { $names }
}
service-cleaning-who-people = { $count } people in turn, { $per } at a time
service-cleaning-who-everyone = Any publisher in turn, { $per } at a time
service-cleaning-times-each = Times in a row for each group
service-cleaning-per-time = People each time
service-cleaning-groups-help = The groups take turns in the order you choose them.
service-cleaning-everyone-help = Every publisher takes a turn, in name order; people who are away that day are skipped.
service-cleaning-dialog-help = When the cleaning is and who does it. People who are away are skipped.
service-cleaning-name-placeholder = For example: After the meetings
service-cleaning-saved = Schedule saved.
service-cleaning-deleted = Schedule deleted.
service-cleaning-delete-title = Delete this schedule?
service-cleaning-delete-message = Its times and their changes are removed.
service-cleaning-error-name = Enter a name for the schedule.
service-cleaning-error-name-taken = There is already a schedule with this name.
service-cleaning-error-start = Choose the first day.
service-cleaning-error-until = The end cannot be before the first day.
service-cleaning-error-time = Enter the time as HH:MM.
service-cleaning-error-meeting = Choose at least one meeting.
service-cleaning-error-every = Choose how often.
service-cleaning-error-groups = Choose at least one group.
service-cleaning-error-people = Choose at least one person.
service-cleaning-stat-times = Cleanings
service-cleaning-stat-cancelled = { $count ->
    [one] 1 without cleaning
   *[other] { $count } without cleaning
}
service-cleaning-stat-people = People who cleaned
service-cleaning-stat-people-help = at least once
service-cleaning-stat-next = Next 30 days
service-cleaning-stat-next-help = planned cleanings
service-cleaning-stat-per-group = Cleanings per group
service-cleaning-stat-no-groups = No group schedules.
service-cleaning-stat-nobody = Nobody cleaned in this period.
service-maintenance-subtitle = { $congregation } · { $open } open, { $overdue } overdue
service-maintenance-add = Add a task
service-maintenance-tags = Categories and labels
service-maintenance-categories = Categories
service-maintenance-categories-help = Group the tasks (for example electricity, building, safety).
service-maintenance-labels-help = Mark tasks across categories (for example urgent, outside).
service-maintenance-tab-open = Open
service-maintenance-tab-done = Done
service-maintenance-search = Search tasks
service-maintenance-none-open = No open tasks
service-maintenance-none-done = No tasks done yet
service-maintenance-none-help = Tasks have a date, the people who look after them and a category. They report from My assignments.
service-maintenance-no-category = Without a category
service-maintenance-done = Done
service-maintenance-open = Open
service-maintenance-overdue-since = Overdue since { $date }
service-maintenance-due-on = Due on { $date }
service-maintenance-nobody = Nobody looks after it yet
service-maintenance-reported-done = Done
service-maintenance-reported-not-done = Not finished
service-maintenance-dialog-help = What to do, by when, and who looks after it. It stays open until someone reports it done.
service-maintenance-title-placeholder = For example: Check the fire extinguishers
service-maintenance-date = Date
service-maintenance-every = Repeat every (days)
service-maintenance-every-help = Empty: once.
service-maintenance-category = Category
service-maintenance-who = Who looks after it
service-maintenance-who-help = People with the Maintenance privilege. Who is away on the date is marked.
service-maintenance-no-people = Nobody has the Maintenance privilege yet. Give it in Users › Privileges.
service-maintenance-reports = Reports
service-maintenance-mark-done = Mark done
service-maintenance-marked-done = Task marked done.
service-maintenance-saved = Task saved.
service-maintenance-deleted = Task deleted.
service-maintenance-delete-title = Delete this task?
service-maintenance-delete-message = Its reports are kept.
service-maintenance-tag-saved = Saved.
service-maintenance-tasks-count = { $count ->
    [one] 1 task
   *[other] { $count } tasks
}
service-maintenance-error-gone = This task no longer exists.
service-maintenance-error-not-yours = Only the people who look after a task can report on it.
service-maintenance-error-date = Choose a valid date.
service-maintenance-error-note = Say what is missing, so the others know why it is still open.
service-maintenance-error-tag-name = Enter a name.
service-maintenance-error-tag-taken = This name is already used.
service-maintenance-stat-overdue = Overdue
service-maintenance-stat-reports = Reported done
service-maintenance-stat-by-category = Tasks per category
service-maintenance-stat-category-detail = { $open } open · { $overdue } overdue · { $done } done
service-maintenance-stat-done-per-month = Reported done per month
service-maintenance-stat-person-detail = { $done } done · { $not_done } not finished
service-export-title = Export { $what }
service-export-empty = There is nothing to export in these months.
service-export-lines = { $count ->
    [one] 1 line
   *[other] { $count } lines
}
service-export-meeting = Meeting
service-export-duties-help = Every meeting of the chosen months, one line per meeting, with who has each duty.
service-export-cleaning-help = Every cleaning of the chosen months, with who cleans.
service-export-maintenance-help = Every task with its category, state, people and latest report.
service-export-state = State
service-export-last-report = Latest report
service-cleaning-schedule = Schedule
service-maintenance-error-future = The day it was done cannot be in the future.
service-maintenance-done-on = Done on
service-maintenance-done-on-help = The day it was done; the next date counts from it.

service-maintenance-tag-delete-title = Delete “{ $name }”?
service-maintenance-tag-delete-message = Tasks that use it keep their other details.
service-together-title = Assign together
service-together-switch = Partners are assigned together
service-together-switch-help = Filling a month puts partners (for example a married couple) in the same shift when both can come. When they share no available shift, they are assigned apart.
service-together-count = { $count ->
    [one] 1 pair
   *[other] { $count } pairs
}
service-together-families = Pair families
service-together-families-done = { $count ->
    [one] 1 new pair from the families.
   *[other] { $count } new pairs from the families.
}
service-together-nobody = No partner
service-together-with = With { $names }
service-together-dialog-help = Choose someone to set who they may be assigned with.
service-together-family = Family
service-together-partners-of = Partners of { $name }
service-together-partners-help = They are assigned together when both can come. Family members are listed first.
service-together-saved = Partners saved.
service-apart-title = Do not assign together
service-apart-help = Filling a month never puts these people in the same shift. Choosing them by hand shows a warning.
service-apart-count = { $count ->
    [one] 1 pair
   *[other] { $count } pairs
}
service-apart-dialog-help = Choose someone to set who they are never assigned with.
service-apart-from = Not with { $names }
service-apart-of = Keep { $name } apart
service-apart-people-help = They are never put in the same shift. Someone chosen here stops being a partner.
service-apart-tag = Not together
service-apart-warning = People who should not be together
service-apart-warning-help = These people are not assigned together: { $names }.
service-together-always-title = Always together
service-together-always-help = On: when both can come, filling a month puts both in the shift or neither. Off: together when possible.
service-together-always-with = Always with { $name }
service-together-suggested = Partners of someone in this shift
service-together-with-always = With { $names } · { $count } always
service-shifts-schedules = Schedules
service-shifts-schedule = Schedule
service-shifts-add-schedule = Add schedule
service-shifts-schedule-on = On
service-shifts-schedule-saved = Schedule saved.
service-shifts-schedule-deleted = Schedule deleted.
service-shifts-delete-schedule-title = Delete this schedule?
service-shifts-schedules-locked = Only planners can change the schedules
service-shifts-no-schedules-title = No schedules yet
service-shifts-no-schedules-yet = No schedules yet.
service-shifts-availability-per-schedule = Availability per schedule
service-filter-kept-apart = Kept apart from someone
service-filter-not-kept-apart = Kept apart from nobody
service-filter-has-partners = Has partners
service-filter-no-partner = No partner
service-filter-chosen = Chosen
service-filter-chosen-yes = Chosen
service-filter-chosen-no = Not chosen
service-filter-supervisor = Shift supervisor
service-filter-supervisor-yes = Supervisor
service-filter-supervisor-no = Not a supervisor
service-filter-nobody = Nobody matches the search and the filters.
