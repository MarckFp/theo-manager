# territories: English source texts. Ids start with "territories-".

## Shared in the area

territories-territory-title = Territory { $title }
territories-unknown-person = Unknown person
territories-category = Category
territories-categories = Categories
territories-label = Label
territories-no-category = No category
territories-status-available = Available
territories-status-assigned = Assigned
territories-status-late = Late
territories-never-completed = Never completed
territories-never-completed-sentence = Never completed.
territories-never-assigned = Never assigned
territories-still-assigned = Still assigned
territories-last-completed = Last completed { $date }
territories-last-completed-sentence = Last completed { $date }.
territories-last-completed-ago = Last completed { $date } · { $duration } ago
territories-since = Since { $date }
territories-since-date = since { $date }
territories-person-since = { $name } · since { $date }
territories-held-since = { $name } since { $date }
territories-person-late = { $name } · late
territories-late-for = Late · { $duration }
territories-dnc-count = { $count } do not call
territories-late-rule = Assigned for more than { $days } days (about { $months }).
territories-late-count = { $count ->
    [one] { $count } territory is late
   *[other] { $count } territories are late
}
territories-late-shown-first = { $rule } They are shown first.
territories-assignment-labels-help = For example when it was given for a campaign.
territories-choose-publisher = Choose a publisher
territories-person-has = { $name } · has { $count }
territories-open-territory = Open the territory
territories-assigned-on = Assigned on
territories-completed-on = Completed on
territories-link = Link
territories-none-yet = None yet.

## Durations and months

territories-months = { $count ->
    [one] { $months } month
   *[other] { $months } months
}
territories-duration-years = { $count ->
    [one] { $years } year
   *[other] { $years } years
}

## Rules and errors (theo-core)

territories-error-title-required = Give the territory a title or number.
territories-error-title-taken = There is already a territory "{ $title }".
territories-error-link = The link starts with https://
territories-error-dnc-address = Every do-not-call needs an address.
territories-error-dnc-date = A date is not valid.
territories-error-tag-name = Give it a name.
territories-error-tag-taken = "{ $name }" already exists.
territories-error-territory-gone = This territory does not exist any more.
territories-error-not-publisher = Choose a publisher. Bible students and visitors cannot get a territory.
territories-error-assigned-date = The date it was assigned is not valid.
territories-error-assigned-future = The date it was assigned is in the future.
territories-error-completed-date = The date it was completed is not valid.
territories-error-completed-before = It cannot be completed before it was assigned.
territories-error-completed-future = The date it was completed is in the future.
territories-error-already-assigned = The territory is already assigned. Take it back first.
territories-error-overlap = It overlaps with another assignment of this territory in the registry.
territories-error-assignment-gone = This assignment does not exist any more.
territories-error-import-empty = The file has no areas, lines or points.
territories-error-import-geojson = The file is not valid GeoJSON.

## Map providers

territories-provider-esri = Esri satellite
territories-provider-osm-description = The standard map, with house numbers when you zoom in.
territories-provider-topo-description = Contour lines and paths, for rural territories. Up to zoom 17.
territories-provider-esri-description = Aerial photos: buildings and gardens, no street names.

## Assignment labels of a new congregation

territories-default-label-memorial = Memorial campaign
territories-default-label-convention = Regional convention campaign
territories-default-label-special = Special campaign

## Territory card (PDF)

territories-card-no-images = Map images were not available: the boundary only.
territories-card-dnc = DO NOT CALL ({ $count })
territories-card-more = +{ $count } more in the app
territories-card-printed = Printed { $date }

## Territories page

