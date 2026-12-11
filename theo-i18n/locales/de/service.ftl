# service: deutsche Texte. Die Ids beginnen mit "service-".
# Treffpunkte für den Predigtdienst (M-15), öffentliches Zeugnisgeben (M-08) und Dienste (M-05).

## Gemeinsam für Treffpunkte und öffentliches Zeugnisgeben

# "Donnerstag, 3. Dezember"
service-day-title = { $weekday }, { $day }. { $month }
service-status-not-sent = Nicht gesendet
service-status-changed = Geändert · nicht gesendet
service-status-removed = Entfernt · nicht gesendet
service-presets = Vorlagen
service-preset = Vorlage
service-add-preset = Vorlage hinzufügen
service-preset-on = Aktiv
service-preset-saved = Vorlage gespeichert.
service-preset-deleted = Vorlage gelöscht.
service-delete-preset-title = Diese Vorlage löschen?
service-presets-locked = Nur Planer können die Vorlagen ändern
service-no-presets-title = Noch keine Vorlagen
service-no-presets-yet = Noch keine Vorlagen.
service-off-not-filled = Aus: wird nicht verwendet
service-fill-month = Monat füllen
service-fill = Füllen
service-fill-and-assign = Füllen und zuteilen
service-clear-month = Monat leeren
service-send = Senden
service-send-count = Senden ({ $count })
service-send-title = { $month } senden?
service-clear-title = { $month } leeren?
service-month-cleared = Der Monat ist geleert.
service-changes-sent = { $count ->
    [one] 1 Änderung gesendet.
   *[other] { $count } Änderungen gesendet.
}
service-days-skipped = { $count ->
    [one] 1 Tag übersprungen: Die Versammlung ist unterwegs.
   *[other] { $count } Tage übersprungen: Die Versammlung ist unterwegs.
}
service-view-list = Liste
service-view-calendar = Kalender
service-view-statistics = Statistik
service-last-months = Letzte { $count } Monate
service-nothing-planned = Nichts geplant für { $month }
service-appear-when-sent = Sie erscheinen hier, sobald sie gesendet sind.
service-not-sent-help = Noch nicht gesendet: Nur Planer sehen es.
service-changed-title = Geändert, noch nicht gesendet
service-removed-title = Entfernt, noch nicht gesendet
service-keep-it = Behalten
service-delete-sent-message = Es wurde gesendet: Alle sehen es, bis du den Monat sendest.
service-delete-unsent-message = Es wurde nicht gesendet, also hat es sonst niemand gesehen.
service-place = Ort
service-place-default = Königreichssaal
service-place-example-hall = Zum Beispiel: Königreichssaal
service-place-example-square = Zum Beispiel: Marktplatz
service-start = Beginn
service-end = Ende
service-other-baptised = Andere getaufte Verkündiger
service-warning-away = Diese Person ist an dem Tag abwesend.
service-warning-not-at-this-time = Diese Person ist zu dieser Zeit nicht verfügbar.
service-nobody-has-privilege = Noch niemand hat diese Aufgabe.
service-availability-per-preset = Verfügbarkeit pro Vorlage
service-fewest-first = Die mit den wenigsten Verfügbaren zuerst: Sie sind am schwersten zu besetzen.
service-available-of-total = { $count } von { $total } verfügbar
service-highlights = Auffälliges
service-fewest-available = Am wenigsten verfügbar: { $preset }
service-most-available = Am meisten verfügbar: { $preset }
service-stat-with-privilege = mit der Aufgabe
service-stat-on-average = im Durchschnitt

# Wer für einen Treffpunkt oder eine Schicht passt
service-fit-available = Verfügbar
service-fit-not-at-this-time = Zu dieser Zeit nicht verfügbar
service-fit-already-conducts = Leitet an dem Tag schon
service-fit-already-has-shift = Hat an dem Tag schon eine Schicht
service-fit-away = Abwesend
service-fit-not-supervisor = Kein Schichtleiter
service-fit-other-gender = Anderes Geschlecht
service-fit-no-privilege = Ohne die Aufgabe

# Formularfehler
service-error-choose-day = Wähle einen Tag.
service-error-time = Gib die Uhrzeit ein, zum Beispiel 10:00.
service-error-place = Gib den Ort ein.
service-error-date = Gib das Datum ein.
service-error-preset-exists = Für diesen Tag, diese Uhrzeit und diesen Ort gibt es schon eine Vorlage.
service-error-choose-from-list = Wähle jemanden aus der Liste.
service-error-start = Gib den Beginn ein, zum Beispiel 09:00.
service-error-end = Gib das Ende ein, zum Beispiel 11:00.
service-error-end-after-start = Das Ende muss nach dem Beginn liegen.
service-error-shift-needs-someone = Eine Schicht braucht mindestens eine Person.
service-error-add-person = Füge mindestens eine Person hinzu.
service-error-person-twice = Jemand hat zwei Plätze in dieser Schicht.

## Treffpunkte für den Predigtdienst

