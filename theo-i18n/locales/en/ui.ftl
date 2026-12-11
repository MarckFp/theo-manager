# ui: English source texts. Ids start with "ui-".

# Actions (one label per action, everywhere: R-422)
action-save = Save
action-cancel = Cancel
action-back = Back
action-next = Next
action-finish = Create congregation
action-edit = Edit
action-delete = Delete
action-add = Add
action-customize = Customize
action-done = Done
action-reset-layout = Reset layout
action-sign-in = Log in
action-sign-up = Sign up
action-sign-out = Sign out
action-lock = Lock
action-unlock = Unlock
action-unlock-biometric = Unlock with biometrics
action-create-congregation = New congregation
action-try-demo = Try the demo
action-regenerate = Generate another
action-export = Export
action-invite = Invite
action-filters = Filters
action-clear-filters = Clear filters
action-remove = Remove
action-make-family-head = Make family head
action-copy-link = Copy link
action-copy = Copy
action-move-away = Mark as moved away
action-move-back = Move back
action-view = Show
action-view-as = View as this person
action-stop-view-as = Back to my view
action-add-members = Add members
action-settings = Settings
action-create-backup = Create backup
action-restore-backup = Restore backup
action-move-to-cloud = Move to the Cloud
action-move-to-device = Move to this device
action-manage-labels = Labels
action-apply = Apply
action-undo = Undo
action-send = Send

# General
ui-close = Close
ui-choose = Choose
ui-move-up = Move up
ui-move-down = Move down
# Screen reader label of an edit button: "Edit Bible reading".
ui-edit-named = Edit { $name }
# Screen reader label of a row's action button: "Remove Anna Lee".
ui-row-action = { $action } { $name }
ui-select-all = Select all
ui-step-of = Step { $current } of { $total }
ui-timeline-next = Next
ui-nav-main = Main

# Shell and congregation switcher
ui-version = Version { $version }
ui-my-settings = My settings
ui-create-congregation = Create congregation
ui-choose-congregation = Choose congregation
ui-congregations = Congregations
ui-workspace-settings = Settings of { $name }

# Month, year and week pickers
ui-previous-month = Previous month
ui-next-month = Next month
ui-previous-year = Previous year
ui-next-year = Next year
ui-previous-week = Previous week
ui-next-week = Next week

# Calendar. A full date: "3 November 2026".
ui-date-day-month-year = { $day } { $month } { $year }
ui-calendar-more = +{ $count } more
ui-calendar-day-label = { $count ->
    [one] { $day } { $month }, { $count } event
   *[other] { $day } { $month }, { $count } events
}
ui-calendar-whole-month = Whole month
ui-calendar-empty = Nothing on these days.
ui-calendar-day = Day { $day }

# Charts
ui-chart-bar = Bar chart
# A value read by screen readers: "May: 12 h".
ui-chart-value = { $label }: { $value }
ui-chart-no-value = no value
ui-month-done = Report submitted
ui-month-missing = Report missing
ui-month-not-counted = Not counted
ui-progress-expected = Expected by now

# Dashboard (screen reader labels)
ui-widget-move = Move { $name }
ui-widget-remove = Remove { $name }
ui-widget-resize = Resize { $name }
ui-widget-resize-width = Change the width of { $name }
ui-widget-resize-height = Change the height of { $name }

# Filters
ui-filters-help = Choose one or more values per filter. Results must match every filter.
# On the button that closes the filter sheet: "Show 12 of 40 users".
ui-filters-show = Show { $summary }
ui-filter-clear = Clear { $filter }

# Forms
ui-password-show = Show password
ui-password-hide = Hide password
ui-password-very-weak = Very weak
ui-password-weak = Weak
ui-password-fair = Fair
ui-password-strong = Strong
ui-password-very-strong = Very strong
# A rule of a checklist, for screen readers.
ui-rule-met = Done: { $rule }
ui-rule-missing = Missing: { $rule }
# A cell of a number grid, for screen readers: "Midweek meeting, Week 1 (Thu 5)".
ui-grid-cell = { $row }, { $column }
ui-grid-cell-when = { $row }, { $column } ({ $when })

# Encryption illustration
ui-encryption-devices = Your devices
ui-encryption-encrypted = Encrypted before it leaves
ui-encryption-server = Server sees only this

# Map
ui-map-hint-area-drafting = Tap to add corners. Tap the first corner or ✓ to close the area.
ui-map-hint-area = Tap the map to place the first corner of the area.
ui-map-hint-line-drafting = Tap to add points. Tap ✓ to finish the line.
ui-map-hint-line = Tap the map to start the line.
ui-map-hint-marker = Tap the map where the marker goes.
ui-map-hint-corner = Corner selected: delete it with the minus button. On a computer, right-click a corner to delete it.
ui-map-hint-selected = Drag a corner to move it, or a small dot to add one. Tap a corner to select it; right-click deletes it.
ui-map-hint-pan = Drag to move the map. Tap a shape to change it.
ui-map-hint-pan-empty = Drag to move the map. Tap a shape to change it. Start with the area tool.
ui-map-full-screen = Full screen
ui-map-leave-full-screen = Leave full screen
ui-map-zoom-in = Zoom in
ui-map-zoom-out = Zoom out
ui-map-show-all = Show everything
ui-map-save-view = Use this view as the default
ui-map-my-location = My location
ui-map-locating = Finding your location…
ui-map-you-are-here = You are here
ui-map-location-denied = The app may not use your location. Allow it in the browser or system settings.
ui-map-location-unavailable = Your location is not available right now.
ui-map-tool-pan = Move the map and select
ui-map-tool-area = Draw an area
ui-map-tool-line = Draw a line
ui-map-add-marker = Add a marker
ui-map-undo-point = Take back the last point
ui-map-finish = Finish
ui-map-edit-marker = Edit the marker
ui-map-delete-corner = Delete the selected corner
ui-map-delete-shape = Delete the selected shape
ui-map-images-off = Map images are off
ui-map-marker = Marker
ui-map-marker-help = A short title, shown next to the point. For example: Gate code 1234, or Dog.
ui-map-marker-placeholder = For example: Entrance at the back
ui-map-colour = Colour
ui-colour-blue = Blue
ui-colour-green = Green
ui-colour-yellow = Yellow
ui-colour-red = Red
ui-colour-grey = Grey

# Landing footer
ui-landing-privacy = End-to-end encrypted · No trackers

# Themes
ui-theme-theo = Theo (default)
ui-theme-preview = Colours of { $theme }
ui-viewer-zoom-in = Show at full size
ui-viewer-zoom-out = Fit to the screen
ui-viewer-page-of = { $name }, page { $page } of { $total }
ui-viewer-drawing = Drawing the pages… { $done } of { $total }