territories-only-servant-title = Only for the territory servant and helpers
territories-only-servant-description = Your own territories are in the My territories widget on the home page. Ask an administrator if you need access.
territories-export = Export
territories-export-cards = Territory cards
territories-export-cards-description = PDF, one page per territory shown, with its map
territories-export-registry-pdf = Registry as PDF
territories-export-registry-pdf-description = Who had each territory, newest first
territories-export-registry-docx = Registry as Word
territories-export-registry-docx-description = The same, to edit
territories-export-registry-csv = Registry as CSV
territories-export-registry-csv-description = For spreadsheets
territories-add = Add territory
territories-page-subtitle = { $congregation } · Who has which territory, the maps and the registry
territories-tab-statistics = Statistics
territories-part-assigned = Assigned ({ $count })
territories-part-assigned-late = Assigned ({ $count } · { $late } late)
territories-part-available = Available ({ $count })
territories-registry = Registry
territories-empty-title = No territories yet
territories-empty-writer = Add the first territory: a title, its area on the map and the do-not-call addresses.
territories-empty-reader = They appear here when the territory servant adds them.
territories-search = Search title, address, publisher…
territories-count = { $total ->
    [one] { $shown } of { $total } territory
   *[other] { $shown } of { $total } territories
}
territories-nothing-to-print = There are no territories to print.
territories-preparing-cards = { $count ->
    [one] Preparing the card…
   *[other] Preparing { $count } cards…
}
territories-registry-title = Territory assignment record
territories-registry-export-title = { $congregation } · Territory assignment record
territories-registry-export-subtitle = Newest first per territory · { $date }
territories-column-assigned = Assigned
territories-column-completed = Completed
territories-column-days = Days

## Assignments

territories-all-assigned-title = Every territory is assigned
territories-all-assigned-description = Territories that come back appear here.
territories-available-order = Longest since it was last completed first.
territories-none-assigned-title = No territory is assigned
territories-none-assigned-description = Assign one from Available.
territories-registry-help = One column per territory, newest first. Blue: assigned now. Red: late.
territories-add-past-assignment = Add a past assignment
territories-view-list = List
territories-view-map = Map
territories-no-match-title = No territory matches
territories-no-match-description = Change the search or the filters.
territories-map-legend = Green: available. Blue: assigned. Red: late. Tap a territory to open it.
territories-no-area = No area on the map
territories-choose-publisher-error = Choose a publisher.
territories-assigned-toast = Territory assigned.
territories-assign-title = Assign territory { $title }
territories-assign = Assign
territories-dnc-remind = Remind the publisher: they are on the territory page and the card.
territories-completed-toast = Territory completed. It is available again.
territories-has-it-since = { $name } has it since { $date } ({ $duration }).
territories-completed = Completed
territories-completed-help = When the publisher gave it back worked. Then it is available again.
territories-correct-assignment = Correct this assignment
territories-choose-territory = Choose a territory
territories-choose-both = Choose the territory and the publisher.
territories-registry-saved = Registry saved.
territories-correct-title = Correct the assignment
territories-assignment-dialog-description = For mistakes, or to copy the paper registry into the app.
territories-completed-empty-help = Empty: still assigned.
territories-delete-line-title = Delete this line of the registry?
territories-delete-line-message = Only when it was a mistake. If the territory came back, mark it as completed instead.
territories-line-deleted = Line deleted.

## Statistics ($period: last12, last24 or all)

territories-stats-last-12 = Last 12 months
territories-stats-last-24 = Last 24 months
territories-stats-assigned-available = { $assigned } assigned · { $available } available
territories-stats-over-days = over { $days } days
territories-stats-average = Average time assigned
territories-stats-completed-in-period = { $period ->
    [last12] { $count } completed in the last 12 months
    [last24] { $count } completed in the last 24 months
   *[all] { $count } completed since the start
}
territories-stats-covered = Covered
territories-stats-covered-in-period = { $period ->
    [last12] { $covered } of { $total } completed in the last 12 months
    [last24] { $covered } of { $total } completed in the last 24 months
   *[all] { $covered } of { $total } completed since the start
}
territories-stats-per-category = Territories per category
territories-stats-no-categories = No categories yet. Add them in Settings.
territories-stats-per-label = Territories per label
territories-stats-no-labels = No labels yet. Add them in Settings.
territories-stats-not-worked = Not worked for the longest time
territories-stats-per-assignment-label = Assignments per label
territories-stats-no-assignment-labels = No assignment labels. Add them in Settings.
territories-stats-given-out = { $period ->
    [last12] Territories given out in the last 12 months, by label.
    [last24] Territories given out in the last 24 months, by label.
   *[all] Territories given out since the start, by label.
}
territories-stats-per-publisher = Per publisher
territories-stats-nobody = { $period ->
    [last12] Nobody had a territory in the last 12 months.
    [last24] Nobody had a territory in the last 24 months.
   *[all] Nobody had a territory since the start.
}
territories-stats-per-publisher-help = { $period ->
    [last12] Completed in the last 12 months, and how many they have now.
    [last24] Completed in the last 24 months, and how many they have now.
   *[all] Completed since the start, and how many they have now.
}
territories-stats-done = { $count } completed
territories-stats-has-now = has { $count } now

