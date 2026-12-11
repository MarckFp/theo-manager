# users: English source texts. Ids start with "users-".

## All users: list, filters and export

users-all-users = All users
users-all-users-subtitle = { $congregation } · Publishers, Bible students and visitors
users-count = { $total ->
    [one] { $shown } of { $total } user
   *[other] { $shown } of { $total } users
}
users-people-of-total = { $total ->
    [one] { $shown } of { $total } person
   *[other] { $shown } of { $total } people
}
users-you = You
users-add-user = Add user
users-empty-title = No users yet
users-empty-description = Add the publishers, Bible students and visitors of { $congregation }.
users-no-match = No users match
users-card-moved = Moved { $moved } · removed { $removed }
users-facet-current = Current
users-facet-not-anointed = Not anointed
users-facet-consent = Consent
users-facet-consent-yes = Consent recorded
users-facet-consent-no = No consent recorded
users-facet-emergency = Emergency contact
users-facet-emergency-yes = Has emergency contacts
users-facet-emergency-no = No emergency contact
users-facet-no-labels = No labels
users-describe-search = Search: "{ $query }"
users-describe-filter = { $filter }: { $values }
users-describe-or = {" "}or{" "}
users-list-and = {" "}and{" "}
users-export-note = Exported files are not encrypted. Keep them safe and delete them when you no longer need them.
users-export-pdf-help = To print or share
users-export-docx-help = To edit before printing
users-export-csv-help = Every field, for spreadsheets
users-export-nothing = There is nothing to export. Change the filters first.
users-export-subtitle = { $count ->
    [one] { $filters } · { $count } user · { $date }
   *[other] { $filters } · { $count } users · { $date }
}

## Moved away

users-moved-away-subtitle = Kept for 1 year after they move away, then removed for good.
users-moved-away-empty-title = Nobody has moved away
users-moved-away-empty-description = When someone moves to another congregation, open their page and choose Moved away. They stay here for 1 year.

## Person page

users-not-found-title = User not found
users-not-found-heading = This user does not exist
users-not-found-description = They may have been deleted.
users-new-title = New user
users-new-subtitle = Add a publisher, Bible student or visitor.
users-added = User added.
users-check-fields = Check the fields marked in red.
users-autosave = Changes are saved automatically.
users-card-personal = Personal
users-card-contact = Contact
users-card-data-protection = Data protection and notes
users-choose = Choose…
users-birthday = Birthday
users-age-years = Age: { $years } years
users-baptised-years = Baptised: { $years } years
users-baptism-date = Baptism date
users-pioneer-number = Pioneer number
users-address-line-1 = Address line 1
users-address-line-2 = Address line 2
users-postal-code = Postal code
users-city = City
users-consent-date = Consent date
users-consent-date-field = Personal consent date
users-consent-date-help = The date this person agreed that the congregation keeps their data.
users-notes-help = Only what the congregation needs. At most 2,000 characters.
users-type-since = Type since
users-type-since-help = Reports before this month follow the previous type: { $previous }.
users-group-help-leads = Also { $roles }, and so a member of that group.
users-lead-overseer-of = overseer of { $group }
users-lead-assistant-of = assistant of { $group }
users-group-only-publishers = Only publishers can be in a field service group.
users-infirm-help = Cannot go out in the ministry as usual, for example because of age or illness. Their hour goal then counts as met.
users-cleanup-title-existing = Not saved yet: this change also
users-cleanup-title-new = When you save
users-not-saved-title = Not saved
users-not-saved-text = Fix the fields marked in red to save your changes.
users-this-is-you = This is you
users-this-is-you-text = Your account is linked to this person: your assignments and reports are the ones of this person.
users-after-saving = After saving
users-after-saving-cloud = You can add labels, family relationships and emergency contacts, and invite this person so they can use the app.
users-after-saving-local = You can add labels, family relationships and emergency contacts.
users-moved-banner-title = Moved away on { $date }
users-moved-banner-text = Theo Manager removes this person and their history for good on { $date }. Until then you can still edit them, or move them back.
users-moved-back = { $name } is a current user again. Choose their field service group.

## Moving away

