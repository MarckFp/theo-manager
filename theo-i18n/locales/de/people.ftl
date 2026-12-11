# people: Deutsch (du; Nomen groß).
# Familien, Predigtdienstgruppen, Aufgaben, Abwesenheiten, Termine.

## Gemeinsam in diesem Bereich

people-all-users = Alle Benutzer
people-members = Mitglieder
people-members-count = { $count ->
    [one] { $count } Mitglied
   *[other] { $count } Mitglieder
}
people-people-shown = { $total ->
    [one] { $shown } von { $total } Person
   *[other] { $shown } von { $total } Personen
}
people-whole-congregation = Ganze Versammlung
people-chosen-people = Ausgewählte Personen
people-first-day = Erster Tag
people-last-day = Letzter Tag
people-choose = Auswählen…
people-choose-person = Person auswählen…
people-close = Schließen
people-continue = Weiter
people-please-check = Bitte prüfen
people-check-fields = Prüfe die rot markierten Felder.
people-delete-named = { $name } löschen?
people-deleted-named = { $name } wurde gelöscht.
people-after-saving = Nach dem Speichern
people-when = Wann
people-when-now = Jetzt
people-when-away-now = Jetzt abwesend
people-when-upcoming = Demnächst
people-when-past = Vergangen
people-status-current = Aktuell

## Fehler (vor dem Speichern geprüft)

people-error-title = Gib einen Titel ein.
people-error-first-day = Gib den ersten Tag ein.
people-error-last-day = Gib den letzten Tag ein.
people-error-last-before-first = Der letzte Tag darf nicht vor dem ersten liegen.
people-error-person = Wähle eine Person aus.
people-error-person-or-congregation = Wähle eine Person oder die ganze Versammlung aus.
people-error-event-people = Wähle mindestens eine Person aus oder mach den Termin für die ganze Versammlung.

## Familien

people-family-of = Familie von { $name }
people-families-subtitle = { $congregation } · Familien, ihr Haupt und wie die Mitglieder verwandt sind
people-families-search = Nach Namen eines Mitglieds suchen
people-families-shown = { $total ->
    [one] { $shown } von { $total } Familie
   *[other] { $shown } von { $total } Familien
}
people-families-none = Noch keine Familien
people-families-none-help = Füge eine Familie hinzu oder füge auf der Seite einer Person einen Verwandten hinzu.
people-families-none-match = Keine Familie passt
people-size-5-or-more = 5 oder mehr
people-family-add = Familie hinzufügen
people-family-add-help = Wähle zwei Personen aus, die noch in keiner Familie sind. Weitere Mitglieder kannst du auf der Seite der Familie hinzufügen.
people-family-add-error = Wähle das Familienhaupt, eine weitere Person und ihre Beziehung aus.
people-family-added = Familie hinzugefügt.
people-family-head-help = Der Hauptkontakt der Familie.
people-family-head-help-named = Der Hauptkontakt der Familie. Die Familie ist nach dem Familienhaupt benannt.
people-family-another-member = Weiteres Mitglied
people-family-relation-to-head = Beziehung zum Familienhaupt
people-family-not-found = Familie nicht gefunden
people-family-missing = Diese Familie gibt es nicht
people-family-missing-help = Sie wurde vielleicht entfernt.
people-family-member = Familienmitglied
people-family-head-saved = Familienhaupt gespeichert.
people-family-delete = Familie löschen
people-family-moved-title = Diese Familie ist weggezogen
people-family-moved-help = Alle Mitglieder sind weggezogen. Sie werden 1 Jahr lang aufbewahrt.
people-family-relationships-hint = Die Beziehungen werden aus Sicht des Familienhaupts gezeigt. Um eine Beziehung zu ändern, öffne die Person und nutze ihre Karte „Familie“.
people-family-remove-member = Aus der Familie entfernen
people-family-removed-last = Entfernt. Nur ein Mitglied war übrig, daher wurde die Familie entfernt.
people-family-member-removed = Aus der Familie entfernt.
people-family-delete-message = Die Familie wird entfernt. Ihre Mitglieder und deren Daten bleiben; sie haben nur keine Familie mehr.
people-family-deleted = Familie gelöscht.
people-family-member-added = Mitglied hinzugefügt.
people-family-add-member = Mitglied hinzufügen
people-family-add-member-help = Nur Personen, die in keiner Familie sind, werden angezeigt.
people-family-relation-to = Beziehung zu { $name }