service-meetings-title = Treffpunkte für den Predigtdienst
service-meetings-subtitle = { $congregation } · Wo und wann man sich zum Predigtdienst trifft, und wer leitet
service-meetings-intro = Die Treffpunkte für den Predigtdienst im { $month }. Änderungen erscheinen hier, sobald sie gesendet sind.
# "Jeden Montag um 10:00"
service-preset-label = Jeden { $weekday } um { $time }
service-conductor = Leiter
service-no-conductor = Kein Leiter
service-no-conductor-lower = kein Leiter
service-no-conductor-yet = Noch kein Leiter
service-meetings-add = Treffpunkt hinzufügen
service-meetings-add-presets-first = Füge zuerst die wöchentlichen Treffpunkte hinzu (Vorlagen).
service-meetings-filled-none = Der Monat hat schon alle Treffpunkte der Vorlagen.
service-meetings-added = { $count ->
    [one] 1 Treffpunkt hinzugefügt.
   *[other] { $count } Treffpunkte hinzugefügt.
}
service-meetings-with-conductor = { $count ->
    [one] 1 mit Leiter.
   *[other] { $count } mit Leiter.
}
service-meetings-without-conductor = { $count ->
    [one] 1 ohne Leiter: Niemand ist verfügbar.
   *[other] { $count } ohne Leiter: Niemand ist verfügbar.
}
service-conductors-assigned = { $count ->
    [one] 1 Leiter zugeteilt.
   *[other] { $count } Leiter zugeteilt.
}
service-meetings-left-without = { $count ->
    [one] 1 Treffpunkt ohne Leiter: Niemand ist verfügbar.
   *[other] { $count } Treffpunkte ohne Leiter: Niemand ist verfügbar.
}
service-meetings-all-have-conductor = Jeder Treffpunkt hat schon einen Leiter.
service-meetings-export-empty = In diesem Monat gibt es keine Treffpunkte zum Exportieren.
service-meetings-export-csv = Die Treffpunkte des Monats, für Tabellen
service-meetings-fill-help = Jede Vorlage an ihren Tagen, ohne Leiter
service-meetings-fill-assign-help = Jede Vorlage, und ein Leiter für jeden Treffpunkt
service-meetings-assign = Die leeren zuteilen
service-meetings-assign-help = Ein Leiter für Treffpunkte ohne Leiter
service-meetings-clear-help = Alle Treffpunkte des Monats löschen
service-meetings-send-new = { $count } neu
service-meetings-send-changed = { $count } geändert
service-meetings-send-removed = { $count } entfernt
service-meetings-send-message = { $changes }. Alle, die die Treffpunkte für den Predigtdienst sehen können, sehen sie so, wie sie jetzt sind.
service-meetings-clear-message = Alle Treffpunkte des Monats werden gelöscht. Gesendete bleiben für alle sichtbar, bis du wieder sendest.
service-meetings-nothing-help = Füge mit „Monat füllen“ die wöchentlichen Treffpunkte hinzu oder mit „Treffpunkt hinzufügen“ einen einzelnen.
service-meetings-nothing-help-no-presets = Füge die wöchentlichen Treffpunkte unter Vorlagen hinzu und nutze dann „Monat füllen“.
service-meetings-unsent = { $count ->
    [one] 1 Änderung ist noch nicht gesendet: Nur Planer sehen sie. Sende, wenn der Monat fertig ist.
   *[other] { $count } Änderungen sind noch nicht gesendet: Nur Planer sehen sie. Sende, wenn der Monat fertig ist.
}
service-meetings-no-conductor-count = { $count ->
    [one] 1 Treffpunkt hat keinen Leiter.
   *[other] { $count } Treffpunkte haben keinen Leiter.
}
service-meetings-all-sent = { $count ->
    [one] Alles ist gesendet: Alle sehen diesen Treffpunkt.
   *[other] Alles ist gesendet: Alle sehen diese { $count } Treffpunkte.
}
service-meetings-empty-title = Keine Treffpunkte für den Predigtdienst in diesem Monat
service-meetings-empty-planner = Fülle den Monat aus den Vorlagen oder füge einen Treffpunkt hinzu.
service-meetings-calendar-legend = Blau: gesendet. Gelb: noch nicht gesendet. Rot: kein Leiter.
service-meetings-calendar-empty = Keine Treffpunkte für den Predigtdienst in diesem Monat.
service-meetings-presets-locked-help = Bitte einen Administrator um Schreibzugriff auf Treffpunkte für den Predigtdienst.
service-meetings-presets-subtitle = { $congregation } · Treffpunkte für den Predigtdienst: die wöchentlichen Treffpunkte und wer sie leiten kann
service-stat-meetings = Treffpunkte
service-stat-sent-meetings = gesendete Treffpunkte
service-stat-with-conductor = Mit Leiter
service-stat-conducted = Haben geleitet
service-meetings-per-conductor = Treffpunkte pro Leiter
service-meetings-count = { $count ->
    [one] 1 Treffpunkt
   *[other] { $count } Treffpunkte
}
service-most-meetings = Die meisten Treffpunkte: { $name }
service-meetings-in-last-months = { $count ->
    [one] 1 Treffpunkt in den letzten { $months } Monaten
   *[other] { $count } Treffpunkte in den letzten { $months } Monaten
}
service-without-conductor-count = { $count } ohne Leiter
service-sent-nobody-conducted = Gesendete Treffpunkte, die niemand geleitet hat
service-without-meeting-count = { $count } ohne Treffpunkt
service-meetings-presets-intro = Die üblichen Treffpunkte einer Woche. „Monat füllen“ fügt sie an jedem passenden Tag hinzu und teilt nur Personen zu, die diesen Treffpunkt leiten können.
service-meetings-nobody-can-conduct = Noch niemand kann leiten
service-meetings-give-privilege = Gib die Aufgabe „Treffpunkt für den Predigtdienst“ unter Benutzer › Aufgaben.
service-meetings-presets-example = Zum Beispiel: jeden Montag um 10:00 im Königreichssaal.
service-can-conduct-count = { $count } von { $total } können leiten
service-meetings-preset-title = Wöchentlicher Treffpunkt
service-meetings-preset-description = Ein Treffpunkt für den Predigtdienst, der jede Woche stattfindet.
service-meetings-preset-off-help = Aus: „Monat füllen“ überspringt ihn, zum Beispiel für ein paar Wochen. Schon erstellte Treffpunkte bleiben. Schalte ihn wieder ein, wenn er wieder stattfindet.
service-who-can-conduct = Wer ihn leiten kann
service-who-can-conduct-help = { $count } von { $total } mit der Aufgabe. Hake an, wer zu dieser Zeit verfügbar ist: Nur sie werden zugeteilt.
service-meetings-nobody-has-privilege = Noch niemand hat die Aufgabe „Treffpunkt für den Predigtdienst“.
service-meetings-delete-preset-message = Schon daraus erstellte Treffpunkte bleiben. „Monat füllen“ fügt ihn nicht mehr hinzu.
service-meetings-preset-none = Keine: ein einmaliger Treffpunkt
service-meetings-warning-no-privilege = Diese Person hat die Aufgabe „Treffpunkt für den Predigtdienst“ nicht.
service-meetings-warning-busy = Diese Person leitet an dem Tag schon einen anderen Treffpunkt.
service-meetings-saved = Treffpunkt gespeichert. Sende ihn, wenn der Monat fertig ist.
service-meetings-added-one = Treffpunkt hinzugefügt. Sende ihn, wenn der Monat fertig ist.
service-meetings-dialog-description = Wann und wo, und wer leitet.
service-meetings-still-sees-sent = Alle sehen noch die gesendete Version: { $version }.
service-meetings-removed-help = Alle sehen diesen Treffpunkt noch, bis du den Monat sendest.
service-meetings-kept = Der Treffpunkt bleibt.
service-meetings-delete-title = Diesen Treffpunkt löschen?
service-meetings-deleted = Treffpunkt gelöscht.