users-move-title = { $name } moved away
users-move-description = They leave the current users and are kept for 1 year, then removed for good with their history.
users-move-date = Date they moved away
users-move-date-error = Enter a date that is not in the future.
users-move-invite-error = The invite could not be cancelled, so nothing changed: { $error }
users-moved-away-done = Marked as moved away.
users-move-family = The family moved too
users-move-family-help = { $names } move away as well, and stay a family.
users-move-consequences-title = This also changes

## Deleting

users-delete-self-title = You cannot delete yourself
users-delete-self-local = This is a Local congregation: you are its only user, so you cannot delete yourself from it.
users-delete-self-only-admin = You are the only administrator. Make someone else an administrator first (Users › Permissions), then you can leave.
users-delete-self-confirm-title = Delete yourself from { $congregation }?
users-delete-self-message = You lose your access to { $congregation }: it is removed from your congregations. An administrator can invite you again.
users-left-congregation = You left the congregation.
users-remove-account-first = Remove the account first
users-delete-title = Delete { $name }?
users-delete-message = They disappear from lists, filters and exports. Past assignments and reports keep their name. An open invite stops working.
users-delete-invite-error = The invite could not be cancelled, so nothing was deleted: { $error }
users-deleted = { $name } was deleted.

## Account and invitation

users-account = Account
users-account-none = No account. Invite them so they can see their assignments, add absences and submit their reports.
users-remove-account = Remove account
users-remove-account-title = Remove the account of { $name }?
users-remove-account-description = They can no longer open this congregation. Their person stays in All users.
users-account-removed-full = Account removed. Tell the new congregation password in person to the other full-access members.
users-account-removed = Account removed. Their keys were replaced.
users-remove-account-keys = The server refuses them at once. The keys they held are replaced: new data uses new keys that only the remaining members get. What is already on their devices cannot be called back.
users-checking-access = Checking their access…
users-full-access-title = They have full access
users-full-access-text = They know the congregation password, so it is replaced too. Note the new one now and tell it in person to the other full-access members; they keep opening the congregation with their account password.
users-new-congregation-password = New congregation password
users-invite-title = Invite { $name }
users-invite-description = They get their own account, linked to this person.
users-link-copied = Link copied.
users-link-copy-failed = The link could not be copied. Select it and copy it.
users-create-invitation = Create invitation
users-invitation-created = Invitation created. Send the link privately.
users-invite-send-title = Send this link to { $name } privately
users-invite-send-text = In person or in a private message. It is shown only now: copy it before you close this window. It works once and expires after 48 hours.
users-invite-preset = What they may do
users-invite-preset-help = A starting point: you can change their permissions after they join, in Users › Permissions.
users-invite-admin-option = Administrator: full access
users-invite-admin-warning = Full access: after joining, they also type the congregation password. Tell it to them in person, never in the link or a message.
users-invite-member-note = They open the congregation with their own account password; they never need the congregation password. The link gives them only the keys of what they may read.
users-invite-link-note = The link works once and expires after 48 hours. It never contains the congregation password.
users-invite-cancelled = The invite was cancelled. Its link no longer works.
users-invite-expired = Invite expired
users-invite-expired-text = The link expired on { $date } without being used. Cancel it, then make a new one.
users-cancel-invite = Cancel invite
users-invited = Invited
users-invite-waiting-until = Waiting for them to join; the link works until { $date }. It was shown once, when it was made. Lost it? Cancel the invite and make a new one.
users-invite-waiting = Waiting for them to join. The link was shown once, when it was made; it works once and expires after 48 hours. Lost it? Cancel the invite and make a new one.
users-invite-send-sample = Send this link privately, for example in person or in a private message. It works once and expires after 48 hours.
users-linked = Linked
users-linked-text = Signs in as @{ $username }. Permissions: { $permissions }.
users-edit-permissions = Edit permissions

## Family