## Predigtdienstgruppen

people-group-role = Rolle
people-group-assistant-named = Gehilfe: { $name }
people-group-no-leaders = Noch kein Aufseher oder Gehilfe
people-groups-export-title = { $congregation } · Predigtdienstgruppen
people-groups-export-subtitle = { $groups ->
    [one] { $groups } Gruppe
   *[other] { $groups } Gruppen
} · { $people ->
    [one] { $people } Person
   *[other] { $people } Personen
}
people-group-no-overseer = Kein Aufseher
people-group-no-assistant = Kein Gehilfe
people-group-irregular-count = { $count } unregelmäßig oder untätig
people-groups-nothing-to-export = Es gibt noch keine Gruppen zum Exportieren.
people-groups-subtitle = { $congregation } · Gruppen, Aufseher und Gehilfen
people-groups-csv-description = Alle Gruppen, eine Zeile pro Person
people-group-add = Gruppe hinzufügen
people-groups-unassigned = { $count ->
    [one] { $count } Verkündiger ist in keiner Gruppe
   *[other] { $count } Verkündiger sind in keiner Gruppe
}
people-groups-unassigned-help = Jeder Verkündiger sollte zu einer Predigtdienstgruppe gehören.
people-groups-show-unassigned = Anzeigen
people-groups-none = Noch keine Predigtdienstgruppen
people-groups-none-help = Lege die Gruppen von { $congregation } an und füge dann ihre Verkündiger hinzu.
people-groups-search = Nach Gruppe oder Namen eines Mitglieds suchen
people-groups-shown = { $total ->
    [one] { $shown } von { $total } Gruppe
   *[other] { $shown } von { $total } Gruppen
}
people-groups-none-match = Keine Gruppe passt
people-groups-none-match-help = Versuch eine andere Suche.
people-group-not-found = Gruppe nicht gefunden
people-group-missing = Diese Gruppe gibt es nicht
people-group-missing-help = Sie wurde vielleicht gelöscht.
people-group-new = Neue Gruppe
people-group-new-subtitle = Eine Gruppe von Verkündigern mit einem Aufseher und einem Gehilfen.
people-group-delete-consequence = { $count ->
    [one] { $count } Person hat dann keine Predigtdienstgruppe, außer sie leitet eine andere Gruppe.
   *[other] { $count } Personen haben dann keine Predigtdienstgruppe, außer sie leiten eine andere Gruppe.
}
people-group-added = Gruppe hinzugefügt. Füge jetzt ihre Mitglieder hinzu.
people-group-name-help = Zum Beispiel das Gebiet oder der Ort, an dem sich die Gruppe trifft.
people-group-overseer = Gruppenaufseher
people-group-assistant = Gehilfe des Gruppenaufsehers
people-group-leaders-help = Nur getaufte Brüder. Älteste und Dienstamtgehilfen stehen zuerst. Der Aufseher und der Gehilfe sind immer Mitglieder der Gruppe.
people-group-no-members = Noch keine Mitglieder.
people-group-remove-member = Aus der Gruppe entfernen
people-group-member-removed = Aus der Gruppe entfernt.
people-activity-active-help = Jeden Monat ein Bericht
people-activity-irregular-help = Manche Monate ohne Bericht
people-activity-inactive-help = Kein Bericht in 6 Monaten
people-activity-period = Predigtdienstberichte der letzten 6 vollständigen Monate.
people-age-years = { $age } Jahre
people-group-all-birthdays = Alle Mitglieder haben ein Geburtsdatum
people-group-birthdays = { $count ->
    [one] { $count } von { $total } Mitgliedern hat ein Geburtsdatum
   *[other] { $count } von { $total } Mitgliedern haben ein Geburtsdatum
}
people-group-in-numbers = Mitglieder in Zahlen
people-appointed = Ernannt
people-group-pioneers-help = Allgemeine Pioniere, Sonderpioniere, Missionare
people-group-continuous-auxiliary = Hilfspioniere (fortlaufend)
people-every-month = Jeden Monat
people-average-age = Durchschnittsalter
people-group-after-saving-help = Danach kannst du die Mitglieder der Gruppe hinzufügen.
people-group-delete-message = Die Gruppe wird entfernt. Ihre Mitglieder und deren Daten bleiben.
people-group-now-in = jetzt in { $group }
people-group-leads = leitet { $group }
people-group-candidate-no-group = { $kind } · keine Gruppe
people-group-add-members = Mitglieder hinzufügen
people-group-add-members-help = Nur Verkündiger ohne Gruppe werden angezeigt. Um jemanden zu verschieben, entferne ihn zuerst aus seiner Gruppe.
people-group-add-members-count = { $count ->
    [one] { $count } Mitglied hinzufügen
   *[other] { $count } Mitglieder hinzufügen
}
people-group-members-added = { $count ->
    [one] { $count } Mitglied hinzugefügt.
   *[other] { $count } Mitglieder hinzugefügt.
}
people-group-everyone-has-group = Alle Verkündiger sind schon in einer Gruppe.
people-group-no-candidates-match = Niemand ohne Gruppe passt zu dieser Suche.

