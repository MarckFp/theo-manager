# reports: English source texts. Ids start with "reports-".
# Field service reports, goals, My ministry, home widgets, My assignments.

## Report status and kind
reports-status-received = Received
reports-status-not-yet = Not in yet
reports-status-missing = Missing
reports-status-late = Late
reports-filter-status = Report status
reports-kind-auxiliary-month = Auxiliary pioneer this month
reports-kind-pioneer = Pioneer

## Validation (report form)
reports-error-enter-hours = Enter the hours.
reports-error-whole-hours = Enter whole hours, for example { $example }.
reports-error-month-max-hours = A month has at most { $max } hours.
reports-error-choose-took-part = Choose whether they took part in the ministry.
reports-error-credit-max = Credit hours are at most { $max } per month.
reports-error-enter-studies = Enter the number of Bible studies (0 if none).
reports-error-whole-number = Enter a whole number.
reports-error-notes-too-long = Notes can have at most { $max } characters.
reports-error-unknown-person = Unknown person.
reports-error-future-month = Reports are for past months only.
reports-error-too-old = Reports can be entered or changed for the last { $years } years only.

## Durations
reports-duration-h-min = { $hours } h { $minutes } min

## Counts and short texts
reports-studies-count = { $count ->
    [one] { $count } study
   *[other] { $count } studies
}
reports-bible-studies-count = { $count ->
    [one] { $count } Bible study
   *[other] { $count } Bible studies
}
reports-publishers-count = { $count ->
    [one] { $count } publisher
   *[other] { $count } publishers
}
reports-publishers-shown = { $total ->
    [one] { $shown } of { $total } publisher
   *[other] { $shown } of { $total } publishers
}
reports-missing-count = { $count } missing
reports-late-count = { $count } late
reports-all-in = All in
reports-took-part = Took part
reports-did-not-take-part = Did not take part
reports-took-part-in-ministry = Took part in the ministry
reports-credit = Credit
reports-credit-hours = Credit hours
reports-hours-of-goal = { $hours } of { $goal } h
reports-hours-slash-goal = { $hours } / { $goal } h
reports-service-year-label = Service year { $year }
reports-auxiliary-pioneers = Auxiliary pioneers
reports-regular-pioneers = Regular pioneers
reports-special-pioneers = Special pioneers
reports-missionaries = Missionaries

## Report summaries
reports-summary-hours-credit = { $total } h ({ $hours } + { $credit } credit) · { $studies }
reports-summary-hours = { $hours } h · { $studies }
reports-summary-took-part = Took part · { $studies }
reports-summary-did-not-take-part = Did not take part · { $studies }
reports-report-text-hours = { $hours } h, { $studies }
reports-report-text-hours-credit = { $hours } h + { $credit } credit, { $studies }
reports-report-text-took-part = Took part, { $studies }

## Goals
reports-goal-infirm = Infirm: no hour goal, counted as met
reports-goal-on-track-expected = On track · { $expected } h expected by now
reports-goal-behind-expected = { $behind } h behind · { $expected } h expected by now
reports-goal-months-met = { $months ->
    [one] Goal met in { $met } of { $months } month
   *[other] Goal met in { $met } of { $months } months
}
reports-on-track = On track
reports-hours-behind = { $hours } h behind
reports-goal-reached = Reached
reports-hours-to-go = { $hours } h to go
reports-goal-to-go-days-left = { $days ->
    [one] { $hours } h to go · { $days } day left
   *[other] { $hours } h to go · { $days } days left
}
reports-goal-short = { $hours } h short

## Reports page
reports-subtitle = { $congregation } · Reports, statistics and goals
reports-tab-statistics = Statistics
reports-tab-goals = Goals
reports-month-intro-current = Publishers report { $month } now. Reports are due by the { $warn }th; after the { $late }th they are late.
reports-month-intro-past = Reports for { $month }.
reports-export-csv-description = Every field, for spreadsheets
reports-export-title = { $congregation } · Field service reports · { $month }
reports-column-kind = Kind
reports-stat-hours-pioneers = Hours (pioneers)
reports-no-publishers-match = No publishers match

