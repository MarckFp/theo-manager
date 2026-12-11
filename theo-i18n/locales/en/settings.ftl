# settings: English source texts. Ids start with "settings-".

## Section pages still to be built

settings-coming-title = { $page } is coming
settings-coming-description = This page gets its own data-modeling session before it is built (REQUIREMENTS.md phase 3).

## Page not found

settings-not-found-title = Page not found
settings-not-found-subtitle = There is nothing at /{ $path }.
settings-not-found-empty = This page does not exist
settings-go-home = Go home

## Preferences (Me and congregation settings)

settings-congregation-default = Congregation default ({ $value })
# A one-line example of the preferences: date, time, a sample name and the first day of the week.
settings-preview = { $date } · { $time } · { $name } · Weeks start on { $weekday }
settings-sample-first-name = John
settings-sample-last-name = Smith
settings-example = Example: { $example }
settings-language = Language
settings-language-help = The language of the app's texts.
settings-date-format = Date format
settings-time-format = Time format
settings-week-start = First day of the week
settings-name-format = Name format

## Congregation settings

settings-subtitle = { $congregation } · Congregation settings
settings-mode-local = Local
settings-mode-local-help = Stored only on this device
settings-mode-cloud = Cloud
settings-no-number = No number
settings-number = Number { $number }
settings-time-zone = Time zone
settings-display-defaults = Display defaults
settings-display-defaults-help = Everyone in the congregation uses these, unless they choose their own in their profile.
settings-defaults-saved = Congregation defaults saved.
settings-activity-log = Activity log
settings-activity-log-empty = No changes recorded yet. Permissions, invites, moves, exports and restored backups are recorded here.
settings-log-exported = Exported the congregation.
settings-log-invited = Invited { $name } ({ $kind }).
settings-log-invite-cancelled = Cancelled the invite of { $name }.
settings-log-moved-to-cloud = Moved the congregation to the Cloud.
settings-log-moved-to-device = Moved the congregation from the Cloud to this device.
settings-log-account-removed = Removed the account of { $name } (@{ $username }); their keys were replaced.
settings-log-account-removed-new-password = Removed the account of { $name } (@{ $username }); their keys were replaced, with a new congregation password.
settings-log-details-changed = Changed the congregation details.
settings-log-backup-restored = Restored a backup made on { $date } UTC.
# The activity log line of a permission change. $changes is a list of changes, separated by ";".
settings-log-permissions = Permissions of { $name }: { $changes }.

## Details and meeting times dialog

settings-meeting-times = Meeting times
settings-congregation-details = Congregation details
settings-details-dialog-help = Everyone in the congregation sees these.
settings-name-required = Enter the congregation name.
settings-time-invalid = Enter a time, for example { $example }.
settings-meeting-times-saved = Meeting times saved.
settings-details-saved = Congregation details saved.
settings-congregation-name = Congregation name
settings-congregation-number = Congregation number
settings-congregation-number-help = Optional. The number your congregation uses, if any.
settings-meeting-language = Meeting language
settings-meeting-language-help = Used to import meeting content.

## Server log (Cloud)

settings-server-log = Server log
settings-server-log-help = Kept by the server: who changed what, and when. It never shows the content, which only members can decrypt.
settings-server-log-error = The server log could not be read: { $error }
settings-server-log-empty = Nothing recorded yet.
settings-server-log-retention = Lines older than a year are removed.
# Shown as "@server" when the server itself made the change.
settings-server-actor = server
settings-show-more = Show more
settings-audit-record-created = Added a record in { $collection }
settings-audit-record-changed = Changed a record in { $collection }
settings-audit-record-deleted = Deleted a record in { $collection }
settings-audit-member-created = { $user } joined
settings-audit-member-changed = Membership of { $user } changed
settings-audit-member-deleted = { $user } left or was removed
settings-audit-invite-used = An invite was used ({ $invite })
settings-audit-invite-created = Invite made ({ $invite })
settings-audit-invite-changed = Invite changed
settings-audit-invite-deleted = Invite cancelled or removed
settings-audit-password-created = Congregation password set
settings-audit-password-changed = Congregation password changed
settings-audit-password-deleted = Congregation password removed
settings-audit-key-created = Key { $key } made
settings-audit-key-changed = Key { $key } changed
settings-audit-key-deleted = Key { $key } removed
settings-audit-grant-created = Keys given: { $target }
settings-audit-grant-changed = Keys changed: { $target }
settings-audit-grant-deleted = Keys taken back: { $target }
# An entry the app does not know yet: the server's own codes.
settings-audit-other = { $action } { $what }

## Collections (the server log names them)