## Aufgaben

people-privileges-title = Aufgaben
people-privileges-subtitle = { $congregation } · Woran jede Person mitwirken kann
people-privilege = Aufgabe
people-no-privileges = Keine Aufgaben
people-by-person = Nach Person
people-by-privilege = Nach Aufgabe
people-privileges-open-person-hint = Um stattdessen die Seite einer Person zu öffnen, nutze Benutzer › Alle Benutzer.
people-privilege-holders-title = Wer diese Aufgabe hat
people-privilege-who-may = Wer sie haben kann: { $rule }. { $holders ->
    [one] { $holders } von { $eligible } hat sie.
   *[other] { $holders } von { $eligible } haben sie.
}
people-privilege-nobody-eligible = Hier kann niemand diese Aufgabe haben
people-privilege-nobody-eligible-help = Ändere die Filter oder wähle eine andere Aufgabe.
people-privilege-hidden = { $count ->
    [one] { $count } Person in der Liste kann diese Aufgabe nicht haben und wird daher nicht angezeigt.
   *[other] { $count } Personen in der Liste können diese Aufgabe nicht haben und werden daher nicht angezeigt.
}
people-privileges-not-shown = { $count ->
    [one] { $count } Aufgabe wird nicht angezeigt: Der Typ „{ $kind }“ kann sie nicht haben.
   *[other] { $count } Aufgaben werden nicht angezeigt: Der Typ „{ $kind }“ kann sie nicht haben.
}
people-privileges-dialog-title = Aufgaben · { $name }
people-privileges-dialog-help = Tippe, um eine Aufgabe zu geben oder zu nehmen. Änderungen werden sofort gespeichert.
people-privileges-visitors = Besucher haben keine Aufgaben.
people-privileges-none-yet = Noch keine Aufgaben.
people-privileges-edit = Aufgaben bearbeiten

# Wer eine Aufgabe haben kann
people-rule-baptised-male = Getaufte Brüder
people-rule-male = Brüder, auch Bibelschüler
people-rule-baptised = Getaufte Verkündiger
people-rule-anyone = Alle außer Besuchern

# Bereiche der Aufgaben
people-section-both-meetings = Beide Zusammenkünfte
people-section-duties = Dienste
people-section-other = Predigtdienst und Fürsorge