## Statistics
reports-no-reports-in-year = No reports yet in this service year
reports-stat-took-part-average = Took part (average per month)
reports-stat-received-average = Reports received (average)
reports-stat-pioneer-hours-total = Hours of pioneers (total)
reports-stat-studies-average = Bible studies (average per month)
reports-chart-took-part = Publishers who took part, per month
reports-averages-per-publisher = Averages per publisher
reports-hours-per-pioneer = Hours per pioneer per month
reports-pioneers-count = { $count ->
    [one] { $count } regular or special pioneer or missionary
   *[other] { $count } regular or special pioneers and missionaries
}
reports-studies-per-publisher = Bible studies per publisher per month
reports-share-took-part = Share who took part
reports-average-of-months = Average of the months
reports-group-stats = { $tookpart } of { $members } take part per month · { $studies } Bible studies per month · { $hours } h of pioneers
reports-received-percent = { $percent }% received

## Goals tab and goal settings
reports-continuous-aux-in-month = Continuous auxiliary pioneers · { $month }
reports-aux-in-month = Auxiliary pioneers · { $month }
reports-goal-settings = Goal settings
reports-no-goals = Nobody has a goal in this service year
reports-aux-pioneers-in = Auxiliary pioneers in
reports-aux-pioneers-in-help = Auxiliary pioneers have a goal for each month: { $full } hours, or { $short } in the months set in Goal settings.
reports-no-aux-in-month = No auxiliary pioneers in this month.
reports-goal-settings-title = Goal settings · { $year }
reports-goal-settings-description = Every month has a { $full }-hour goal for auxiliary pioneers. Choose { $short } hours for months like the Memorial campaign, the regional convention campaign or the circuit overseer’s visit.
reports-goal-pioneers-title = Regular and special pioneers, missionaries
reports-per-service-year = Per service year
reports-per-month-as-set = Per month, as set above
reports-full-or-short-hours = { $full } or { $short } h
reports-credit-hours-note = Pioneers only; they count towards the goal
reports-credit-max-per-month = max { $max } h / month

## Report form
reports-form-description-pioneer = { $publisher } · goal { $goal } h per service year
reports-form-description-goal = { $kind } · goal { $goal } h this month
reports-report-saved = Report saved.
reports-aux-goal-in-month = Goal { $goal } h in { $month }.
reports-credit-help = At most { $max }. They count towards the goal.
reports-total-goal-reached = Total { $total } h · goal of { $goal } h reached
reports-total-to-goal = Total { $total } h · { $left } h to the goal of { $goal } h
reports-total = Total: { $total } h
reports-notes-help = Anything to know about this month.

## Person page card
reports-no-reports-yet = No reports yet
reports-show-last-six = Show the last 6 months
reports-show-all-months = { $count ->
    [one] Show { $count } month
   *[other] Show all { $count } months
}
reports-aux-pioneer-short = Aux. pioneer
reports-status-tap-to-enter = { $status } · tap to enter
reports-no-aux-planned = No auxiliary pioneering planned.
reports-aux-planned = Auxiliary pioneer in { $months }.
reports-auxiliary-pioneering = Auxiliary pioneering
reports-all-reports = All reports
reports-aux-plan-title = Auxiliary pioneering · { $name }
reports-aux-plan-description = Choose the months, ahead of time or once the month has started. The goal of each month is shown.
reports-aux-plan-chip = { $month } · { $goal } h

## Home widget values
reports-widget-reports-for = Reports for { $month }
reports-irregular-or-inactive = { $count } irregular or inactive

