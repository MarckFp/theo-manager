# meetings: English source texts. Ids start with "meetings-".
# Midweek meeting, workbook import, weekend meeting, public talks and meeting attendance.

## Sections and kinds of parts (official terms, see the glossary)

meetings-section-treasures = Treasures From God’s Word
meetings-section-ministry = Apply Yourself to the Field Ministry
meetings-section-living = Living as Christians

meetings-kind-treasures-talk = Treasures talk
meetings-kind-spiritual-gems = Spiritual Gems
meetings-kind-bible-reading = Bible reading
meetings-kind-starting-conversation = Starting a conversation
meetings-kind-following-up = Following up
meetings-kind-making-disciples = Making disciples
meetings-kind-explaining-beliefs = Explaining your beliefs
meetings-kind-student-talk = Talk (student)
meetings-kind-discussion = Field ministry discussion
meetings-kind-living = Living as Christians part
meetings-kind-bible-study = Congregation Bible study
meetings-kind-other = Other part

## Roles

meetings-part = Part
meetings-role-assistant = Assistant
meetings-role-reader = Reader
meetings-role-aux-counselor = Auxiliary classroom counselor
meetings-opening-prayer = Opening prayer
meetings-closing-prayer = Closing prayer
meetings-role-part-assistant = { $part } · assistant
meetings-role-part-reader = { $part } · reader
meetings-role-part-aux = { $part } · auxiliary classroom
meetings-role-part-aux-assistant = { $part } · assistant · auxiliary classroom
meetings-slot-aux-counselor = Aux. classroom counselor
meetings-slot-conductor = Conductor
meetings-slot-student = Student
meetings-slot-speaker = Speaker
meetings-slot-aux = Aux. classroom
meetings-slot-aux-assistant = Aux. assistant
meetings-aux-classroom = Auxiliary classroom

## Midweek meeting: errors

meetings-error-minutes = Enter the minutes, for example 5.
meetings-error-minutes-range = A part has 1 to 120 minutes.
meetings-error-no-plan = This week has no plan yet.
meetings-error-part-title = Give the part a title.
meetings-error-section-gone = This section does not exist any more.
meetings-error-section-title = Give the section a title.

## Midweek meeting: page

meetings-midweek-subtitle = { $congregation } · Our Christian Life and Ministry
meetings-no-access = You do not have access to the midweek meeting
meetings-no-access-help = Your own parts are in My assignments on the home page.
meetings-statistics = Statistics
meetings-status-sent = Sent
meetings-status-not-sent = Not sent
meetings-status-changed = Changed · not sent
meetings-plan-updated = { $count ->
    [one] Meeting plan updated from the workbook (1 week).
   *[other] Meeting plan updated from the workbook ({ $count } weeks).
}
meetings-fill-partial = { $filled ->
    [one] 1 place filled.
   *[other] { $filled } places filled.
} { $left } still empty: nobody fits.
meetings-fill-nothing = Every place already has someone.
meetings-fill-done = { $filled ->
    [one] 1 place filled.
   *[other] { $filled } places filled.
}
meetings-cleared = Assignments cleared.
meetings-getting-plan = Getting the plan…
meetings-autofill = Autofill
meetings-fill-month = Fill the month
meetings-fill-week = Fill this week
meetings-fill-help = The best candidate for every empty place
meetings-clear-month = Clear the month
meetings-clear-week = Clear this week
meetings-clear-help = Empty every place
meetings-send = Send
meetings-send-count = Send ({ $count })
meetings-send-month-title = Send { $month }?
meetings-send-week-title = Send this week?
meetings-send-message = Everyone who can see the midweek meeting sees the assignments as they are now, and only the people whose parts are new, changed or removed get a notice.
meetings-weeks-sent = { $count ->
    [one] 1 week sent.
   *[other] { $count } weeks sent.
}
meetings-settings-title = Midweek meeting settings
meetings-aux-classroom-help = A second hall for the Bible reading and the student parts, with its own counselor. New weeks use it; each week can switch it off.