settings-collection-congregation = congregation details
settings-collection-people = people
settings-collection-families = families
settings-collection-groups = field service groups
settings-collection-labels = labels
settings-collection-absences = absences
settings-collection-access = permissions
settings-collection-owner = congregation owner
settings-collection-log = activity log
settings-collection-custom-tasks = custom tasks
settings-collection-reports = field service reports
settings-collection-aux-short-months = months with a 15-hour goal
settings-collection-aux-plans = auxiliary pioneer plans
settings-collection-attendance = meeting attendance
settings-collection-ministry-log = ministry log
settings-collection-ministry-carried = carried-over minutes
settings-collection-personal-goals = personal goals
settings-collection-events = events
settings-collection-service-presets = weekly meetings for field service
settings-collection-service-meetings = meetings for field service
settings-collection-notices = assignment notices
settings-collection-witnessing = public witnessing settings
settings-collection-shift-presets = weekly public witnessing shifts
settings-collection-shifts = public witnessing shifts
settings-collection-midweek-weeks = midweek meeting schedule
settings-collection-midweek-settings = midweek meeting settings
settings-collection-weekend-weeks = weekend meeting schedule
settings-collection-weekend-settings = weekend meeting settings
settings-collection-talk-settings = public talk settings
settings-collection-other-congregations = other congregations
settings-collection-visiting-speakers = visiting speakers
settings-collection-speaker-talks = talks of local speakers
settings-collection-outgoing-talks = outgoing talks
settings-collection-duty-types = duty types
settings-collection-duty-meetings = meeting duties
settings-collection-cleaning = cleaning
settings-collection-maintenance-tasks = maintenance tasks
settings-collection-maintenance-settings = Maintenance categories and labels
settings-collection-maintenance-reports = Maintenance reports
settings-collection-territories = territories
settings-collection-territory-assignments = territory assignments
settings-collection-territory-settings = territory settings
settings-collection-territory-categories = territory categories
settings-collection-territory-labels = territory labels
settings-collection-assignment-labels = assignment labels

## Export, import and storage

settings-data-title = Export, import and storage
settings-data-help = An export is one small file with all the data of { $congregation }: people, meetings, duties, talks, reports, territories, permissions and settings. It is always encrypted, with a password you choose when exporting. Keep it in a safe place.
settings-export = Export
settings-import = Import
settings-stored-cloud = Stored in the Cloud: encrypted on the Theo Manager servers, for every member.
settings-stored-device = Stored on this device only, encrypted.
settings-move-owner-only = Only the owner can move it to a device.
settings-imported = { $count ->
    [one] Imported: { $count } person. Everything else was replaced too.
   *[other] Imported: { $count } people. Everything else was replaced too.
}

## Export dialog

settings-export-title = Export { $congregation }
settings-export-description = One encrypted file with all the data. Import it later here, in another congregation, or after moving between this device and the Cloud.
settings-export-strong-password = Use a strong password (at least “Strong”) and type it twice.
settings-export-confirm-written = Confirm that you wrote the password down.
settings-password-generated = Generated password
settings-password-own = My own password
settings-file-password = Password of the file
settings-repeat-the-password = Repeat the password
settings-password-written = I have written this password down
settings-password-written-help = It is shown only now.
settings-export-password-note = Without this password nobody can open the file, not even you. It is not the congregation password, so the file can be handed on without giving that away. Encrypting takes a few seconds on purpose.

## Move dialog

settings-move-fill-new = Fill in every field; the password must be strong and typed twice.
settings-move-fill-existing = Fill in the username and the password.
settings-moved-to-cloud = Moved to the Cloud. Open it with your Cloud account, on any device.
settings-moved-to-device = Moved to this device. Open it with the congregation password here.
settings-account-cloud-existing = I have a Cloud account
settings-account-device-existing = Account on this device
settings-account-new = New account
settings-move-to-cloud-title = Move { $congregation } to the Cloud
settings-move-to-device-title = Move { $congregation } to this device
settings-move-to-cloud-description = It moves to the Theo Manager Cloud and leaves this device.
settings-move-to-device-description = It moves to this device and leaves the Cloud.
settings-move = Move
settings-what-happens = What happens
settings-move-to-cloud-steps = 1. You sign in to your Cloud account, or create one. 2. Everything is copied to the Cloud, encrypted on this device first, with the same congregation password. 3. Only then is the copy on this device deleted. Afterwards you open it with your Cloud account, on any device, and you can invite others.
settings-everybody-loses-access = Everybody else loses access
settings-move-to-device-warning = Only you keep it, on this device. The Cloud copy is deleted for everyone: the other members can no longer open it, open invites stop working, and this cannot be undone. Export it first if you want to keep a copy. Afterwards you open it with the congregation password on this device.
settings-your-name = Your name
settings-username = Username
settings-username-help = Not your real name: the server can see usernames.
settings-cloud-password = Cloud account password
settings-password = Password
settings-repeat-password = Repeat password
settings-understand-loss = I understand that everybody else loses access
settings-understand-loss-help = The congregation will exist only on this device.