## Öffentliches Zeugnisgeben

service-witnessing-subtitle = { $congregation } · Schichten an Trolleys und Ständen, und wer dabei ist
service-witnessing-intro = Die Schichten für öffentliches Zeugnisgeben im { $month }. Änderungen erscheinen hier, sobald sie gesendet sind.
# "Jeden Montag 09:00–11:00"
service-shift-preset-label = Jeden { $weekday } { $start }–{ $end }
service-role-supervisor = Schichtleiter
service-role-supervisor-short = Leiter
service-role-supervisors = Schichtleiter
service-role-supervisors-short = Leiter
service-role-brothers = Brüder
service-role-sisters = Schwestern
service-role-anyone = Brüder oder Schwestern
service-role-anyone-short = Beliebig
service-needs-supervisors = { $count ->
    [one] 1 Schichtleiter
   *[other] { $count } Schichtleiter
}
service-needs-brothers = { $count ->
    [one] 1 Bruder
   *[other] { $count } Brüder
}
service-needs-sisters = { $count ->
    [one] 1 Schwester
   *[other] { $count } Schwestern
}
service-needs-anyone = { $count ->
    [one] 1 Bruder oder Schwester
   *[other] { $count } Brüder oder Schwestern
}
service-choose-supervisor = Schichtleiter wählen
service-choose-brother = Bruder wählen
service-choose-sister = Schwester wählen
service-choose-publisher = Verkündiger wählen
service-nobody-yet = Noch niemand
service-people-filled = { $count } von { $total } Personen
service-no-supervisor = Kein Schichtleiter
service-shifts-add = Schicht hinzufügen
service-shifts-add-presets-first = Füge zuerst die wöchentlichen Schichten hinzu (Zeitpläne) oder schalte einen ein.
service-shifts-filled-none = Der Monat hat schon alle Schichten der Zeitpläne.
service-shifts-added = { $count ->
    [one] 1 Schicht hinzugefügt.
   *[other] { $count } Schichten hinzugefügt.
}
service-places-filled = { $count ->
    [one] 1 Platz besetzt.
   *[other] { $count } Plätze besetzt.
}
service-places-empty = { $count ->
    [one] 1 Platz leer: Niemand passt.
   *[other] { $count } Plätze leer: Niemand passt.
}
service-places-still-empty = { $count ->
    [one] 1 noch leer: Niemand passt.
   *[other] { $count } noch leer: Niemand passt.
}
service-every-place-filled = Jeder Platz ist schon besetzt.
service-shifts-export-empty = In diesem Monat gibt es keine Schichten zum Exportieren.
service-shifts-export-csv = Die Schichten des Monats, für Tabellen
service-shifts-fill-help = Jeder Zeitplan an seinen Tagen, ohne Personen
service-shifts-fill-assign-help = Jeder Zeitplan, und Personen für jeden Platz
service-shifts-assign = Leere Plätze besetzen
service-shifts-assign-help = Personen für Plätze, die niemand hat
service-shifts-clear-help = Alle Schichten des Monats löschen
service-shifts-send-new = { $count } neu
service-shifts-send-changed = { $count } geändert
service-shifts-send-removed = { $count } entfernt
service-shifts-send-message = { $changes }. Alle, die das öffentliche Zeugnisgeben sehen können, sehen die Schichten so, wie sie jetzt sind, und die Betroffenen bekommen eine Nachricht.
service-shifts-clear-message = Alle Schichten des Monats werden gelöscht. Gesendete bleiben für alle sichtbar, bis du wieder sendest.
service-shifts-nothing-help = Füge mit „Monat füllen“ die wöchentlichen Schichten aus den Zeitplänen hinzu oder mit „Schicht hinzufügen“ eine einzelne.
service-shifts-unsent = { $count ->
    [one] 1 Änderung ist noch nicht gesendet: Nur Planer sehen sie.
   *[other] { $count } Änderungen sind noch nicht gesendet: Nur Planer sehen sie.
}
service-places-without-anyone = { $count ->
    [one] 1 Platz ist unbesetzt.
   *[other] { $count } Plätze sind unbesetzt.
}
service-shifts-without-supervisor = { $count ->
    [one] 1 Schicht hat keinen Schichtleiter.
   *[other] { $count } Schichten haben keinen Schichtleiter.
}
service-shifts-all-done = Alles ist gesendet und jeder Platz besetzt.
service-shifts-empty-title = Keine Schichten in diesem Monat
service-shifts-empty-planner = Fülle den Monat aus den Zeitplänen oder füge eine Schicht hinzu.
service-shifts-calendar-legend = Blau: gesendet und voll. Gelb: noch nicht gesendet oder Plätze leer. Rot: noch niemand.
service-shifts-calendar-empty = Keine Schichten in diesem Monat.
service-people-per-shift = Personen pro Schicht
service-shifts-presets-locked-help = Bitte einen Administrator um Schreibzugriff auf öffentliches Zeugnisgeben.
service-shifts-presets-subtitle = { $congregation } · Öffentliches Zeugnisgeben: die wöchentlichen Schichten und die Schichtleiter
service-shifts-presets-intro = Die üblichen Schichten einer Woche. „Monat füllen“ fügt sie an jedem passenden Tag hinzu und teilt nur Personen zu, die als verfügbar angehakt sind.
service-shifts-nobody-can-take-part = Noch niemand kann teilnehmen
service-shifts-give-privilege = Gib die Aufgabe „Öffentliches Zeugnisgeben“ unter Benutzer › Aufgaben.
service-supervisors-switch = Schichten haben einen Schichtleiter
service-supervisors-switch-help = Ein Bruder oder eine Schwester, der oder die für die Personen der Schicht verantwortlich ist. Jeder Zeitplan sagt, wie viele.
service-supervisors-count = { $count } von { $total } können Schichtleiter sein.
service-choose-who = Auswählen
service-shifts-presets-example = Zum Beispiel: jeden Dienstag 09:00–11:00 am Marktplatz, mit 1 Schichtleiter und 2 Verkündigern.
service-supervisors-dialog-description = Wer Schichtleiter sein kann. Nur Personen mit der Aufgabe „Öffentliches Zeugnisgeben“.
service-supervisors-saved = Schichtleiter gespeichert.
service-chosen-count = { $count } ausgewählt.
service-shifts-preset-title = Wöchentliche Schicht
service-shifts-preset-description = Eine Schicht für öffentliches Zeugnisgeben, die jede Woche stattfindet.
service-shifts-preset-off-help = Aus: „Monat füllen“ überspringt ihn, zum Beispiel für ein paar Wochen. Schon erstellte Schichten bleiben.
service-who-is-available = Wer verfügbar ist
service-who-is-available-help = { $count } von { $total } mit der Aufgabe. Hake an, wer zu dieser Zeit teilnehmen kann: Nur sie werden zugeteilt.
service-shifts-nobody-has-privilege = Noch niemand hat die Aufgabe „Öffentliches Zeugnisgeben“.
service-shifts-delete-preset-message = Schon daraus erstellte Schichten bleiben. „Monat füllen“ fügt ihn nicht mehr hinzu.
service-shifts-preset-none = Keiner: eine einmalige Schicht
service-place-empty = Leer
service-shifts-saved = Schicht gespeichert. Sende sie, wenn der Monat fertig ist.
service-shifts-added-one = Schicht hinzugefügt. Sende sie, wenn der Monat fertig ist.
service-shifts-dialog-title = Schicht für öffentliches Zeugnisgeben
service-shifts-dialog-description = Wann und wo, und wer dabei ist.
service-shifts-still-sees-sent = Alle sehen noch die gesendete Version, bis du den Monat sendest.
service-shifts-removed-help = Alle sehen diese Schicht noch, bis du den Monat sendest.
service-shifts-kept = Die Schicht bleibt.
service-who-takes-part = Wer dabei ist
service-who-takes-part-help = Tippe auf jemanden, um ihn zu ändern. × nimmt ihn heraus (ein leerer Platz verschwindet). Wie viele von jeder Art eine Schicht braucht, steht in ihrem Zeitplan.
service-add-person = Person hinzufügen
service-add-supervisor = Schichtleiter hinzufügen
service-no-shift-supervisor = Kein Schichtleiter
service-no-shift-supervisor-help = Schichtleiter sind eingeschaltet, aber niemand in dieser Schicht ist einer. Füge einen Schichtleiter hinzu oder speichere sie so.
service-shifts-delete-title = Diese Schicht löschen?
service-shifts-deleted = Schicht gelöscht.
service-nobody-leave-empty = Niemand (leer lassen)
service-stat-shifts = Schichten
service-stat-sent-shifts = gesendete Schichten
service-stat-places-filled = Besetzte Plätze
service-stat-took-part = Waren dabei
service-shifts-per-person = Schichten pro Person
service-as-supervisor-count = { $count } als Schichtleiter
service-shifts-count = { $count ->
    [one] 1 Schicht
   *[other] { $count } Schichten
}
service-not-enough-for-shift = { $place } · nicht genug für eine Schicht
service-most-shifts = Die meisten Schichten: { $name }
service-shifts-in-last-months = { $count ->
    [one] 1 Schicht in den letzten { $months } Monaten
   *[other] { $count } Schichten in den letzten { $months } Monaten
}
service-without-shift-count = { $count } ohne Schicht

