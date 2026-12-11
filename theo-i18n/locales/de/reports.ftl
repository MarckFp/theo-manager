# reports: Deutsch (Anrede mit "du").
# Predigtdienstberichte, Ziele, Mein Predigtdienst, Widgets der Startseite, Meine Aufgaben.

## Report status and kind
reports-status-received = Erhalten
reports-status-not-yet = Noch nicht da
reports-status-missing = Fehlt
reports-status-late = Verspätet
reports-filter-status = Berichtsstatus
reports-kind-auxiliary-month = Hilfspionier in diesem Monat
reports-kind-pioneer = Pionier

## Validation (report form)
reports-error-enter-hours = Gib die Stunden ein.
reports-error-whole-hours = Gib ganze Stunden ein, zum Beispiel { $example }.
reports-error-month-max-hours = Ein Monat hat höchstens { $max } Stunden.
reports-error-choose-took-part = Wähle, ob er sich am Predigtdienst beteiligt hat.
reports-error-credit-max = Gutgeschriebene Stunden sind höchstens { $max } pro Monat.
reports-error-enter-studies = Gib die Zahl der Bibelstudien ein (0, wenn keine).
reports-error-whole-number = Gib eine ganze Zahl ein.
reports-error-notes-too-long = Notizen dürfen höchstens { $max } Zeichen haben.
reports-error-unknown-person = Unbekannte Person.
reports-error-future-month = Berichte gibt es nur für vergangene Monate.
reports-error-too-old = Berichte können nur für die letzten { $years } Jahre eingegeben oder geändert werden.

## Durations
reports-duration-h-min = { $hours } Std. { $minutes } Min.

## Counts and short texts
reports-studies-count = { $count ->
    [one] { $count } Studium
   *[other] { $count } Studien
}
reports-bible-studies-count = { $count ->
    [one] { $count } Bibelstudium
   *[other] { $count } Bibelstudien
}
reports-publishers-count = { $count ->
    [one] { $count } Verkündiger
   *[other] { $count } Verkündiger
}
reports-publishers-shown = { $total ->
    [one] { $shown } von { $total } Verkündiger
   *[other] { $shown } von { $total } Verkündigern
}
reports-missing-count = { $count } fehlen
reports-late-count = { $count } verspätet
reports-all-in = Alle da
reports-took-part = Beteiligt
reports-did-not-take-part = Nicht beteiligt
reports-took-part-in-ministry = Hat sich am Predigtdienst beteiligt
reports-credit = Gutschrift
reports-credit-hours = Gutgeschriebene Stunden
reports-hours-of-goal = { $hours } von { $goal } Std.
reports-hours-slash-goal = { $hours } / { $goal } Std.
reports-service-year-label = Dienstjahr { $year }
reports-auxiliary-pioneers = Hilfspioniere
reports-regular-pioneers = Allgemeine Pioniere
reports-special-pioneers = Sonderpioniere
reports-missionaries = Missionare

## Report summaries
reports-summary-hours-credit = { $total } Std. ({ $hours } + { $credit } gutgeschrieben) · { $studies }
reports-summary-hours = { $hours } Std. · { $studies }
reports-summary-took-part = Beteiligt · { $studies }
reports-summary-did-not-take-part = Nicht beteiligt · { $studies }
reports-report-text-hours = { $hours } Std., { $studies }
reports-report-text-hours-credit = { $hours } Std. + { $credit } gutgeschrieben, { $studies }
reports-report-text-took-part = Beteiligt, { $studies }