users-family-member = Family member
users-choose-person = Choose a person…
users-relative-error = Choose a person and a relationship.
users-relative-added = Relative added.
users-family-is-head = Head of the family.
users-family-of = Family of { $head }.
users-family-head-changed = Family head changed.
users-leave-family = Leave family
users-left-family-new-head = Removed from the family. { $name } is now the family head.
users-left-family = Removed from the family.
users-no-family = Not in a family. Add a relative to start one.
users-relative = Relative
users-relative-kind = This relative is their
users-add-relative = Add relative
users-relation-father = Father
users-relation-mother = Mother
users-relation-spouse = Spouse
users-relation-son = Son
users-relation-daughter = Daughter
users-relation-brother = Brother
users-relation-sister = Sister
users-relation-other = Other relative
users-relation-error-same-person = Choose another person.
users-relation-error-gender = { $kind ->
    [father] { $name } cannot be the father (check the gender).
    [mother] { $name } cannot be the mother (check the gender).
    [son] { $name } cannot be the son (check the gender).
    [daughter] { $name } cannot be the daughter (check the gender).
    [brother] { $name } cannot be the brother (check the gender).
    [sister] { $name } cannot be the sister (check the gender).
   *[other] { $name } cannot have this relationship (check the gender).
}
users-relation-error-exists = These two persons already have a relationship.
users-relation-error-one-spouse = A person can have only one spouse.
users-relation-error-other-family = { $name } is already in the family of { $head }. Remove them from that family first.

## Emergency contacts

users-emergency-contacts = Emergency contacts
users-emergency-contact = Emergency contact
users-no-emergency-contact = No emergency contact yet.
users-add-emergency-contact = Add emergency contact
users-emergency-contact-saved = Emergency contact saved.
users-emergency-contact-deleted = Emergency contact deleted.
users-emergency-contact-description = Someone to call when this person cannot be reached or needs help.
users-contact-someone-else = Someone else (type below)
users-contact-from-family = From the family
users-contact-from-family-help = Fills in their details. Most emergency contacts are outside the congregation: then type them below.
users-contact-notes-help = For example how they are related.
users-contact-delete-title = Delete this emergency contact?
users-contact-delete-message = The contact is removed from this person.
users-contact-error-name = Enter the first and last name.

## Labels

users-labels-none-congregation = The congregation has no labels yet.
users-labels-description = Labels of the congregation. Put them on people, and filter by them in All users.
users-labels-none = No labels yet.
users-labels-count = { $count ->
    [one] { $count } label.
   *[other] { $count } labels.
}
users-label-saved = Label saved.
users-label-added = Label added.
users-label-deleted = Label deleted.
users-label-preview = Preview
users-label-change = Change label
users-label-new = New label
users-label-placeholder = For example: Needs a ride
users-colour = Colour
users-label-save = Save label
users-label-add = Add label
users-label-delete-title = Delete this label?
users-label-delete-message = The label is taken off everyone who has it.
users-label-error-name-missing = Enter a name for the label.
users-label-error-name-taken = There is already a label with this name.
users-color-gray = Gray
users-color-blue = Blue
users-color-green = Green
users-color-yellow = Yellow
users-color-red = Red

## Checks and what a change also does

users-unknown-person = Unknown person
users-error-unknown-person = Unknown person.
users-error-type-since-missing = Choose the month the type started.
users-error-type-since-future = The type cannot start in a future month.
users-error-first-name = Enter the first name.
users-error-last-name = Enter the last name.
users-error-gender = Choose the gender.
users-error-email = Enter an e-mail address like name@example.org.
users-error-birthday-invalid = Enter the birthday as a date.
users-error-birthday-future = The birthday cannot be in the future.
users-error-baptism-date-invalid = Enter the baptism date as a date.
users-error-baptism-date-future = The baptism date cannot be in the future.
users-error-consent-date-invalid = Enter the consent date as a date.
users-error-consent-date-future = The consent date cannot be in the future.
users-error-baptism-before-birthday = The baptism date must be after the birthday.
users-error-notes-too-long = Notes can have at most { $max } characters.
users-cleanup-pioneer-number = The pioneer number will be removed.
users-cleanup-baptism-date = The baptism date will be removed.
users-cleanup-appointment = The appointment will be removed (only for baptised brothers).
users-cleanup-infirm = "Infirm" will be turned off (only for regular and special pioneers and missionaries).
users-cleanup-anointed = "Anointed" will be turned off (only for baptised persons).
users-cleanup-group = They will leave their field service group (only for publishers).
users-cleanup-stop-leading = They will stop being { $role } (only for baptised brothers).
users-cleanup-privileges = { $count ->
    [one] { $count } privilege will be removed: { $names }.
   *[other] { $count } privileges will be removed: { $names }.
}
users-consequence-new-head = { $name } becomes the head of the family.
users-consequence-family-removed = Their family has only one other member, so the family is removed.
users-consequence-no-overseer = { $group } has no group overseer anymore.
users-consequence-no-assistant = { $group } has no group assistant anymore.
users-consequence-leaves-group = { $name } leaves the group { $group }.
users-consequence-access-ends = Their app access to this congregation ends, and open invitations are cancelled.