## My ministry
reports-not-linked-title = Your account is not linked to a person
reports-not-linked-description = Ask an administrator to link your account to your person in Users.
reports-only-publishers-title = Only publishers report
reports-only-publishers-description = Bible students and visitors do not send a field service report.
reports-day-credit = +{ $time } credit
reports-changed-since-sent = Changed since you sent it
reports-changed-since-sent-body = Your log of { $month } no longer matches the report. Send it again to update it.
reports-month-sent = { $month } is sent
reports-month-sent-body = { $report }.
reports-month-in-progress = { $month } is in progress
reports-month-in-progress-body = Log your ministry each day. At the end of the month, press Send report: the totals become your report.
reports-month-not-sent = { $month } is not sent yet
reports-month-not-sent-body = Check your days and press Send report.
reports-logged = Logged { $time }
reports-nothing-logged = Nothing logged
reports-history-sent = { $logged } · Sent: { $report }
reports-history-not-sent = { $logged } · Not sent
reports-sent = Sent
reports-not-sent = Not sent
reports-my-ministry-subtitle = Log each day, then send the month as your field service report
reports-my-goal = My goal
reports-set-goal = Set a goal
reports-send-again = Send again
reports-send-report = Send report
reports-for-the-report = for the report
reports-most-in-one-week = most in one week
reports-monthly-average = Monthly average
reports-pioneer-goal = Pioneer goal
reports-days = Days
reports-days-help = Tap a day to log your time, credit hours and Bible studies.
reports-earlier-months = Earlier months
reports-nothing-yet = Nothing yet.
reports-day-saved = Day saved.
reports-day-cleared = Day cleared.
reports-day-description = Your ministry of this day. Only you see this log.
reports-credit-hours-day-help = For example a theocratic project, as the elders said.
reports-credit-minutes = Credit minutes
reports-studies-conducted = Bible studies conducted
reports-day-note-help = Only for you, for example who you visited.
reports-report-sent = Report for { $month } sent.
reports-send-title = Send { $month }
reports-send-description = Your report is made from your log. The secretary sees it at once; sending again replaces it.
reports-send-early = The month is not over yet. You can send now and send again later: the newest report counts.
reports-days-logged = Days logged
reports-leftover = Reports use whole hours: { $minutes } min are left over.
reports-carry-to = Carry { $minutes } min to { $month }
reports-carried = { $minutes } min added to { $date }.
reports-different-studies = Different Bible studies this month
reports-different-studies-help = The number of different people you studied with. It starts with the most you had in one week.
reports-my-goal-description = Hours per month you would like to reach. Only you see it; it does not change your report.
reports-goal-removed = Goal removed.
reports-goal-saved = Goal saved.
reports-hours-per-month = Hours per month
reports-hours-per-month-help = For example 10. Shown on this page and in the My goal widget.

## My ministry log (theo-core)
reports-day-invalid-date = The date is not valid.
reports-day-future = You can log days up to today.
reports-day-too-long = A day has at most 24 hours.
reports-send-not-started = This month has not started yet.
reports-send-only-publishers = Only publishers send a report.
reports-carry-nothing = There are no minutes left over.
reports-carry-too-early = Carry the minutes over once the month is over.
reports-carried-note = { $minutes } min carried over

## Assignments and notices
reports-assignment-duty = Duty
reports-assignment-outgoing-talk = Outgoing talk
reports-notice-new = New
reports-notice-changed = Changed
reports-notice-cancelled = Cancelled
reports-my-assignments-subtitle = { $congregation } · Everything assigned to you
reports-coming-up-count = Coming up ({ $count })
reports-past-count = Past ({ $count })
reports-changes-for-you-title = Changes for you
reports-changes-marked = New and changed assignments are marked below.
reports-got-it = Got it
reports-no-past-assignments = No past assignments
reports-nothing-coming-up = Nothing coming up
reports-assignments-appear = Assignments appear here when they are sent to you.

## Home page
reports-welcome = Welcome back, { $name }
reports-home-subtitle = { $congregation } · Some widgets still show sample data
reports-add-widget = Add widget
reports-for-you = For you
reports-customize-help = Drag a widget by its handle to move it, drag its edges or corner to change its size (bigger shows more), and remove it with ×. Add widget brings it back.
reports-no-congregation-widgets = No congregation widgets. Add them with Add widget.
reports-not-linked-assignments = Your assignments appear here when your account is linked to your person in Users.
reports-not-linked-reports = Your reports appear here when your account is linked to your person in Users.
reports-not-linked-goal = Your goal appears here when your account is linked to your person in Users.
reports-changes-for-you = { $count ->
    [one] { $count } change for you
   *[other] { $count } changes for you
}
reports-nothing-coming-up-for-you = Nothing coming up for you.
reports-so-far = { $month } so far: { $time }
reports-so-far-studies = { $month } so far: { $time } · { $studies }
reports-nothing-logged-in = Nothing logged in { $month } yet.
reports-month-sent-short = { $month } sent
reports-month-not-sent-short = { $month } not sent
reports-log-today = Log today
reports-send = Send
reports-log = Log
reports-continuous-auxiliary-short = Continuous auxiliary
reports-month-my-goal = { $month } · my goal
reports-not-pioneering = You are not pioneering this month.
reports-set-personal-goal = Set a personal goal
reports-month-goal = { $month } · goal
reports-month-monthly-average = { $month } · monthly average
reports-no-service-meetings = No meetings for field service in the next 7 days.
reports-now = Now
reports-weeks-short = { $count } wk
reports-no-upcoming-events = No upcoming events.
reports-special-pioneers-and-missionaries = Special pioneers and missionaries
reports-continuous-aux-pioneers = Continuous auxiliary pioneers
reports-aux-pioneers-in-month = Auxiliary pioneers in { $month }
reports-unbaptised-publishers = Unbaptised publishers
reports-everyone-reported = Everyone reported { $month }.
reports-missing-for = Missing for { $month }:
reports-open = Open
reports-territories-assigned = Assigned
reports-territory-person = Territory { $title } · { $person }
reports-territories-available-late = { $count } available. Late:
reports-nobody-away = Nobody is away this week.
reports-whole-congregation = The whole congregation
reports-midweek-not-sent = The plan of this week’s meeting is not sent yet.
reports-show-all = Show all
reports-you-roles = You: { $roles }
reports-no-meeting-this-week = No meeting this week.
reports-open-meeting = Open the meeting
reports-no-attendance = No attendance recorded in the last 6 months.
reports-attendance-caption = { $month }: midweek { $midweek } · weekend { $weekend }