## Workbook

meetings-workbook-week-missing = This week is not in the workbooks yet.
meetings-workbook-not-on-device = Workbook not on this device
meetings-workbook-error-invalid = The file is not a valid EPUB.
meetings-workbook-error-too-big = The file is too big for a workbook.
meetings-workbook-error-compression = The EPUB uses a compression the app cannot read.
meetings-workbook-error-no-contents = The EPUB has no table of contents.
meetings-workbook-error-no-weeks = No meeting weeks found. Is this a Life and Ministry Meeting Workbook?
meetings-workbook-error-unreachable = jw.org could not be reached: { $error }
meetings-workbook-error-not-available = This workbook is not available yet in this language.
meetings-workbook-error-browser = Browsers cannot download the workbook by themselves.
meetings-workbook-error-download = The workbook could not be downloaded: { $error }

## Week

meetings-away-that-day = Away that day
meetings-no-plan = No plan for this week yet
meetings-no-plan-help-planner = Get the workbook above, or plan the week by hand.
meetings-no-plan-help = It appears here when the planners have made it.
meetings-plan-by-hand = Plan this week by hand
meetings-not-sent-yet = Not sent yet
meetings-not-sent-yet-short = Not sent yet.
meetings-not-sent-yet-help = The assignments of this week appear here when they are sent.
meetings-time-minutes = { $time } · { $minutes } min
meetings-time-minutes-counsel = { $time } · { $minutes } min + { $counsel } counsel
meetings-span-minutes = { $from } – { $to } · { $minutes } min
meetings-places-filled = { $filled } of { $places } places
meetings-event-no-meeting = There is usually no midweek meeting this week. Switch on "No meeting this week".
meetings-event-in-week = This event is in the week of the meeting.
meetings-reading-not-set = Bible reading not set
meetings-songs-list = { " · " }Songs { $songs }
meetings-reading-and-songs = Reading and songs
meetings-reading-and-songs-title = Bible reading and songs
meetings-no-meeting = No meeting
meetings-no-meeting-week = No meeting this week
meetings-no-meeting-week-help = For example a convention or an assembly week.
meetings-aux-this-week = Auxiliary classroom this week
meetings-aux-this-week-help = The Bible reading and student parts are given in both halls.
meetings-nothing-to-assign = Nothing to assign.
meetings-opening = Opening
meetings-closing = Closing
meetings-chairman-help = Presides over the whole meeting.
meetings-opening-comments = Opening comments
meetings-concluding-comments = Concluding comments
meetings-by-the-chairman = By the chairman.
meetings-section-up = Move the section up
meetings-section-down = Move the section down
meetings-no-parts = No parts.
meetings-add-part = Add part
meetings-edit-part = Edit part
meetings-delete-section = Delete section
meetings-add-section = Add section
meetings-add-section-help = For example for the circuit overseer’s visit.
meetings-section-added = Section added.
meetings-delete-section-title = Delete this section?
meetings-delete-section-message = Its parts and their assignments are deleted from this week.
meetings-opening-song = Opening song
meetings-middle-song = Middle song
meetings-closing-song = Closing song

## Choosing a person

meetings-ago-this-week = this week
meetings-ago-weeks = { $count ->
    [one] 1 week ago
   *[other] { $count } weeks ago
}
meetings-ago-months = { $count ->
    [one] 1 month ago
   *[other] { $count } months ago
}
meetings-last-this-part = This part { $when }
meetings-never-this-part = Never had this part
meetings-last-any-part = any part { $when }
meetings-never-any-part = never any part
meetings-away = Away
meetings-also = Also: { $role }
meetings-group-available = Available
meetings-group-busy = Already has a part this week
meetings-choose-help = { $day } · The longest without this part first.
meetings-choose-nobody = Nobody has the privilege for this part. Give it in Users › Privileges.