## Goals
reports-goal-infirm = Krank oder betagt: kein Stundenziel, gilt als erreicht
reports-goal-on-track-expected = Im Plan · { $expected } Std. bis jetzt erwartet
reports-goal-behind-expected = { $behind } Std. im Rückstand · { $expected } Std. bis jetzt erwartet
reports-goal-months-met = { $months ->
    [one] Ziel in { $met } von { $months } Monat erreicht
   *[other] Ziel in { $met } von { $months } Monaten erreicht
}
reports-on-track = Im Plan
reports-hours-behind = { $hours } Std. im Rückstand
reports-goal-reached = Erreicht
reports-hours-to-go = Noch { $hours } Std.
reports-goal-to-go-days-left = { $days ->
    [one] Noch { $hours } Std. · noch { $days } Tag
   *[other] Noch { $hours } Std. · noch { $days } Tage
}
reports-goal-short = { $hours } Std. zu wenig

## Reports page
reports-subtitle = { $congregation } · Berichte, Statistiken und Ziele
reports-tab-statistics = Statistiken
reports-tab-goals = Ziele
reports-month-intro-current = Die Verkündiger berichten jetzt für { $month }. Berichte sind bis zum { $warn }. fällig; nach dem { $late }. sind sie verspätet.
reports-month-intro-past = Berichte für { $month }.
reports-export-csv-description = Alle Felder, für Tabellenkalkulationen
reports-export-title = { $congregation } · Predigtdienstberichte · { $month }
reports-column-kind = Art
reports-stat-hours-pioneers = Stunden (Pioniere)
reports-no-publishers-match = Keine Verkündiger gefunden

## Statistics
reports-no-reports-in-year = Noch keine Berichte in diesem Dienstjahr
reports-stat-took-part-average = Beteiligt (Durchschnitt pro Monat)
reports-stat-received-average = Erhaltene Berichte (Durchschnitt)
reports-stat-pioneer-hours-total = Stunden der Pioniere (gesamt)
reports-stat-studies-average = Bibelstudien (Durchschnitt pro Monat)
reports-chart-took-part = Beteiligte Verkündiger pro Monat
reports-averages-per-publisher = Durchschnitte pro Verkündiger
reports-hours-per-pioneer = Stunden pro Pionier und Monat
reports-pioneers-count = { $count ->
    [one] { $count } allgemeiner Pionier, Sonderpionier oder Missionar
   *[other] { $count } allgemeine Pioniere, Sonderpioniere und Missionare
}
reports-studies-per-publisher = Bibelstudien pro Verkündiger und Monat
reports-share-took-part = Anteil der Beteiligten
reports-average-of-months = Durchschnitt der Monate
reports-group-stats = { $tookpart } von { $members } beteiligt pro Monat · { $studies } Bibelstudien pro Monat · { $hours } Std. der Pioniere
reports-received-percent = { $percent } % erhalten

## Goals tab and goal settings
reports-continuous-aux-in-month = Hilfspioniere (fortlaufend) · { $month }
reports-aux-in-month = Hilfspioniere · { $month }
reports-goal-settings = Zieleinstellungen
reports-no-goals = Niemand hat ein Ziel in diesem Dienstjahr
reports-aux-pioneers-in = Hilfspioniere im
reports-aux-pioneers-in-help = Hilfspioniere haben für jeden Monat ein Ziel: { $full } Stunden, oder { $short } in den Monaten, die in den Zieleinstellungen gewählt sind.
reports-no-aux-in-month = Keine Hilfspioniere in diesem Monat.
reports-goal-settings-title = Zieleinstellungen · { $year }
reports-goal-settings-description = Jeder Monat hat für Hilfspioniere ein Ziel von { $full } Stunden. Wähle { $short } Stunden für Monate wie die Gedächtnismahlaktion, die Einladungsaktion zum Regionalen Kongress oder den Besuch des Kreisaufsehers.
reports-goal-pioneers-title = Allgemeine Pioniere, Sonderpioniere, Missionare
reports-per-service-year = Pro Dienstjahr
reports-per-month-as-set = Pro Monat, wie oben eingestellt
reports-full-or-short-hours = { $full } oder { $short } Std.
reports-credit-hours-note = Nur Pioniere; sie zählen zum Ziel
reports-credit-max-per-month = max. { $max } Std. / Monat