## Dienste (Abteilungen)

service-department-audio-video = Audio, Video und Bühne
service-department-attendants = Ordner
service-department-microphones = Mikrofone
service-department-cleaning = Reinigung
service-department-maintenance = Instandhaltung
service-duty-audio = Audio
service-duty-video = Video
service-duty-stage = Bühne
service-duty-zoom-host = Zoom-Host
service-duty-zoom-attendant = Zoom-Ordner
service-duty-entrance = Eingang
service-duty-hall = Saal
service-duty-roving-microphones = Saalmikrofone
service-duty-numbered = { $name } { $number }
service-duty-removed = Entfernter Dienst
service-duties-notice-title = Dienste · { $meeting }
service-error-duty-name = Gib einen Namen für den Dienst ein.
service-error-duty-not-scheduled = Reinigung und Instandhaltung werden nicht pro Zusammenkunft geplant.
service-error-duty-name-taken = Diese Abteilung hat schon einen Dienst mit diesem Namen.
service-error-duty-slots = Ein Dienst hat 1 bis { $max } Personen pro Zusammenkunft.
service-error-duty-meeting = Wähle mindestens eine Zusammenkunft.
service-error-duty-gone = Diesen Dienst gibt es nicht mehr.
service-error-duty-fewer-places = Dieser Dienst hat weniger Plätze.
service-error-may-not-do-duty = { $name } darf diesen Dienst nicht übernehmen.
service-error-cleaning-weeks = Jede Gruppe reinigt mindestens eine Woche.
service-error-cleaning-start = Gib die erste Woche des Plans ein.
service-error-maintenance-title = Gib ein, was zu tun ist.
service-error-maintenance-due = Gib das Fälligkeitsdatum als Datum ein.
service-error-maintenance-every = Eine wiederkehrende Aufgabe wiederholt sich frühestens nach einem Tag.
service-duty-busy-other = { $meeting }: { $what }
service-duties-notice-title-department = { $meeting } · { $department }