## Part dialog

meetings-part-saved = Part saved.
meetings-part-deleted = Part deleted.
meetings-part-help = Changes stay when the workbook is refreshed.
meetings-part-kind = Kind
meetings-part-kind-help = Decides who can have it.

## Month and statistics

meetings-no-plan-yet = No plan yet.
meetings-open-week = Open the week
meetings-last-months = Last { $count } months
meetings-stat-planned-weeks = planned weeks
meetings-stat-places-filled = Places filled
meetings-stat-had-part = Had a part
meetings-stat-with-privilege = with a privilege
meetings-stat-parts-per-person = Parts per person
meetings-stat-on-average = on average
meetings-stat-per-person = Assignments per person
meetings-stat-nobody = Nobody has a midweek privilege yet.
meetings-parts-count = { $count ->
    [one] 1 part
   *[other] { $count } parts
}
meetings-stat-longest = Longest without a part
meetings-last-part = Last part { $when }
meetings-never-part = Never had a part
meetings-stat-by-kind = Parts by kind

## Export

meetings-export-song-opening-prayer = Song { $number } · opening prayer
meetings-export-song-closing-prayer = Song { $number } · closing prayer
meetings-export-part = { $number }. { $title } ({ $minutes } min)
meetings-export-assigned = Assigned
meetings-export-second = Assistant or reader
meetings-export-as-sent = { $range } · as sent
meetings-export-count = { $count ->
    [one] 1 meeting.
   *[other] { $count } meetings.
}
meetings-export-empty = There are no meetings to export in these months.
meetings-export-title = Export the midweek meeting
meetings-export-help = Every meeting of the chosen months, one line per part, with the time and who has it.
meetings-export-how-many = How many months

## This week's meeting (home)

meetings-day-no-meeting = { $day } · no meeting
meetings-line-part-aux = { $number }. { $title } · aux. classroom

## Weekend meeting

meetings-weekend-hospitality = Hospitality
meetings-weekend-interpreter = Interpreter
meetings-weekend-bilingual = Bilingual congregation
meetings-weekend-bilingual-help = The public talk has an interpreter (privilege Interpreter).
meetings-weekend-wt-conductor = Watchtower Study conductor
meetings-weekend-wt-reader = Watchtower reader
meetings-weekend-talk-number = Public talk { $number }
meetings-weekend-talk-and-prayer = Public talk and closing prayer
meetings-weekend-talk-number-and-prayer = Public talk { $number } and closing prayer
meetings-weekend-chairman-and-prayer = Chairman and opening prayer
meetings-outgoing-talk = Outgoing talk
meetings-circuit-overseer = Circuit overseer
meetings-talk-number = Talk { $number }
meetings-talk-not-chosen = Talk not chosen
meetings-talk-no-speaker = { $talk } · no speaker yet
meetings-error-not-a-speaker = This brother does not give public talks.
meetings-error-choose-visiting-speaker = Choose a visiting speaker from the list.
meetings-error-not-talk-number = { $number } is not a talk number.
meetings-error-add-week-first = Add the week first.
meetings-error-co-gives-talk = The circuit overseer gives the talk this week.

## Public talks