## Widget titles
reports-widget-my-reports = My field service reports
reports-widget-my-territories = My territories
reports-widget-service-meetings = Meetings for field service
reports-widget-events = Upcoming events
reports-widget-away = Away this week
reports-widget-attendance = Meeting attendance
reports-widget-duties = Duties this week

# Ministry timer
reports-timer = Ministry timer
reports-timer-today = Today's ministry
reports-timer-help = Start it when you go out; it keeps counting with the app closed.
reports-timer-running = Counting
reports-timer-paused = Paused
reports-timer-start = Start
reports-timer-resume = Resume
reports-timer-pause = Pause
reports-timer-add = Add to today
reports-timer-added = { $time } added to today.
reports-timer-reset = Reset
reports-timer-reset-title = Reset the timer?
reports-timer-reset-message = The { $time } counted are not added to your log.
reports-timer-auto-stopped = Stopped by itself after 24 hours: check the time before adding it.
reports-timer-log = Log
reports-timer-delete = Delete
reports-timer-notification-running = Counting · { $time } so far
reports-timer-notification-paused = Paused at { $time }
reports-timer-notification-auto = Stopped by itself after 24 hours at { $time }

reports-assignment-task = Task
reports-assignment-until = until { $date }

# Departments (duties, cleaning, maintenance)
reports-assignment-cleaning = Cleaning
reports-assignment-maintenance = Maintenance
reports-assignment-overdue = { $title } · overdue since { $date }
reports-maintenance-tasks = Maintenance tasks
reports-maintenance-tasks-help = Tell how it went: the task stays open until someone reports it done.
reports-maintenance-report = Report
reports-maintenance-report-help = Could you do it? If not, say what is missing; the task stays open.
reports-maintenance-could = I did it
reports-maintenance-could-not = I could not finish it
reports-maintenance-note-help-done = Optional.
reports-maintenance-note-help-open = Required: what is missing or what happened.
reports-maintenance-reported-done = Thank you: the task is done.
reports-maintenance-reported-open = Thank you: the task stays open with your note.
reports-no-duties-week = No duties assigned this week.
reports-maintenance-date = When
reports-maintenance-date-help = The day you did it, or tried.

reports-assignment-elderly-care = Elderly care
reports-first-steps-title = First steps
reports-first-steps-help = A few things to set up so the app can plan for you ({ $done } of { $total } done). Each step opens its page.
reports-first-steps-people = Add the people of the congregation
reports-first-steps-privileges = Give the privileges: who may have which parts
reports-first-steps-groups = Make the field service groups
reports-first-steps-meetings = Plan a midweek or weekend meeting
reports-first-steps-invite = Invite those who help you plan
reports-first-steps-backup = Export a backup
reports-first-steps-done = Done
reports-first-steps-todo = To do
reports-first-steps-hide = Hide this list
reports-backup-title = Time for a backup
reports-backup-due = This congregation is kept only on this device. Export it now and then (Settings › Export) and keep the file somewhere safe, so a lost or broken device does not lose it.
reports-backup-export = Export now
reports-backup-later = Remind me in a week
reports-assignment-with = With { $names }
reports-assignment-assistant = Assistant: { $name }
reports-assignment-student = With { $name }
reports-assignment-reader = Reader: { $name }
reports-assignment-conductor = Conductor: { $name }
reports-assignment-main-hall = Main hall