## Report form
reports-form-description-pioneer = { $publisher } · Ziel { $goal } Std. pro Dienstjahr
reports-form-description-goal = { $kind } · Ziel { $goal } Std. in diesem Monat
reports-report-saved = Bericht gespeichert.
reports-aux-goal-in-month = Ziel { $goal } Std. im { $month }.
reports-credit-help = Höchstens { $max }. Sie zählen zum Ziel.
reports-total-goal-reached = Gesamt { $total } Std. · Ziel von { $goal } Std. erreicht
reports-total-to-goal = Gesamt { $total } Std. · noch { $left } Std. bis zum Ziel von { $goal } Std.
reports-total = Gesamt: { $total } Std.
reports-notes-help = Was man zu diesem Monat wissen sollte.

## Person page card
reports-no-reports-yet = Noch keine Berichte
reports-show-last-six = Die letzten 6 Monate zeigen
reports-show-all-months = { $count ->
    [one] { $count } Monat zeigen
   *[other] Alle { $count } Monate zeigen
}
reports-aux-pioneer-short = Hilfspionier
reports-status-tap-to-enter = { $status } · zum Eingeben tippen
reports-no-aux-planned = Kein Hilfspionierdienst geplant.
reports-aux-planned = Hilfspionier im { $months }.
reports-auxiliary-pioneering = Hilfspionierdienst
reports-all-reports = Alle Berichte
reports-aux-plan-title = Hilfspionierdienst · { $name }
reports-aux-plan-description = Wähle die Monate, im Voraus oder wenn der Monat schon begonnen hat. Das Ziel jedes Monats wird angezeigt.
reports-aux-plan-chip = { $month } · { $goal } Std.

## Home widget values
reports-widget-reports-for = Berichte für { $month }
reports-irregular-or-inactive = { $count } unregelmäßig oder untätig