meetings-error-not-talk-numbers = These are not talk numbers: { $list }.
meetings-error-congregation-name = Enter the name of the congregation.
meetings-error-congregation-exists = There is already a congregation with this name.
meetings-error-not-email = "{ $email }" is not an e-mail address.
meetings-error-congregation-has-speakers = Move or delete the speakers of this congregation first.
meetings-error-congregation-has-talks = This congregation has outgoing talks. Delete them first.
meetings-error-speaker-name = Enter the first and last name of the speaker.
meetings-error-speaker-congregation = Choose the speaker’s congregation.
meetings-error-speaker-privilege = Only brothers with the public talk privilege give public talks.
meetings-unknown-person = Unknown person
meetings-unknown-speaker = Unknown speaker
meetings-warning-talk-not-in-use = Talk { $number } is marked as not in use.
meetings-warning-talk-not-in-list = Talk { $number } is not in the speaker’s list.
meetings-warning-talk-repeated = Talk { $number } is also given in the week of { $week }.
meetings-error-talk-date = Enter the date of the talk.
meetings-error-choose-speaker = Choose the speaker.
meetings-error-not-outgoing-speaker = This brother does not give public talks in other congregations.
meetings-error-choose-congregation = Choose the congregation.
meetings-error-time = Enter the time as HH:MM.
meetings-warning-speaker-away = The speaker has an absence that day.
meetings-warning-speaker-weekend-part = The speaker has a part in the weekend meeting here that week.
meetings-warning-outgoing-per-month = The speaker has { $count } outgoing talks this month.
meetings-outgoing-title = Public talk in { $congregation }
meetings-outgoing-title-time = Public talk in { $congregation } at { $time }
meetings-outgoing-title-talk = Public talk in { $congregation }, talk { $number }
meetings-outgoing-title-time-talk = Public talk in { $congregation } at { $time }, talk { $number }

## Meeting attendance

meetings-attendance-title = Meeting attendance
meetings-attendance-subtitle = { $congregation } · How many attend each meeting, month by month
meetings-attendance-csv-help = The yearly record, for spreadsheets
meetings-attendance-months = Months
meetings-attendance-service-year = Service year { $year }
meetings-attendance-delta = { $diff } vs { $against }
meetings-attendance-col-midweek-meetings = Midweek meetings
meetings-attendance-col-midweek-total = Midweek total
meetings-attendance-col-midweek-average = Midweek average
meetings-attendance-col-weekend-meetings = Weekend meetings
meetings-attendance-col-weekend-total = Weekend total
meetings-attendance-col-weekend-average = Weekend average
meetings-attendance-nothing-entered = Nothing entered yet
meetings-attendance-month-average = Average: midweek { $midweek } · weekend { $weekend }
meetings-attendance-not-entered = Not entered
meetings-meetings-count = { $count ->
    [one] 1 meeting
   *[other] { $count } meetings
}
meetings-attendance-empty-year = No attendance in this service year
meetings-attendance-empty-year-help = Enter the attendance of a month in the Months tab.
meetings-attendance-peak-week = { $meeting } · { $month }, week { $week }
meetings-attendance-both-averages = Midweek { $midweek } · weekend { $weekend }
meetings-attendance-midweek-average = Midweek meeting (average)
meetings-attendance-weekend-average = Weekend meeting (average)
meetings-attendance-highest = Highest attendance
meetings-attendance-vs-publishers = Weekend average vs publishers
meetings-publishers-count = { $count ->
    [one] 1 publisher
   *[other] { $count } publishers
}
meetings-attendance-per-month = Average attendance per month
meetings-attendance-ranked = Months by average attendance
meetings-attendance-ranked-help = Both meetings together, highest first.
meetings-attendance-highlights = Highlights
meetings-attendance-best-month = Best month: { $month }
meetings-attendance-lowest-month = Lowest month: { $month }
meetings-attendance-average-detail = Average { $average } · { $detail }
meetings-attendance-more-weekend = { $count ->
    [one] 1 more person at the weekend meeting
   *[other] { $count } more people at the weekend meeting
}
meetings-attendance-fewer-weekend = { $count ->
    [one] 1 person fewer at the weekend meeting
   *[other] { $count } fewer people at the weekend meeting
}
meetings-attendance-gap-percent = { $percent } compared with the midweek meeting, on average
meetings-attendance-recorded = { $count ->
    [one] 1 meeting recorded
   *[other] { $count } meetings recorded
}
meetings-attendance-recorded-detail = { $midweek } midweek, { $weekend } weekend · { $people } people in total
meetings-attendance-yearly-record = Yearly record
meetings-attendance-caption = Meeting attendance, service year { $year }
meetings-attendance-month-not-found = Month not found
meetings-attendance-no-record = There is no record for this month
meetings-attendance-no-record-help = Choose a month from the list.
meetings-attendance-week-n = Week { $number }
meetings-attendance-card = Attendance
meetings-attendance-help = Count everyone at each meeting, in person and by video conference together. Leave a week empty when there was no meeting (for example during an assembly).
meetings-attendance-autosave = Changes are saved automatically.