## Field service groups (checks)

users-group-error-name-missing = Enter a name for the group.
users-group-error-name-taken = Another group already has this name.
users-group-error-same-leader = The assistant must be another person than the overseer.
users-group-error-overseer-not-brother = Only a baptised brother can be the overseer.
users-group-error-assistant-not-brother = Only a baptised brother can be the assistant.
users-group-warning-no-overseer = This group has no overseer yet.
users-group-warning-no-assistant = This group has no assistant yet.
users-group-warning-not-appointed = { $name } is not an elder or a ministerial servant. They are recommended first.
users-group-warning-stays-member = { $name } is a member of { $group }, and stays a member there.
users-group-warning-also-leads = { $name } also leads { $group }.
users-leaders-other-brothers = Other baptised brothers

# An administrator views the app as someone else (to check permissions).
users-viewing-as-title = Viewing as { $name }
users-viewing-as = You see the app with their permissions and assignments. Changes you make are saved as usual.

# Users › Elderly care (M-14).
users-care-kind-transport = Transport
users-care-kind-visit = Care visit
users-care-kind-error-name = Give the kind of help a name.
users-care-kind-error-taken = There is already a kind of help with this name.
users-care-kind-error-used = Tasks use this kind of help: change or remove them first.
users-care-error-kind = Choose a kind of help.
users-care-error-person = Choose who is helped.
users-care-error-taken = This person already has a task of this kind: open it instead.
users-care-error-date = Choose the day.
users-care-error-future = Record visits and rides that took place, not future ones.
users-care-error-task = This task no longer exists.
users-care-subtitle = Rides to the meetings, care visits and other help for older or ill ones.
users-care-kind = Kind of help
users-care-kinds = Kinds of help
users-care-kinds-description = Transport and Care visit come with the app; add the other help your congregation organises.
users-care-add = Add help
users-care-search = Search by person, helper or note
users-care-count = { $shown } of { $total } tasks
users-care-empty-title = No help planned yet
users-care-no-match = No task matches
users-care-empty-description = Plan who drives an older one to the meetings, or who visits someone who is ill.
users-care-no-helper = No helper
users-care-last = Last: { $date }
users-care-helpers-list = Helped by { $names }
users-care-dialog-title = Help
users-care-dialog-description = One kind of help for one person: on which days, and who may help.
users-care-person = Who is helped
users-care-person-help = Someone of the congregation.
users-care-notes = Notes
users-care-notes-help = Practical details only (address, what to bring). Keep health details out.
users-care-helpers = Only these people help this person
users-care-history = Visits and rides
users-care-history-empty = None recorded yet.
users-care-visit-date = Day
users-care-visit-by = By
users-care-visit-by-nobody = Not said
users-care-visit-note = Note
users-care-visit-add = Record
users-care-visit-saved = Recorded.
users-care-saved = Saved.
users-care-deleted = Deleted.
users-care-delete-title = Delete this help?
users-care-delete-message = Its visits and rides go too.
users-care-kind-built-in = Comes with the app
users-care-tasks-count = { $count } tasks
users-care-kind-new = New kind of help
users-care-kind-edit = Add or change
users-care-kind-name-help = Empty: its own name, in the language in use.
users-care-kind-placeholder = For example: Shopping
users-care-kind-saved = Saved.
users-care-kind-delete-title = Delete “{ $name }”?
users-care-kind-delete-message = Only possible when no task uses it.
users-care-helpers-none-for-kind = Nobody gives this kind of help yet: choose the people here, or under Kinds of help.
users-care-helpers-from-kind = None chosen: the turns are filled from everyone who gives this help ({ $names }).
users-care-days = Days
users-care-days-help = The days the help is needed every week. Fill month makes a turn for each of them.
users-care-time-help = For example when the ride leaves. Optional.
users-care-per-turn = Helpers each time
users-care-kind-helpers = Who can give this help
users-care-kind-helpers-help = { $count ->
    [one] 1 person chosen. The turns are filled from them, in rotation.
   *[other] { $count } people chosen. The turns are filled from them, in rotation.
}
users-care-kind-helpers-count = { $count ->
    [one] 1 helper
   *[other] { $count } helpers
}
users-care-tab-help = Help
users-care-tab-turns = Turns
users-care-turn-add = Add turn
users-care-turns-no-days = No help has days yet. Open a help and choose its days first.
users-care-turns-filled-none = No new turns: every day already has one.
users-care-turns-added = { $count ->
    [one] 1 turn added.
   *[other] { $count } turns added.
}
users-care-turns-helpers-given = { $count ->
    [one] 1 helper given.
   *[other] { $count } helpers given.
}
users-care-turns-left = { $count ->
    [one] 1 place has nobody: everyone is away or already helps that day.
   *[other] { $count } places have nobody: everyone is away or already helps that day.
}
users-care-turns-unassigned = The helpers of the month were taken out.
users-care-turns-fill-assign-help = A turn for each day of each help, then helpers in rotation.
users-care-turns-fill-help = A turn for each day of each help, without helpers.
users-care-turns-assign = Give helpers
users-care-turns-assign-help = Turns without enough helpers get them. Chosen helpers stay.
users-care-turns-unassign = Take out helpers
users-care-turns-unassign-help = Every turn of the month loses its helpers. The turns stay.
users-care-turns-clear-help = Deletes every turn of the month.
users-care-turns-send-message = Helpers see their turns in My assignments and get a notice of what changed.
users-care-turns-clear-message = Every turn of the month is deleted. Turns already sent stay visible until you send again.
users-care-turns-empty-planner = Choose the days of each help, then use Fill month.
users-care-turns-without = { $count ->
    [one] 1 turn still needs a helper.
   *[other] { $count } turns still need a helper.
}
users-care-turns-calendar-empty = No turns this month.
users-care-turn-no-helper = No helper
users-care-turn-title = Turn
users-care-turn-description = { $count ->
    [one] One person helps each time.
   *[other] { $count } people help each time.
}
users-care-turn-task = Help
users-care-turn-helpers = Who helps
users-care-turn-helpers-help = { $chosen } of { $wanted } chosen. The people who may give this help come first.
users-care-turn-no-tasks = Add a help first.
users-care-turn-saved = Turn saved.
users-care-turn-deleted = Turn deleted.
users-care-turn-delete-title = Delete this turn?
users-care-turn-delete-message = If it was sent, helpers still see it until you send again.
users-care-turn-removed-help = Deleted, but helpers still see it until you send again.
users-care-turn-changed-help = Changed: helpers still see the version sent last until you send again.
users-care-fit-busy = Already helps that day
users-care-fit-not-listed = Not among the helpers of this help
users-reset-password-link = Send change password link
users-reset-password-help = Forgot their password? A link lets them choose a new one and keep their username. It works once, for 24 hours.
users-reset-link-ready = Password link ready
users-reset-link-text = Send it to them only (it lets anyone who has it set the password). Their access comes back by itself once they signed in with the new password while your app is open.
users-care-export-title = Export the turns
users-care-export-turns-help = Every turn of the chosen months, with who helps.
users-care-export-csv = One line per help, for spreadsheets
users-care-export-empty = There is no help to export.
users-care-export-helpers = Helpers
users-care-export-last = Last visit or ride
users-care-stat-turns = Turns
users-care-stat-sent = sent turns
users-care-stat-short = Without enough helpers
users-care-stat-short-help = of the sent turns
users-care-stat-helped = Helped
users-care-stat-visits = Visits and rides
users-care-stat-recorded = recorded on the help
users-care-stat-per-helper = Turns per helper
users-care-stat-per-kind = Turns per kind of help
users-care-stat-per-person = Turns per person helped
users-care-stat-nobody = Nobody gives help yet: choose the helpers under Kinds of help.
users-care-stat-none = No turns sent in this period.
users-care-turns-count = { $count ->
    [one] 1 turn
   *[other] { $count } turns
}
users-alias = Alias
users-alias-help = Shown in the app instead of the name, for example "Mike Brown". Reports use it too unless the congregation turns that off (Display defaults).