# Die Aufgaben
people-privilege-mw-chairman-full = Vorsitzender (Zusammenkunft unter der Woche)
people-privilege-we-chairman-full = Vorsitzender (Zusammenkunft am Wochenende)
people-privilege-aux-chairman = Vorsitzender im Nebenraum
people-privilege-treasures = Schätze aus Gottes Wort
people-privilege-gems = Nach geistigen Schätzen graben
people-privilege-bible-reading = Bibellesung
people-privilege-ministry-discussion = Besprechung zum Predigtdienst
people-privilege-starting = Gespräche beginnen
people-privilege-following-up = Interesse fördern
people-privilege-making-disciples = Jünger machen
people-privilege-assistant = Partner
people-privilege-student-talk = Schülervortrag
people-privilege-living = Unser Leben als Christ
people-privilege-cbs-conductor = Versammlungsbibelstudium
people-privilege-cbs-reader = Leser beim Versammlungsbibelstudium
people-privilege-public-talk-away = Öffentlicher Vortrag in anderen Versammlungen
people-privilege-wt-conductor = Wachtturm-Studienleiter
people-privilege-wt-reader = Wachtturm-Leser
people-privilege-interpreter = Dolmetscher
people-privilege-attendant = Ordner
people-privilege-zoom = Zoom-Ordner
people-privilege-entrance = Ordner am Eingang
people-privilege-stage = Bühne
people-privilege-audio = Audio
people-privilege-video = Video
people-privilege-microphones = Mikrofone
people-privilege-cleaning = Reinigung
people-privilege-hospitality = Gastfreundschaft
people-privilege-elderly-care = Betreuung älterer Personen

## Abwesenheiten

people-absences-title = Abwesenheiten
people-absences-subtitle = { $congregation } · Wer wann abwesend ist. Pläne teilen niemanden ein, der abwesend ist.
people-absence = Abwesenheit
people-absence-add = Abwesenheit hinzufügen
people-absence-who = Wer
people-absence-one-person = Eine Person
people-absences-shown = { $total ->
    [one] { $shown } von { $total } Abwesenheit
   *[other] { $shown } von { $total } Abwesenheiten
}
people-absences-none = Hier keine Abwesenheiten
people-absences-none-help = Füge eine hinzu oder ändere die Filter.
people-absence-everyone-tag = Alle
people-absence-event-tag = Termin
people-absence-event-title = Abwesenheit durch einen Termin
people-absence-event-alert = Ändert sich mit dem Termin
people-absence-from-event = Sie stammt vom Termin „{ $title }“ ({ $period }). Sie ändert sich mit dem Termin: Öffne Termine, um sie zu ändern oder zu löschen.
people-absence-from-hidden-event = Sie stammt von einem Termin, den du nicht sehen kannst. Sie ändert sich mit dem Termin.
people-open-events = Termine öffnen
people-absence-saved = { $count ->
    [one] Abwesenheit gespeichert.
   *[other] Abwesenheit für { $count } Personen gespeichert.
}
people-absences-deleted = { $count ->
    [one] Abwesenheit gelöscht.
   *[other] { $count } Abwesenheiten gelöscht.
}
people-absence-family-title = Ist die Familie auch abwesend?
people-absence-family-help = { $name } ist abwesend: { $period }. Wähle die Familienmitglieder aus, die auch abwesend sind.
people-absence-only = Nur { $name }
people-absence-save-for = Für { $count } Personen speichern
people-absence-dialog-help = Vom ersten bis zum letzten Tag (beide eingeschlossen), für eine Person oder die ganze Versammlung.
people-absence-notes-help = Optional. Nur hier angezeigt, nicht in der Liste.
people-absence-delete-title = Diese Abwesenheit löschen?
people-absence-delete-family-help = Diese Familienmitglieder haben dieselbe Abwesenheit. Wähle aus, wessen Abwesenheit auch gelöscht werden soll.
people-absence-delete-message = Pläne können sie an diesen Tagen wieder einteilen.

## Termine