## My ministry
reports-not-linked-title = Dein Konto ist mit keiner Person verknüpft
reports-not-linked-description = Bitte einen Administrator, dein Konto unter Benutzer mit deiner Person zu verknüpfen.
reports-only-publishers-title = Nur Verkündiger berichten
reports-only-publishers-description = Bibelschüler und Besucher geben keinen Predigtdienstbericht ab.
reports-day-credit = +{ $time } gutgeschrieben
reports-changed-since-sent = Seit dem Senden geändert
reports-changed-since-sent-body = Deine Aufzeichnung für { $month } passt nicht mehr zum Bericht. Sende ihn noch einmal, um ihn zu aktualisieren.
reports-month-sent = { $month } ist gesendet
reports-month-sent-body = { $report }.
reports-month-in-progress = { $month } läuft
reports-month-in-progress-body = Trage deinen Predigtdienst jeden Tag ein. Am Monatsende tippe auf Bericht senden: die Summen werden dein Bericht.
reports-month-not-sent = { $month } ist noch nicht gesendet
reports-month-not-sent-body = Prüfe deine Tage und tippe auf Bericht senden.
reports-logged = Eingetragen: { $time }
reports-nothing-logged = Nichts eingetragen
reports-history-sent = { $logged } · Gesendet: { $report }
reports-history-not-sent = { $logged } · Nicht gesendet
reports-sent = Gesendet
reports-not-sent = Nicht gesendet
reports-my-ministry-subtitle = Trage jeden Tag ein und sende dann den Monat als deinen Predigtdienstbericht
reports-my-goal = Mein Ziel
reports-set-goal = Ziel festlegen
reports-send-again = Erneut senden
reports-send-report = Bericht senden
reports-for-the-report = für den Bericht
reports-most-in-one-week = höchstens in einer Woche
reports-monthly-average = Monatsdurchschnitt
reports-pioneer-goal = Pionierziel
reports-days = Tage
reports-days-help = Tippe auf einen Tag, um deine Zeit, gutgeschriebene Stunden und Bibelstudien einzutragen.
reports-earlier-months = Frühere Monate
reports-nothing-yet = Noch nichts.
reports-day-saved = Tag gespeichert.
reports-day-cleared = Tag geleert.
reports-day-description = Dein Predigtdienst an diesem Tag. Nur du siehst diese Aufzeichnung.
reports-credit-hours-day-help = Zum Beispiel ein theokratisches Projekt, wie die Ältesten gesagt haben.
reports-credit-minutes = Gutgeschriebene Minuten
reports-studies-conducted = Durchgeführte Bibelstudien
reports-day-note-help = Nur für dich, zum Beispiel wen du besucht hast.
reports-report-sent = Bericht für { $month } gesendet.
reports-send-title = { $month } senden
reports-send-description = Dein Bericht entsteht aus deiner Aufzeichnung. Der Sekretär sieht ihn sofort; erneutes Senden ersetzt ihn.
reports-send-early = Der Monat ist noch nicht vorbei. Du kannst jetzt senden und später erneut: der neueste Bericht zählt.
reports-days-logged = Eingetragene Tage
reports-leftover = Berichte verwenden ganze Stunden: { $minutes } Min. bleiben übrig.
reports-carry-to = { $minutes } Min. in den { $month } übertragen
reports-carried = { $minutes } Min. zum { $date } hinzugefügt.
reports-different-studies = Verschiedene Bibelstudien in diesem Monat
reports-different-studies-help = Die Zahl der verschiedenen Personen, mit denen du studiert hast. Vorgegeben ist die höchste Zahl in einer Woche.
reports-my-goal-description = Stunden pro Monat, die du erreichen möchtest. Nur du siehst es; es ändert deinen Bericht nicht.
reports-goal-removed = Ziel entfernt.
reports-goal-saved = Ziel gespeichert.
reports-hours-per-month = Stunden pro Monat
reports-hours-per-month-help = Zum Beispiel 10. Wird auf dieser Seite und im Widget Mein Ziel angezeigt.

## My ministry log (theo-core)
reports-day-invalid-date = Das Datum ist ungültig.
reports-day-future = Du kannst Tage bis heute eintragen.
reports-day-too-long = Ein Tag hat höchstens 24 Stunden.
reports-send-not-started = Dieser Monat hat noch nicht begonnen.
reports-send-only-publishers = Nur Verkündiger senden einen Bericht.
reports-carry-nothing = Es bleiben keine Minuten übrig.
reports-carry-too-early = Übertrage die Minuten, wenn der Monat vorbei ist.
reports-carried-note = { $minutes } Min. übertragen

## Assignments and notices
reports-assignment-duty = Dienst
reports-assignment-outgoing-talk = Auswärtiger Vortrag
reports-notice-new = Neu
reports-notice-changed = Geändert
reports-notice-cancelled = Abgesagt
reports-my-assignments-subtitle = { $congregation } · Alles, was dir zugeteilt ist
reports-coming-up-count = Demnächst ({ $count })
reports-past-count = Vergangen ({ $count })
reports-changes-for-you-title = Änderungen für dich
reports-changes-marked = Neue und geänderte Aufgaben sind unten markiert.
reports-got-it = Verstanden
reports-no-past-assignments = Keine vergangenen Aufgaben
reports-nothing-coming-up = Nichts geplant
reports-assignments-appear = Aufgaben erscheinen hier, sobald sie dir gesendet werden.