## One territory

territories-not-available-title = This territory is not available
territories-not-available-description = It was deleted, or it is not assigned to you.
territories-directions = Directions
territories-card-pdf = Card (PDF)
territories-dnc-title = Do not call ({ $count })
territories-no-map-title = No map yet
territories-no-map-writer = Edit the territory to draw its area.
territories-no-map-reader = The territory servant has not drawn it yet.
territories-view-saved = This is now the default view of the map.
territories-no-description = No description.
territories-markers = Markers: { $list }
territories-completed-ellipsis = Completed…
territories-available-sentence = Available.
territories-assign-ellipsis = Assign…

## Editor

territories-only-servant-edit-title = Only the territory servant can change territories
territories-ask-write-access = Ask an administrator for write access to Territories.
territories-not-found-page = Territory not found
territories-not-found-title = This territory does not exist
territories-not-found-description = It may have been deleted.
territories-saved = Territory saved.
territories-added = Territory added.
territories-shape-counts = { $areas ->
    [one] { $areas } area
   *[other] { $areas } areas
} · { $lines ->
    [one] { $lines } line
   *[other] { $lines } lines
} · { $markers ->
    [one] { $markers } marker
   *[other] { $markers } markers
}
territories-edit-title = Edit territory { $title }
territories-new-title = New territory
territories-editor-subtitle = The title, the area on the map, and what publishers must know
territories-title-field = Title or number
territories-title-help = Unique in the congregation, for example 12 or Old town 3.
territories-title-placeholder = For example: 12
territories-no-labels = No labels yet.
territories-description-placeholder = For example: best on Saturday mornings; park at the school.
territories-link-help = Optional, for example the territory in another app.
territories-map = Map
territories-draw-help = Draw the area with the area tool (several areas are fine), lines for limits like "only this side of the street", and markers for useful points. Other territories show in grey.
territories-default-view-set = Default view set. It is saved with the territory.
territories-default-view-chosen = Default view: chosen
territories-default-view-fit = Default view: fits the shapes
territories-fit-shapes = Fit the shapes
territories-import = Import GeoJSON or KML
territories-imported = { $count ->
    [one] { $count } shape added from the file.
   *[other] { $count } shapes added from the file.
}
territories-do-not-call = Do not call
territories-dnc-help = Addresses publishers must not call on. They show in red on the territory and on the card.
territories-address-placeholder = Street, number, flat
territories-dnc-since = Since
territories-remove-address = Remove this address
territories-add-address = Add an address
territories-delete-title = Delete this territory?
territories-delete-message = Its map and its lines in the registry are deleted too.
territories-deleted = Territory deleted.

## Categories and labels

territories-tags-categories-title = Categories of territories
territories-tags-labels-title = Labels of territories
territories-tags-assignment-title = Labels of assignments
territories-territories-count = { $count ->
    [one] { $count } territory
   *[other] { $count } territories
}
territories-assignments-count = { $count ->
    [one] { $count } assignment
   *[other] { $count } assignments
}
territories-tags-category-description = A territory has one category, for example Business or Rural.
territories-tags-label-description = A territory can have several labels, for example Has an elevator or Difficult access.
territories-tags-assignment-description = Put them on an assignment, for example when a territory is given for the Memorial campaign.
territories-tag-new-category = New category
territories-tag-new-label = New label
territories-tag-change-category = Change the category
territories-tag-change-label = Change the label
territories-tag-placeholder-category = For example: Business
territories-tag-placeholder-label = For example: Has an elevator
territories-tag-placeholder-assignment = For example: Memorial campaign
territories-colour = Colour
territories-save = Save
territories-add-tag = Add
territories-tag-delete-category = Delete this category?
territories-tag-delete-label = Delete this label?
territories-tag-delete-assignment-message = It is taken off every assignment that has it.
territories-tag-delete-territory-message = It is taken off every territory that has it.

## Settings