people-events-title = Termine
people-events-subtitle = { $congregation } · Kongresse, das Gedächtnismahl, der Besuch des Kreisaufsehers und mehr
people-event = Termin
people-event-add = Termin hinzufügen
people-view-list = Liste
people-view-calendar = Kalender
people-event-for = Für
people-events-search = Termine suchen
people-events-shown = { $total ->
    [one] { $shown } von { $total } Termin
   *[other] { $shown } von { $total } Terminen
}
people-events-none = Noch keine Termine
people-events-none-match = Kein Termin passt
people-events-none-help = Füge einen Termin hinzu oder ändere die Filter.
people-event-away-tag = Nicht bei den Zusammenkünften
people-events-none-in-month = Keine Termine in diesem Monat.
people-event-absence-help-everyone = Die ganze Versammlung ist an diesen Tagen nicht bei ihren eigenen Zusammenkünften (zum Beispiel bei einem Kongress). Das steht unter Benutzer › Abwesenheiten.
people-event-absence-help-people = Die ausgewählten Personen sind an diesen Tagen nicht bei den Zusammenkünften. Das steht unter Benutzer › Abwesenheiten.
people-event-private-help = Nur diese Personen und die Administratoren sehen diesen Termin. { $count } ausgewählt.
people-event-saved = Termin gespeichert.
people-event-added = Termin hinzugefügt.
people-event-dialog-help = Wähle einen Typ, um den üblichen Titel und die Tage einzutragen, und ändere dann, was nötig ist.
people-event-title-placeholder = Zum Beispiel: Putztag im Königreichssaal
people-event-absence-everyone = Abwesenheit für die ganze Versammlung anlegen
people-event-absence-people = Abwesenheit für die ausgewählten Personen anlegen
people-event-delete-title = Diesen Termin löschen?
people-event-delete-with-absences = Der Termin und die Abwesenheiten, die er angelegt hat, werden entfernt.
people-event-delete-message = Der Termin wird entfernt.
people-event-deleted = Termin gelöscht.

# Arten von Terminen; auch der Titel, mit dem ein neuer Termin beginnt.
people-event-kind-regional-convention = Regionaler Kongress
people-event-kind-circuit-assembly = Kreiskongress
people-event-kind-memorial = Gedächtnismahl
people-event-kind-co-visit = Besuch des Kreisaufsehers
people-event-kind-custom = Anderer Termin
people-privilege-maintenance = Instandhaltung
people-limit-reached = Eine Versammlung speichert höchstens { $max } Personen, auch weggezogene. Lösche zuerst jemanden, der weggezogen ist.
people-error-absence-not-yours = Du kannst nur Abwesenheiten ändern, die du selbst eingetragen hast.
people-my-absences = Meine Abwesenheiten
people-my-absences-subtitle = Wann du weg bist, damit dir dann niemand eine Aufgabe gibt
people-my-absences-none = Keine Abwesenheiten
people-my-absences-none-help = Trag die Tage ein, an denen du weg bist (Urlaub, eine Reise, ein Krankenhausaufenthalt). Dann bekommst du an diesen Tagen keine Aufgaben.
people-my-absences-others-help = Abwesenheiten, die die Versammlung für dich eingetragen hat, ändern sich nur auf der Seite Abwesenheiten.
people-my-absence-dialog-help = Die Tage, an denen du weg bist, beide eingeschlossen. Die Planer sehen sie; Notizen lesen nur sie.
people-absence-by-congregation = Von der Versammlung eingetragen
people-absence-own-tag = Selbst eingetragen
people-absence-own-title = { $name } hat diese Abwesenheit eingetragen
people-absence-own-help = Sie wurde unter Meine Abwesenheiten eingetragen und kann nur dort von dieser Person geändert werden.
people-absence-witnessing-only = Nur öffentliches Zeugnisgeben und Treffpunkte für den Predigtdienst
people-absence-witnessing-only-help = Die Person bekommt weiterhin Programmpunkte und andere Aufgaben. Nur Schichten im öffentlichen Zeugnisgeben und Treffpunkte für den Predigtdienst lassen sie aus.
people-absence-witnessing-tag = Nur Predigtdienst