## Import dialog

settings-choose-backup = Choose a backup file.
settings-no-file = No file chosen
settings-file-size = { $name } ({ $size } KB)
settings-import-description = Choose an export file ({ $extension }) and type its password.
settings-import-replace = Import and replace
settings-import-warning-title = This replaces all data of { $congregation }
settings-import-warning = Everything that is not in the file is lost, for everyone who uses this congregation. The congregation password and where it is stored stay as they are.
settings-export-file = Export file
settings-choose-file = Choose file

## Me

settings-preferences = Preferences
settings-preferences-help = By default you use your congregation's settings. Choose a value to use your own.
settings-appearance = Appearance
settings-same-layout = Same home layout on all my devices
settings-same-layout-help = Your arrangement of the home widgets is saved with your account, encrypted. Turn it off to give this device its own arrangement.
settings-theme = Theme
settings-theme-light = Light
settings-theme-dark = Dark
settings-theme-system = System
settings-security = Security
settings-passkey-on = Passkey unlock is on for this device.
settings-passkey-failed = Passkey unlock is not on: { $error }
settings-passkey-off = Passkey unlock is off.
# $method: "Windows Hello", "Touch ID", "passkey (fingerprint or face)"…
settings-unlock-with = Unlock { $congregation } with { $method }
settings-unlock-with-help = The congregation's key is sealed by the passkey and kept only on this device; without the passkey's fingerprint, face or PIN it cannot be opened.
settings-cloud-no-passkey = This Cloud congregation opens with your account; it needs no passkey of its own.
settings-passkey-unavailable = Passkey unlock is not available here yet: it needs the browser's passkeys (the installed apps will use the device's own key store).
settings-stay-unlocked = Stay unlocked on this device
settings-stay-unlocked-help = After closing or reloading the app, it opens without the congregation password for this long after you last used it. Lock always asks again.
settings-stay-lock-on-close = Lock when the app is closed or reloaded
settings-stay-locks = The app locks when it is closed or reloaded.
settings-stay-saved = Saved for this device.

## Permissions page

settings-permissions = Permissions
settings-permissions-subtitle = { $congregation } · What each account may see and change in the app
settings-permissions-local-title = Local congregation
settings-permissions-local = Only you use this congregation, on this device, and you have every permission. Permissions are for Cloud congregations, where other people join with an invite. In the demo, open Hillcrest to try them.
settings-permissions-listed = Only people who joined the app are listed. Not listed: { $invited } invited (permissions after they join) and { $without } without an account.
settings-permissions-search = Search by name or username
settings-accounts-count = { $total ->
    [one] { $shown } of { $total } account
   *[other] { $shown } of { $total } accounts
}
settings-nobody-joined = Nobody has joined yet
settings-nobody-joined-help = Invite people from their page in Users › All users.
settings-created-congregation = Created the congregation
settings-not-found = Not found
settings-person-not-found = This person does not exist
settings-no-account = No account
settings-no-account-help = Only people who joined the app can have permissions. Invite them from their page first.
settings-permissions-saved = Permissions saved.
settings-permissions-not-synced = Permissions saved in the congregation, but not yet on the server: { $error }
settings-permissions-of = { $username } · Permissions
settings-start-from-preset = Start from a preset
settings-preset = Preset
settings-preset-chosen-help = { $description } The permissions below are filled in; review them and save.
settings-preset-help = A ready set of permissions for a common responsibility. You can change them afterwards.
settings-choose-preset = Choose a preset…
settings-administrator = Administrator
settings-owner-admin = Created the congregation, so always an administrator: every permission, now and for new pages.
settings-administrator-help = Every permission, now and for new pages. Only administrators can change permissions.
settings-groups-and-reports = Field service groups and reports
settings-own-group-read = Read their own group
settings-own-group-read-help = Contact details, field service reports and family of the members of their own field service group.
settings-all-groups-read = Read all groups
settings-all-groups-read-help = The same information for the members of every field service group.
settings-own-group-reports = Write the reports of their own group
settings-own-group-reports-help = Enter and change the field service reports of their own group. To write all reports, give Write on Field service reports below.
settings-option-no-access = No access
settings-option-read = Read
settings-option-write = Write
settings-settings-permission-help = Details, meeting times, display defaults, backup and the activity log.
settings-permissions-footnote = Write includes read. Users › Permissions is for administrators only.

## Permissions: summaries, presets, page names and the log of changes