# Weekend meeting page
meetings-weekend-subtitle = { $congregation } · Public talk and Watchtower Study
meetings-weekend-settings-title = Weekend meeting settings
meetings-weekend-chairman-prays = The chairman says the opening prayer
meetings-weekend-chairman-prays-help = No separate place for the opening prayer.
meetings-weekend-chairman-prays-short = Also says the opening prayer
meetings-weekend-speaker-prays = A local speaker says the closing prayer
meetings-weekend-speaker-prays-help = With a speaker of the congregation, no separate place for the closing prayer. A visiting speaker or the circuit overseer always leaves the place.
meetings-weekend-speaker-prays-short = The speaker also says the closing prayer
meetings-weekend-by-the-speaker = By the speaker
meetings-weekend-fill-help = The best candidate for every empty place (not the speaker: talks are arranged with the speakers)
meetings-weekend-clear-help = Empty every place; the public talks stay
meetings-weekend-send-message = Everyone who can see the weekend meeting sees the assignments as they are now, and only the people whose places are new, changed or removed get a notice.
meetings-weekend-no-plan-help-planner = Plan the week to choose the speaker and fill the places, or fill a whole month at once.
meetings-weekend-plan-week = Plan this week
meetings-weekend-event-no-meeting = There is usually no weekend meeting this week. Switch on "No meeting this week".
meetings-weekend-event-co-visit = The circuit overseer visits this week: switch on his visit; he gives the public talk.
meetings-weekend-co-visit = Circuit overseer's visit
meetings-weekend-co-visit-help = He gives the public talk and a service talk after a shorter Watchtower Study.
meetings-weekend-co-talk = Public talk by the circuit overseer
meetings-weekend-co-service-talk = Service talk by the circuit overseer
meetings-weekend-songs-and-study = Songs and study article
meetings-weekend-wt-not-set = Study article not set
meetings-weekend-wt-article = Watchtower { $issue } · study article { $article }
meetings-weekend-wt-study = Watchtower Study
meetings-weekend-wt-issue = Watchtower issue
meetings-weekend-wt-issue-help = The study edition's month, as YYYY-MM.
meetings-weekend-wt-article-number = Study article
meetings-weekend-note = Note for the planners
meetings-weekend-note-help = Only planners see it.
meetings-weekend-conductor = Conductor
meetings-weekend-reader = Reader
meetings-weekend-edit-talk = Talk and speaker
meetings-weekend-talk-help = Who gives the talk and its number. Titles are not stored.
meetings-weekend-speaker = Speaker
meetings-weekend-speaker-none = Not yet
meetings-weekend-speaker-local = From the congregation
meetings-weekend-speaker-visiting = Visiting speaker
meetings-weekend-choose-speaker = Choose the speaker
meetings-weekend-no-visiting-speakers = There are no visiting speakers yet. They are added in Public talks.
meetings-weekend-talk-number-label = Talk number
meetings-weekend-talk-number-help = The number of the outline (1–999).
meetings-weekend-gives-talks = Gives the talks { $talks }.
meetings-weekend-hospitality-help = Who looks after the visiting speaker (privilege Hospitality).
meetings-weekend-talk-saved = Public talk saved.
meetings-weekend-stat-had-place = Had a place
meetings-weekend-stat-talks = Public talks
meetings-weekend-stat-talks-split = { $local } local · { $visiting } visiting
meetings-weekend-stat-nobody = Nobody has a weekend meeting privilege yet.
meetings-weekend-places-count = { $count ->
    [one] 1 place
   *[other] { $count } places
}
meetings-weekend-prayers = Prayers
meetings-weekend-export-title = Export the weekend meeting
meetings-weekend-export-help = Every meeting of the chosen months, one line per meeting, with the talk and who has each place.
meetings-weekend-study-not-found = No study articles were found in this file.
meetings-talk-number-title = No. { $number } · { $title }
meetings-weekend-study-getting = Getting the study articles…
meetings-weekend-study-updated = { $count ->
    [one] 1 week with its study.
   *[other] { $count } weeks with their study.
}
meetings-weekend-study-not-available = The study edition is not available for this week yet.
meetings-weekend-main-conductor = Main Watchtower conductor
meetings-weekend-main-conductor-help = He conducts every week; the others with the privilege are auxiliary (when he is away or busy).
meetings-weekend-no-main-conductor = None (take turns)
meetings-weekend-speaker-prays-week = The speaker says the closing prayer
meetings-weekend-speaker-prays-week-help = Only when he says he stays; otherwise someone else is assigned.
meetings-talks-subtitle = { $congregation } · the public talk outlines and their titles
meetings-talks-add = Add a talk
meetings-talks-search = Search by number or title
meetings-talks-last-given = Last given here { $when }
meetings-talks-never-given = Not given here yet
meetings-talks-not-in-use = Not in use
meetings-talks-not-in-use-help = The weekend meeting warns when it is chosen.
meetings-talks-own-title = own title
meetings-talks-no-match = No talk matches
meetings-talks-no-match-help = Search by the number or by words of the title.
meetings-talks-list-help = The titles come with the app; a congregation can change one or add a talk. Planners change them by choosing a talk.
meetings-talks-dialog-help = The title shown with this number in the weekend meeting and its exports.
meetings-talks-title-help = Empty: the title that comes with the app.
meetings-talks-back-to-built-in = Back to the app’s title: { $title }
meetings-talks-saved = Talk saved.
meetings-weekend-study-error-browser = browsers cannot download the study edition by themselves
## Outgoing talks
meetings-outgoing-subtitle = { $congregation } · local speakers giving talks in other congregations
meetings-outgoing-add = Plan a talk
meetings-outgoing-empty-title = No outgoing talks this month
meetings-outgoing-empty-help = Plan when a local speaker gives a talk in another congregation. Once sent, he sees it in My assignments.
meetings-outgoing-empty-reader = Nothing has been sent for this month.
meetings-outgoing-send-title = Send the outgoing talks of { $month }?
meetings-outgoing-send-message = Each speaker gets a notice and sees his talk in My assignments. A changed talk tells the former speaker it is cancelled.
meetings-outgoing-sent = { $count ->
    [one] 1 talk sent.
   *[other] { $count } talks sent.
}
meetings-outgoing-choose-congregation = Choose a congregation
meetings-outgoing-no-speakers = No brother has the privilege “{ $privilege }” yet. Give it in Users › Privileges.
meetings-outgoing-no-congregations = There are no other congregations yet. Add them in Public talks › Congregations.
meetings-outgoing-their-meeting = Their meeting: { $time }
meetings-outgoing-speaker-help = Brothers with the privilege “{ $privilege }”.
meetings-outgoing-congregation = Congregation
meetings-outgoing-dialog-help = A local speaker’s public talk in another congregation.
meetings-outgoing-saved = Outgoing talk saved.
meetings-outgoing-delete-title = Delete this outgoing talk?
meetings-outgoing-delete-message = It is removed from the plan.
meetings-outgoing-delete-sent-message = It is removed from the plan, and the speaker gets a notice that it is cancelled.
meetings-outgoing-deleted = Outgoing talk deleted.
## Public talks: tabs, settings, speakers, congregations
meetings-talks-tab-talks = Talks
meetings-talks-tab-speakers = Speakers
meetings-talks-tab-congregations = Congregations
meetings-talks-settings-title = Public talk settings
meetings-talks-repeat-months = Months before a talk is repeated
meetings-talks-repeat-months-help = A talk given here more recently than this gets a warning (0: never).
meetings-talks-max-outgoing = Outgoing talks per speaker and month
meetings-talks-max-outgoing-help = More than this gets a warning.
meetings-talks-settings-error = Enter whole numbers: up to 60 months, and at least 1 talk a month.
meetings-talks-settings-saved = Settings saved.
meetings-speakers-no-talks = No talks set
meetings-speakers-gives = Talks { $talks }
meetings-speakers-local = Local speakers
meetings-speakers-no-local = No brother has the public talk privilege yet. Give it in Users › Privileges.
meetings-speakers-local-help = Brothers with the public talk privilege. Choose one to set the talks he gives.
meetings-speakers-local-dialog-help = The talks this brother gives. The weekend meeting and outgoing talks warn when another is chosen.
meetings-speakers-talks = Talks he gives
meetings-speakers-talks-help = Choose from the list; each talk shows as a tag. × takes one off.
meetings-speakers-visiting = Visiting speakers
meetings-speakers-visiting-one = Visiting speaker
meetings-speakers-visiting-help = A speaker of another congregation who comes to give talks here.
meetings-speakers-add = Add a speaker
meetings-speakers-no-visiting = No visiting speakers yet
meetings-speakers-no-visiting-help = Add the speakers of other congregations who come to give talks. Add their congregation first.
meetings-speakers-needs-congregation = Add the speaker’s congregation first, in the Congregations tab.
meetings-speakers-saved = Speaker saved.
meetings-speakers-delete-title = Delete { $name }?
meetings-speakers-delete-message = Weekends not sent yet lose him as speaker; sent weekends keep what was sent.
meetings-speakers-deleted = Speaker deleted.
meetings-congregations-add = Add a congregation
meetings-congregations-empty = No other congregations yet
meetings-congregations-empty-help = Add the congregations your speakers visit and where visiting speakers come from.
meetings-congregations-dialog-help = Where visiting speakers come from and where local speakers go. Nothing here is shared with that congregation.
meetings-congregations-number = Congregation number
meetings-congregations-meeting-time = Weekend meeting
meetings-congregations-meeting-time-help = Day and time: an outgoing talk to them gets them.
meetings-congregations-coordinator = Public talk coordinator
meetings-congregations-coordinator-is = Coordinator: { $name }
meetings-congregations-speakers = { $count ->
    [one] 1 speaker
   *[other] { $count } speakers
}
meetings-congregations-outgoing = { $count ->
    [one] 1 outgoing talk
   *[other] { $count } outgoing talks
}
meetings-congregations-saved = Congregation saved.
meetings-congregations-delete-title = Delete { $name }?
meetings-congregations-delete-message = Only possible while no visiting speaker or outgoing talk belongs to it.
meetings-congregations-deleted = Congregation deleted.
meetings-speakers-add-talk = Add a talk…
meetings-congregations-meeting-day = Weekend meeting
meetings-outgoing-talk-label = Talk
meetings-outgoing-choose-talk = Choose a talk
meetings-outgoing-other-talk = Other talk (type its title)…
meetings-outgoing-talk-help = The talks he gives (Public talks › Speakers).
meetings-outgoing-talk-no-list = He has no list of talks yet (Public talks › Speakers): all talks are shown.
meetings-outgoing-talk-title = Title of the talk
meetings-outgoing-talk-title-help = A talk without a number, for example a funeral or a wedding talk.
meetings-outgoing-enter-title = Type the title of the talk.
meetings-refresh-workbook = Refresh workbook
meetings-source-title = Get this week's workbook
meetings-source-refresh-title = Refresh this week from the workbook
meetings-source-help = Download the official file from jw.org and upload it here. It is read on this device only.
meetings-source-missing-help = This week is planned, but the workbook text is not on this device. Download the file from jw.org and upload it.
meetings-source-refresh-help = Only this week changes: its parts follow the workbook and the assignments stay. Download the file from jw.org and upload it.
meetings-source-obtain = Obtain from the web
meetings-source-download = Download from jw.org
meetings-source-upload = Upload file
meetings-workbook-on-device = The workbook is now on this device.
meetings-workbook-file-other-weeks = This file does not have the shown week. Choose the workbook of this week.
meetings-weekend-study-refresh = Refresh study
meetings-weekend-source-title = Get this week's study edition
meetings-weekend-source-refresh-title = Refresh this week from the study edition
meetings-weekend-source-help = The Watchtower study edition gives the study article and its songs. Download the official file from jw.org and upload it here. It is read on this device only.
meetings-weekend-source-missing-help = This week has its study article, but its title is not on this device. Download the study edition from jw.org and upload it.
meetings-weekend-source-refresh-help = Only this week changes: its study article and songs follow the edition, the opening song and the assignments stay. Download the file from jw.org and upload it.
meetings-weekend-study-on-device = The study edition is now on this device.
meetings-weekend-study-file-other-weeks = This file does not have the shown week. Choose the study edition of this week.
meetings-announcements = Announcements
meetings-announcements-subtitle = News and notices for { $congregation }.
meetings-announcements-count = { $count } of { $max } announcements
meetings-announcements-none = No announcements
meetings-announcements-none-help = Announcements for the congregation show here and on the home page.
meetings-announcements-see-all = See all
meetings-announcements-see-all-count = See all { $count }
meetings-announcement = Announcement
meetings-announcement-add = Add announcement
meetings-announcement-since = From { $date }
meetings-announcement-not-public = Not public yet
meetings-announcement-title = Title
meetings-announcement-description = Description
meetings-announcement-from = Public from
meetings-announcement-from-help = Everyone sees it from this day. Before, only the people who may change announcements see it.
meetings-announcement-to = Last day
meetings-announcement-to-help = Optional. The day after, it is deleted with its file.
meetings-announcement-file = File
meetings-announcement-file-help = A photo or a PDF, up to { $size }. Big photos are made smaller. The file is encrypted like the rest of the data.
meetings-announcement-attach = Attach a photo or PDF
meetings-announcement-replace = Replace the file
meetings-announcement-remove-file = Remove the file
meetings-announcement-file-too-big = The file is too big. Choose a smaller one (up to 1.5 MB).
meetings-announcement-file-kind = Only photos (JPEG, PNG, WebP, GIF) and PDF files can be attached.
meetings-announcement-file-unreadable = This photo could not be read. Try another one.
meetings-announcement-file-gone = This file is no longer available.
meetings-announcement-limit-reached = A congregation keeps up to { $count } announcements. Delete an old one first.
meetings-announcement-saved = Announcement saved
meetings-announcement-saving = Saving…
meetings-announcement-deleted = Announcement deleted
meetings-announcement-delete-title = Delete this announcement?
meetings-announcement-delete-message = It is deleted for everyone, with its file.
meetings-announcement-download = Download
meetings-announcement-share = Share
meetings-announcement-no-pdf-viewer = This PDF cannot be shown here (it may be damaged or locked with a password). Download it to open it.
meetings-congregations-search = Search by name, number, coordinator or address
meetings-congregations-none-found = No congregation matches the search.
meetings-weekend-hospitality-setting = Hospitality for visiting speakers
meetings-weekend-hospitality-setting-help = Choose who hosts each visiting speaker. Off: nobody is asked to host, and the schedule has no host.
meetings-weekend-talk-all-help = All talks are shown when no speaker is chosen or the speaker has no list of talks (Public talks › Speakers).
meetings-announcement-pages = { $count ->
    [one] 1 page
   *[other] { $count } pages
}