# Departments (duties, cleaning, maintenance)
service-duties-subtitle = { $congregation } · beide Zusammenkünfte jeder Woche
service-duties-fill-help = Der beste freie Kandidat für jeden leeren Platz (zuerst wer in der Woche nichts anderes hat)
service-duties-send-message = Alle, die { $department } sehen können, sehen die Aufgaben so, wie sie jetzt sind, und nur Personen mit neuen, geänderten oder entfernten Aufgaben bekommen eine Mitteilung. Andere Abteilungen werden auf ihren eigenen Seiten gesendet.
service-duties-sent = { $count ->
    [one] 1 Zusammenkunft gesendet.
   *[other] { $count } Zusammenkünfte gesendet.
}
service-duties-count = { $count ->
    [one] 1 Aufgabe
   *[other] { $count } Aufgaben
}
service-week-of = Woche vom { $date }
service-no-duty-types = Noch keine Aufgaben
service-no-duty-types-help = Füge die Aufgaben dieser Abteilung unter Aufgabenarten (Einstellungen) hinzu.
service-no-duties-at-meeting = Keine Aufgaben dieser Abteilung in dieser Zusammenkunft.
service-place-number = Platz { $number }
service-duty-optional = Optional
service-duty-optional-help = Ein leerer Platz ist in Ordnung (zum Beispiel ein Zoom-Ordner, wenn niemand online zuschaut): Er zählt nicht als fehlend.
service-choose-duty-help = { $meeting } · { $day } · Zuerst wer in der Woche nichts anderes hat und am längsten ohne diese Aufgabe ist.
service-choose-nobody = Niemand darf diese Aufgabe übernehmen. Vergib das Vorrecht unter Benutzer › Vorrechte oder ändere unter Aufgabenarten, wer sie übernehmen darf.
service-group-busy-week = Hat in dieser Woche schon etwas
service-last-this-duty = Diese Aufgabe { $when }
service-never-this-duty = Hatte diese Aufgabe noch nie
service-last-duty = Letzte Aufgabe { $when }
service-never-duty = Hatte hier noch nie eine Aufgabe
service-duty-types = Aufgabenarten
service-duty-types-help = Was in den Zusammenkünften getan wird, von wie vielen Personen und wer es darf. Die Reihenfolge hier ist die auf der Seite.
service-duty-add = Aufgabe hinzufügen
service-duty-edit = Aufgabe ändern
service-duty-people = Personen pro Zusammenkunft
service-duty-people-help = 1 bis 10.
service-duty-who = Wer darf
service-duty-who-people = Ausgewählte Personen
service-duty-who-privilege = Vorrecht { $privilege }
service-duty-who-nobody = Niemand ausgewählt
service-duty-both-meetings = Beide Zusammenkünfte
service-duty-saved = Aufgabe gespeichert.
service-duty-deleted = Aufgabe gelöscht.
service-duty-delete-title = Diese Aufgabe löschen?
service-duty-delete-message = Ihre Plätze werden aus nicht gesendeten Zusammenkünften entfernt. Gesendete Zusammenkünfte behalten, was gesendet wurde.
service-stat-with-duty = Hatten eine Aufgabe
service-stat-who-may = von denen, die dürfen
service-stat-per-person = Aufgaben pro Person
service-stat-never = Hatten nie eine
service-stat-never-help = in diesem Zeitraum
service-stat-nobody = Noch niemand darf diese Aufgaben übernehmen.
service-stat-per-duty = Besetzte Plätze pro Aufgabe
service-stat-longest = Am längsten ohne Aufgabe
service-cleaning-subtitle = { $congregation } · wer reinigt und wann
service-cleaning-add = Plan hinzufügen
service-cleaning-edit = Plan ändern
service-cleaning-times = Termine
service-cleaning-schedules = Pläne
service-cleaning-none = Noch keine Reinigungspläne
service-cleaning-none-help = Sie erscheinen hier, wenn die Reinigung geplant ist.
service-cleaning-none-help-planner = Füge einen Plan hinzu: nach den Zusammenkünften, alle paar Wochen oder einmal im Monat, abwechselnd durch die Predigtdienstgruppen, durch ausgewählte Personen oder durch alle.
service-cleaning-no-times = Diesen Monat keine Reinigung.
service-cleaning-cancelled = Keine Reinigung
service-cleaning-changed = Geändert
service-cleaning-past = Vorbei
service-cleaning-away = { $count ->
    [one] 1 abwesend
   *[other] { $count } abwesend
}
service-cleaning-group-people = { $group } ({ $count })
service-cleaning-change-help = { $schedule } · Nur dieses Mal eine andere Gruppe oder andere Personen, oder keine Reinigung.
service-cleaning-change-saved = Dieser Termin ist geändert.
service-cleaning-group = Gruppe
service-cleaning-cancel-time = Diesmal keine Reinigung
service-cleaning-undo-change = Zurück zum Plan
service-cleaning-when = Wann
service-cleaning-who = Wer
service-cleaning-when-after = Nach den Zusammenkünften
service-cleaning-when-weeks = Alle paar Wochen
service-cleaning-when-monthly = Einmal im Monat
service-cleaning-after-both = Nach der Zusammenkunft unter der Woche und am Wochenende
service-cleaning-after-midweek = Nach der Zusammenkunft unter der Woche
service-cleaning-after-weekend = Nach der Wochenendzusammenkunft
service-cleaning-every-week = Jeden { $weekday }
service-cleaning-every-weeks = Alle { $count } Wochen am { $weekday }
service-cleaning-monthly = Am { $nth } { $weekday } jedes Monats
service-cleaning-nth-1 = ersten
service-cleaning-nth-2 = zweiten
service-cleaning-nth-3 = dritten
service-cleaning-nth-4 = vierten
service-cleaning-nth-last = letzten
service-cleaning-every-how-many = Alle wie viele Wochen
service-cleaning-weekday = Tag
service-cleaning-which = Welcher
service-cleaning-time-help = Optional.
service-cleaning-who-groups-short = Gruppen im Wechsel
service-cleaning-who-people-short = Ausgewählte Personen
service-cleaning-who-everyone-short = Alle
service-cleaning-who-groups = { $count ->
    [one] Die Gruppe { $names }
   *[other] { $count } Gruppen im Wechsel: { $names }
}
service-cleaning-who-people = { $count } Personen im Wechsel, { $per } auf einmal
service-cleaning-who-everyone = Jeder Verkündiger im Wechsel, { $per } auf einmal
service-cleaning-times-each = Male hintereinander pro Gruppe
service-cleaning-per-time = Personen pro Termin
service-cleaning-groups-help = Die Gruppen wechseln sich in der Reihenfolge ab, in der du sie auswählst.
service-cleaning-everyone-help = Jeder Verkündiger ist an der Reihe, alphabetisch; wer an dem Tag abwesend ist, wird übersprungen.
service-cleaning-dialog-help = Wann gereinigt wird und wer es tut. Wer abwesend ist, wird übersprungen.
service-cleaning-name-placeholder = Zum Beispiel: Nach den Zusammenkünften
service-cleaning-saved = Plan gespeichert.
service-cleaning-deleted = Plan gelöscht.
service-cleaning-delete-title = Diesen Plan löschen?
service-cleaning-delete-message = Seine Termine und deren Änderungen werden entfernt.
service-cleaning-error-name = Gib einen Namen für den Plan ein.
service-cleaning-error-name-taken = Es gibt schon einen Plan mit diesem Namen.
service-cleaning-error-start = Wähle den ersten Tag.
service-cleaning-error-until = Das Ende kann nicht vor dem ersten Tag liegen.
service-cleaning-error-time = Gib die Uhrzeit als HH:MM ein.
service-cleaning-error-meeting = Wähle mindestens eine Zusammenkunft.
service-cleaning-error-every = Wähle, wie oft.
service-cleaning-error-groups = Wähle mindestens eine Gruppe.
service-cleaning-error-people = Wähle mindestens eine Person.
service-cleaning-stat-times = Reinigungen
service-cleaning-stat-cancelled = { $count ->
    [one] 1 ohne Reinigung
   *[other] { $count } ohne Reinigung
}
service-cleaning-stat-people = Personen, die gereinigt haben
service-cleaning-stat-people-help = mindestens einmal
service-cleaning-stat-next = Nächste 30 Tage
service-cleaning-stat-next-help = geplante Reinigungen
service-cleaning-stat-per-group = Reinigungen pro Gruppe
service-cleaning-stat-no-groups = Keine Pläne mit Gruppen.
service-cleaning-stat-nobody = In diesem Zeitraum hat niemand gereinigt.
service-maintenance-subtitle = { $congregation } · { $open } offen, { $overdue } überfällig
service-maintenance-add = Aufgabe hinzufügen
service-maintenance-tags = Kategorien und Etiketten
service-maintenance-categories = Kategorien
service-maintenance-categories-help = Fasse die Aufgaben zusammen (zum Beispiel Elektrik, Gebäude, Sicherheit).
service-maintenance-labels-help = Markiere Aufgaben über Kategorien hinweg (zum Beispiel dringend, draußen).
service-maintenance-tab-open = Offen
service-maintenance-tab-done = Erledigt
service-maintenance-search = Aufgaben suchen
service-maintenance-none-open = Keine offenen Aufgaben
service-maintenance-none-done = Noch keine erledigten Aufgaben
service-maintenance-none-help = Aufgaben haben ein Datum, die Personen, die sich darum kümmern, und eine Kategorie. Sie berichten unter Meine Aufgaben.
service-maintenance-no-category = Ohne Kategorie
service-maintenance-done = Erledigt
service-maintenance-open = Offen
service-maintenance-overdue-since = Überfällig seit { $date }
service-maintenance-due-on = Fällig am { $date }
service-maintenance-nobody = Noch kümmert sich niemand darum
service-maintenance-reported-done = Erledigt
service-maintenance-reported-not-done = Nicht fertig
service-maintenance-dialog-help = Was zu tun ist, bis wann und wer sich darum kümmert. Sie bleibt offen, bis jemand sie als erledigt meldet.
service-maintenance-title-placeholder = Zum Beispiel: Feuerlöscher prüfen
service-maintenance-date = Datum
service-maintenance-every = Wiederholen alle (Tage)
service-maintenance-every-help = Leer: einmalig.
service-maintenance-category = Kategorie
service-maintenance-who = Wer kümmert sich darum
service-maintenance-who-help = Personen mit dem Vorrecht Instandhaltung. Wer am Datum abwesend ist, wird markiert.
service-maintenance-no-people = Noch niemand hat das Vorrecht Instandhaltung. Vergib es unter Benutzer › Vorrechte.
service-maintenance-reports = Berichte
service-maintenance-mark-done = Als erledigt markieren
service-maintenance-marked-done = Aufgabe als erledigt markiert.
service-maintenance-saved = Aufgabe gespeichert.
service-maintenance-deleted = Aufgabe gelöscht.
service-maintenance-delete-title = Diese Aufgabe löschen?
service-maintenance-delete-message = Ihre Berichte bleiben erhalten.
service-maintenance-tag-saved = Gespeichert.
service-maintenance-tasks-count = { $count ->
    [one] 1 Aufgabe
   *[other] { $count } Aufgaben
}
service-maintenance-error-gone = Diese Aufgabe gibt es nicht mehr.
service-maintenance-error-not-yours = Nur wer sich um eine Aufgabe kümmert, kann darüber berichten.
service-maintenance-error-date = Wähle ein gültiges Datum.
service-maintenance-error-note = Sag, was fehlt, damit die anderen wissen, warum sie noch offen ist.
service-maintenance-error-tag-name = Gib einen Namen ein.
service-maintenance-error-tag-taken = Dieser Name wird schon verwendet.
service-maintenance-stat-overdue = Überfällig
service-maintenance-stat-reports = Als erledigt gemeldet
service-maintenance-stat-by-category = Aufgaben pro Kategorie
service-maintenance-stat-category-detail = { $open } offen · { $overdue } überfällig · { $done } erledigt
service-maintenance-stat-done-per-month = Als erledigt gemeldet pro Monat
service-maintenance-stat-person-detail = { $done } erledigt · { $not_done } nicht fertig
service-export-title = { $what } exportieren
service-export-empty = In diesen Monaten gibt es nichts zu exportieren.
service-export-lines = { $count ->
    [one] 1 Zeile
   *[other] { $count } Zeilen
}
service-export-meeting = Zusammenkunft
service-export-duties-help = Jede Zusammenkunft der gewählten Monate, eine Zeile pro Zusammenkunft, mit wer welche Aufgabe hat.
service-export-cleaning-help = Jede Reinigung der gewählten Monate, mit wer reinigt.
service-export-maintenance-help = Jede Aufgabe mit Kategorie, Stand, Personen und letztem Bericht.
service-export-state = Stand
service-export-last-report = Letzter Bericht
service-cleaning-schedule = Plan
service-maintenance-error-future = Der Tag, an dem sie erledigt wurde, kann nicht in der Zukunft liegen.
service-maintenance-done-on = Erledigt am
service-maintenance-done-on-help = Der Tag, an dem sie erledigt wurde; das nächste Datum zählt ab diesem Tag.