settings-no-permissions = No permissions
settings-permissions-count = { $count ->
    [one] { $count } permission
   *[other] { $count } permissions
}
settings-no-account-error = Only people who joined the app can have permissions.
settings-preset-secretary = Secretary
settings-preset-secretary-description = People, families, privileges, all reports and groups.
settings-preset-service-overseer = Service overseer
settings-preset-service-overseer-description = Everything in Ministry, and reading all groups.
settings-preset-group-overseer = Group overseer
settings-preset-group-overseer-description = Their own group: members and reports.
settings-preset-lmm-overseer = Life and Ministry overseer
settings-preset-lmm-overseer-description = The midweek meeting schedule.
settings-preset-talk-coordinator = Public talk coordinator
settings-preset-talk-coordinator-description = Public talks, outgoing talks and the weekend meeting.
settings-preset-duties-coordinator = Duties coordinator
settings-preset-duties-coordinator-description = Audio, video and stage, attendants, microphones, cleaning and maintenance.
settings-preset-publisher = Publisher
settings-preset-publisher-description = Their own assignments, reports, group names and territories.
settings-page-all-users = All users
settings-page-privileges = Privileges
settings-page-absences = Absences
settings-page-elderly-care = Elderly care
settings-page-moved-away = Moved away
settings-page-public-talks = Public talks
settings-page-outgoing-talks = Outgoing talks
settings-page-attendance = Meeting attendance
settings-page-events = Events
settings-page-service-meetings = Meetings for field service
settings-page-audio-video = Audio, video and stage
settings-page-attendants = Attendants
settings-page-microphones = Microphones
settings-page-cleaning = Cleaning
settings-page-maintenance = Maintenance
settings-page-custom-tasks = Custom tasks
settings-page-settings = Congregation settings
# Access levels inside a sentence of the activity log ("Events: no access → read").
settings-level-none = no access
settings-level-read = read
settings-level-write = write
settings-change-made-admin = made administrator
settings-change-no-longer-admin = no longer administrator
settings-change-own-group-read-on = read their own group: on
settings-change-own-group-read-off = read their own group: off
settings-change-all-groups-read-on = read all groups: on
settings-change-all-groups-read-off = read all groups: off
settings-change-own-group-reports-on = write the reports of their own group: on
settings-change-own-group-reports-off = write the reports of their own group: off
settings-change-page = { $page }: { $from } → { $to }

## Exported files (PDF)

settings-pdf-footer = { $title } · page { $page } of { $pages }

settings-light-theme = Light theme
settings-dark-theme = Dark theme

settings-reminders = Reminders
settings-reminders-help = When to be reminded of your assignments. Choose as many as you like.
settings-reminders-where = On this device. They show while the app is open, and when you open it (if the assignment has not started). The installed app in Chrome or Edge also shows them while closed, when the browser wakes it (it may be late). The device keeps the list of your coming assignments for this, without encryption.
settings-reminder-morning = On the day, at 8:00
settings-reminder-hour = 1 hour before
settings-reminder-day = 24 hours before
settings-reminder-two-days = 2 days before
settings-reminder-week = 1 week before
settings-reminder-title = Reminder: { $what }

settings-collection-care-kinds = Kinds of elderly care
settings-collection-care-tasks = Elderly care
settings-log-password-changed = Changed the congregation password.
settings-congregation-security = Congregation password
settings-congregation-security-help = The password opens this congregation on this device. Deleting the congregation removes all its data from this device.
settings-congregation-security-help-cloud = The congregation password is for administrators. Deleting the congregation removes all its data from the server, for everyone (its owner only).
settings-change-password = Change the password
settings-change-password-help = Everything stays as it is: only the password that opens the congregation changes. Tell the other administrators the new one.
settings-current-password = Congregation password
settings-new-password = New password
settings-new-password-help = At least “Strong”. Write it down: without it nobody can open the congregation with a password.
settings-password-changed = Password changed.
settings-delete-congregation = Delete the congregation
settings-delete-congregation-title = Delete { $congregation }?
settings-delete-congregation-local = All its people, plans and reports are removed from this device. This cannot be undone: export a backup first if you may need them.
settings-delete-congregation-cloud = All its people, plans and reports are removed from the server, for every member. This cannot be undone: export a backup first if you may need them.
settings-delete-type-name = Type “{ $congregation }” to confirm
settings-congregation-deleted = Congregation deleted.
settings-collection-care-turns = Elderly care turns
settings-log-reset-link = Password link made for { $name }
settings-collection-own-absences = Absences people added themselves
settings-page-announcements = Announcements
settings-collection-announcements = Announcements
settings-collection-files = Announcement files
settings-report-alias = Aliases in reports and exports
settings-report-alias-help = On: printed and exported lists use the alias of people who have one. Off: they use the name, in the order chosen above.
settings-own-territories = See their own territories
settings-own-territories-help = The territories they have now, with the map, the addresses and the do-not-calls, without access to Territories. Their device gets the territories key: the app shows them only their own.
settings-change-own-territories-on = see their own territories: on
settings-change-own-territories-off = see their own territories: off