## Home page
reports-welcome = Willkommen zurück, { $name }
reports-home-subtitle = { $congregation } · Einige Widgets zeigen noch Beispieldaten
reports-add-widget = Widget hinzufügen
reports-for-you = Für dich
reports-customize-help = Ziehe ein Widget an seinem Griff, um es zu verschieben, ziehe seine Ränder oder die Ecke, um seine Größe zu ändern (größer zeigt mehr), und entferne es mit ×. Mit Widget hinzufügen holst du es zurück.
reports-no-congregation-widgets = Keine Widgets der Versammlung. Füge sie mit Widget hinzufügen hinzu.
reports-not-linked-assignments = Deine Aufgaben erscheinen hier, wenn dein Konto unter Benutzer mit deiner Person verknüpft ist.
reports-not-linked-reports = Deine Berichte erscheinen hier, wenn dein Konto unter Benutzer mit deiner Person verknüpft ist.
reports-not-linked-goal = Dein Ziel erscheint hier, wenn dein Konto unter Benutzer mit deiner Person verknüpft ist.
reports-changes-for-you = { $count ->
    [one] { $count } Änderung für dich
   *[other] { $count } Änderungen für dich
}
reports-nothing-coming-up-for-you = Für dich ist nichts geplant.
reports-so-far = { $month } bisher: { $time }
reports-so-far-studies = { $month } bisher: { $time } · { $studies }
reports-nothing-logged-in = Im { $month } noch nichts eingetragen.
reports-month-sent-short = { $month } gesendet
reports-month-not-sent-short = { $month } nicht gesendet
reports-log-today = Heute eintragen
reports-send = Senden
reports-log = Eintragen
reports-continuous-auxiliary-short = Hilfspionier (fortlaufend)
reports-month-my-goal = { $month } · mein Ziel
reports-not-pioneering = Du bist in diesem Monat kein Pionier.
reports-set-personal-goal = Persönliches Ziel festlegen
reports-month-goal = { $month } · Ziel
reports-month-monthly-average = { $month } · Monatsdurchschnitt
reports-no-service-meetings = Keine Treffpunkte für den Predigtdienst in den nächsten 7 Tagen.
reports-now = Jetzt
reports-weeks-short = { $count } Wo.
reports-no-upcoming-events = Keine anstehenden Ereignisse.
reports-special-pioneers-and-missionaries = Sonderpioniere und Missionare
reports-continuous-aux-pioneers = Hilfspioniere (fortlaufend)
reports-aux-pioneers-in-month = Hilfspioniere im { $month }
reports-unbaptised-publishers = Ungetaufte Verkündiger
reports-everyone-reported = Alle haben für { $month } berichtet.
reports-missing-for = Fehlt für { $month }:
reports-open = Öffnen
reports-territories-assigned = Zugeteilt
reports-territory-person = Gebiet { $title } · { $person }
reports-territories-available-late = { $count } verfügbar. Überfällig:
reports-nobody-away = Diese Woche ist niemand abwesend.
reports-whole-congregation = Die ganze Versammlung
reports-midweek-not-sent = Der Plan der Zusammenkunft dieser Woche ist noch nicht gesendet.
reports-show-all = Alle zeigen
reports-you-roles = Du: { $roles }
reports-no-meeting-this-week = Diese Woche keine Zusammenkunft.
reports-open-meeting = Zusammenkunft öffnen
reports-no-attendance = Keine Anwesenheit in den letzten 6 Monaten erfasst.
reports-attendance-caption = { $month }: unter der Woche { $midweek } · Wochenende { $weekend }

## Widget titles
reports-widget-my-reports = Meine Predigtdienstberichte
reports-widget-my-territories = Meine Gebiete
reports-widget-service-meetings = Treffpunkte für den Predigtdienst
reports-widget-events = Anstehende Ereignisse
reports-widget-away = Diese Woche abwesend
reports-widget-attendance = Anwesenheit bei den Zusammenkünften
reports-widget-duties = Dienste dieser Woche