service-maintenance-tag-delete-title = „{ $name }“ löschen?
service-maintenance-tag-delete-message = Aufgaben, die es verwenden, behalten ihre übrigen Angaben.
service-together-title = Zusammen einteilen
service-together-switch = Partner werden zusammen eingeteilt
service-together-switch-help = Beim Füllen eines Monats kommen Partner (zum Beispiel ein Ehepaar) in dieselbe Schicht, wenn beide können. Haben sie keine gemeinsame verfügbare Schicht, werden sie getrennt eingeteilt.
service-together-count = { $count ->
    [one] 1 Paar
   *[other] { $count } Paare
}
service-together-families = Familien verbinden
service-together-families-done = { $count ->
    [one] 1 neues Paar aus den Familien.
   *[other] { $count } neue Paare aus den Familien.
}
service-together-nobody = Kein Partner
service-together-with = Mit { $names }
service-together-dialog-help = Wähle jemanden, um festzulegen, mit wem er eingeteilt werden kann.
service-together-family = Familie
service-together-partners-of = Partner von { $name }
service-together-partners-help = Sie werden zusammen eingeteilt, wenn beide können. Familienmitglieder stehen oben.
service-together-saved = Partner gespeichert.
service-apart-title = Nicht zusammen einteilen
service-apart-help = Beim Füllen eines Monats kommen diese Personen nie in dieselbe Schicht. Wählst du sie von Hand, erscheint eine Warnung.
service-apart-count = { $count ->
    [one] 1 Paar
   *[other] { $count } Paare
}
service-apart-dialog-help = Wähle eine Person, um festzulegen, mit wem sie nie eingeteilt wird.
service-apart-from = Nicht mit { $names }
service-apart-of = { $name } trennen
service-apart-people-help = Sie kommen nie in dieselbe Schicht. Wer hier gewählt wird, ist kein Partner mehr.
service-apart-tag = Nicht zusammen
service-apart-warning = Personen, die nicht zusammen sein sollen
service-apart-warning-help = Diese Personen werden nicht zusammen eingeteilt: { $names }.
service-together-always-title = Immer zusammen
service-together-always-help = An: Wenn beide können, kommen beim Füllen eines Monats beide in die Schicht oder keiner. Aus: zusammen, wenn möglich.
service-together-always-with = Immer mit { $name }
service-together-suggested = Partner von jemandem in dieser Schicht
service-together-with-always = Mit { $names } · { $count } immer
service-shifts-schedules = Zeitpläne
service-shifts-schedule = Zeitplan
service-shifts-add-schedule = Zeitplan hinzufügen
service-shifts-schedule-on = Aktiv
service-shifts-schedule-saved = Zeitplan gespeichert.
service-shifts-schedule-deleted = Zeitplan gelöscht.
service-shifts-delete-schedule-title = Diesen Zeitplan löschen?
service-shifts-schedules-locked = Nur Planer können die Zeitpläne ändern
service-shifts-no-schedules-title = Noch keine Zeitpläne
service-shifts-no-schedules-yet = Noch keine Zeitpläne.
service-shifts-availability-per-schedule = Verfügbarkeit pro Zeitplan
service-filter-kept-apart = Von jemandem getrennt
service-filter-not-kept-apart = Von niemandem getrennt
service-filter-has-partners = Hat Partner
service-filter-no-partner = Kein Partner
service-filter-chosen = Ausgewählt
service-filter-chosen-yes = Ausgewählt
service-filter-chosen-no = Nicht ausgewählt
service-filter-supervisor = Schichtleiter
service-filter-supervisor-yes = Schichtleiter
service-filter-supervisor-no = Kein Schichtleiter
service-filter-nobody = Niemand passt zur Suche und zu den Filtern.