territories-settings-only-servant = Only the territory servant can change the settings
territories-settings-subtitle = Territories: when a territory is late, the map, categories and labels
territories-settings-late-card = Late territories
territories-settings-late-after = Late after (days)
territories-settings-late-help = A territory assigned for longer than { $days } days (about { $months }) shows as late. Usually { $usual } days ({ $usual_months }).
territories-settings-show-images = Show map images
territories-settings-show-images-off = Off: the areas are drawn on a plain background.
territories-settings-provider = Map provider
territories-settings-provider-help = Which map works best where you live. You can change it any time.
territories-settings-preview = Preview and starting point
territories-settings-preview-help = New territories open here. Move the map and press the target button to use this view.
territories-settings-home-saved = Starting point saved.
territories-settings-privacy = Privacy: the map provider sees which area is viewed and from which internet address. It never gets the boundaries, names or addresses.
territories-settings-categories-text = One per territory. { $list }
territories-settings-manage-categories = Manage categories
territories-settings-labels-text = Several per territory. { $list }
territories-settings-manage-labels = Manage labels
territories-settings-assignment-labels = Assignment labels
territories-settings-assignment-labels-text = Put on an assignment, for example for a campaign. { $list }
territories-settings-manage-assignment-labels = Manage assignment labels
territories-settings-maps-title = Turn on map images?
territories-settings-maps-message = The images come from the map provider you choose. It sees which area is viewed and from which internet address, like any website. It never gets the boundaries, names or addresses: those stay encrypted on your devices.
territories-settings-maps-on = Map images are on.

## Home widgets

territories-widget-not-linked = Your territories appear here when your account is linked to your person in Users.
territories-widget-none = You have no territory now.
territories-widget-more = and { $count } more: make the widget taller to see them.
territories-widget-late = { $count ->
    [0] none late
   *[other] { $count } late
}

## Custom tasks

territories-tasks-title = Custom tasks
territories-tasks-subtitle = { $congregation } · Any other task, and who does it
territories-tasks-add = Add task
territories-tasks-search = Search by task or person
territories-tasks-count = { $total ->
    [one] { $shown } of { $total } task
   *[other] { $shown } of { $total } tasks
}
territories-tasks-empty-title = No custom tasks yet
territories-tasks-no-match = No tasks match
territories-tasks-empty-description = For example the literature desk, accounts or the garden.
territories-tasks-saved = Task saved.
territories-tasks-dialog-title = Custom task
territories-tasks-dialog-description = A task with no page of its own, and the people who do it.
territories-tasks-name-placeholder = For example: Literature desk
territories-tasks-who = Who does it
territories-tasks-chosen = { $count } chosen.
territories-tasks-delete-title = Delete this task?
territories-tasks-delete-message = The task and its list of people are removed.
territories-tasks-deleted = Task deleted.
territories-tasks-error-name = Enter a name for the task.
territories-tasks-error-taken = There is already a task with this name.
territories-tasks-scheduled = On set days
territories-tasks-scheduled-help = Choose its days and hours, and whether it comes back. Off: whenever needed.
territories-tasks-start-time = From
territories-tasks-end-time = To
territories-tasks-hours-help = Optional: both hours, or none.
territories-tasks-repeat = Repeats
territories-tasks-repeat-never = Does not repeat
territories-tasks-repeat-weekly = Every week
territories-tasks-repeat-every-two-weeks = Every 2 weeks
territories-tasks-repeat-monthly = Every month
territories-tasks-repeat-yearly = Every year
territories-tasks-until = Until
territories-tasks-until-help = Empty: with no end.
territories-tasks-over = Over
territories-tasks-error-first-day = Choose the first day.
territories-tasks-error-last-day = The last day cannot be before the first.
territories-tasks-error-hours = Enter both hours (the end after the start), or neither.
territories-tasks-error-until = The end of the repeats cannot be before the first day.

territories-export-geojson = Map (GeoJSON)
territories-export-geojson-description = The territories' areas, lines and markers, for QGIS, uMap or other map apps.
territories-export-kml = Map (KML)
territories-export-kml-description = The territories' areas, lines and markers, for Google Earth, Google My Maps or OsmAnd.

# Departments (duties, cleaning, maintenance)
territories-has-none = No territory now
territories-has-count = { $count ->
    [one] Has 1 territory
   *[other] Has { $count } territories
}
territories-group-without = Without a territory
territories-group-with = Already has territories
territories-no-publisher-match = Nobody matches the search or filters.
territories-widget-no-permission = Ask an administrator for See their own territories (Permissions).
territories-my-subtitle = The territories you have now. Open one to see its map and the do-not-call addresses.
territories-my-none-help = When the territory servant gives you a territory, it appears here.