# Dienst-Stoppuhr
reports-timer = Dienst-Stoppuhr
reports-timer-today = Heutiger Dienst
reports-timer-help = Starte sie, wenn du in den Dienst gehst; sie zählt auch bei geschlossener App weiter.
reports-timer-running = Läuft
reports-timer-paused = Pausiert
reports-timer-start = Starten
reports-timer-resume = Fortsetzen
reports-timer-pause = Pause
reports-timer-add = Zu heute hinzufügen
reports-timer-added = { $time } zu heute hinzugefügt.
reports-timer-reset = Zurücksetzen
reports-timer-reset-title = Stoppuhr zurücksetzen?
reports-timer-reset-message = Die gezählte Zeit ({ $time }) wird nicht in dein Protokoll übernommen.
reports-timer-auto-stopped = Nach 24 Stunden von selbst gestoppt: Prüfe die Zeit, bevor du sie hinzufügst.
reports-timer-log = Eintragen
reports-timer-delete = Löschen
reports-timer-notification-running = Läuft · bisher { $time }
reports-timer-notification-paused = Pausiert bei { $time }
reports-timer-notification-auto = Nach 24 Stunden von selbst gestoppt bei { $time }

reports-assignment-task = Aufgabe
reports-assignment-until = bis { $date }

# Departments (duties, cleaning, maintenance)
reports-assignment-cleaning = Reinigung
reports-assignment-maintenance = Instandhaltung
reports-assignment-overdue = { $title } · überfällig seit { $date }
reports-maintenance-tasks = Instandhaltungsaufgaben
reports-maintenance-tasks-help = Erzähl, wie es lief: Die Aufgabe bleibt offen, bis jemand sie als erledigt meldet.
reports-maintenance-report = Berichten
reports-maintenance-report-help = Konntest du sie erledigen? Wenn nicht, sag, was fehlt; die Aufgabe bleibt offen.
reports-maintenance-could = Ich habe sie erledigt
reports-maintenance-could-not = Ich konnte sie nicht fertigstellen
reports-maintenance-note-help-done = Optional.
reports-maintenance-note-help-open = Pflicht: was fehlt oder was passiert ist.
reports-maintenance-reported-done = Danke: Die Aufgabe ist erledigt.
reports-maintenance-reported-open = Danke: Die Aufgabe bleibt mit deiner Notiz offen.
reports-no-duties-week = Diese Woche sind keine Aufgaben eingeteilt.
reports-maintenance-date = Wann
reports-maintenance-date-help = Der Tag, an dem du sie erledigt oder es versucht hast.

reports-assignment-elderly-care = Seniorenhilfe
reports-first-steps-title = Erste Schritte
reports-first-steps-help = Ein paar Dinge einrichten, damit die App für dich planen kann ({ $done } von { $total } erledigt). Jeder Schritt öffnet seine Seite.
reports-first-steps-people = Die Personen der Versammlung hinzufügen
reports-first-steps-privileges = Die Aufgaben vergeben: wer welche Programmpunkte haben darf
reports-first-steps-groups = Die Predigtdienstgruppen anlegen
reports-first-steps-meetings = Eine Zusammenkunft unter der Woche oder am Wochenende planen
reports-first-steps-invite = Die einladen, die beim Planen helfen
reports-first-steps-backup = Eine Sicherung exportieren
reports-first-steps-done = Erledigt
reports-first-steps-todo = Offen
reports-first-steps-hide = Diese Liste ausblenden
reports-backup-title = Zeit für eine Sicherung
reports-backup-due = Diese Versammlung ist nur auf diesem Gerät gespeichert. Exportiere sie ab und zu (Einstellungen › Exportieren) und bewahre die Datei sicher auf, damit ein verlorenes oder kaputtes Gerät sie nicht mitnimmt.
reports-backup-export = Jetzt exportieren
reports-backup-later = In einer Woche erinnern
reports-assignment-with = Mit { $names }
reports-assignment-assistant = Partner: { $name }
reports-assignment-student = Mit { $name }
reports-assignment-reader = Leser: { $name }
reports-assignment-conductor = Leiter: { $name }
reports-assignment-main-hall = Hauptsaal
