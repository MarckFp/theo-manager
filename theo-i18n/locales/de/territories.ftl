# territories: Deutsch (Anrede mit "du").

## Gemeinsam im Bereich

territories-territory-title = Gebiet { $title }
territories-unknown-person = Unbekannte Person
territories-category = Kategorie
territories-categories = Kategorien
territories-label = Etikett
territories-no-category = Keine Kategorie
territories-status-available = Frei
territories-status-assigned = Zugeteilt
territories-status-late = Überfällig
territories-never-completed = Nie bearbeitet
territories-never-completed-sentence = Nie bearbeitet.
territories-never-assigned = Nie zugeteilt
territories-still-assigned = Noch zugeteilt
territories-last-completed = Zuletzt bearbeitet am { $date }
territories-last-completed-sentence = Zuletzt bearbeitet am { $date }.
territories-last-completed-ago = Bearbeitet am { $date } · vor { $duration }
territories-since = Seit { $date }
territories-since-date = seit { $date }
territories-person-since = { $name } · seit { $date }
territories-held-since = { $name } seit { $date }
territories-person-late = { $name } · überfällig
territories-late-for = Überfällig · { $duration }
territories-dnc-count = { $count } nicht besuchen
territories-late-rule = Länger als { $days } Tage zugeteilt (etwa { $months }).
territories-late-count = { $count ->
    [one] { $count } Gebiet ist überfällig
   *[other] { $count } Gebiete sind überfällig
}
territories-late-shown-first = { $rule } Sie stehen ganz oben.
territories-assignment-labels-help = Zum Beispiel, wenn es für eine Aktion ausgegeben wurde.
territories-choose-publisher = Verkündiger wählen
territories-person-has = { $name } · hat { $count }
territories-open-territory = Gebiet öffnen
territories-assigned-on = Zugeteilt am
territories-completed-on = Bearbeitet am
territories-link = Link
territories-none-yet = Noch keine.

## Dauer und Monate

territories-months = { $count ->
    [one] { $months } Monat
   *[other] { $months } Monate
}
territories-duration-years = { $count ->
    [one] { $years } Jahr
   *[other] { $years } Jahre
}

## Regeln und Fehler (theo-core)

territories-error-title-required = Gib dem Gebiet einen Titel oder eine Nummer.
territories-error-title-taken = Es gibt schon ein Gebiet „{ $title }“.
territories-error-link = Der Link beginnt mit https://
territories-error-dnc-address = Jede Nicht-besuchen-Adresse braucht eine Adresse.
territories-error-dnc-date = Ein Datum ist ungültig.
territories-error-tag-name = Gib einen Namen ein.
territories-error-tag-taken = „{ $name }“ gibt es schon.
territories-error-territory-gone = Dieses Gebiet gibt es nicht mehr.
territories-error-not-publisher = Wähle einen Verkündiger. Bibelschüler und Besucher können kein Gebiet bekommen.
territories-error-assigned-date = Das Zuteilungsdatum ist ungültig.
territories-error-assigned-future = Das Zuteilungsdatum liegt in der Zukunft.
territories-error-completed-date = Das Bearbeitungsdatum ist ungültig.
territories-error-completed-before = Es kann nicht vor der Zuteilung bearbeitet sein.
territories-error-completed-future = Das Bearbeitungsdatum liegt in der Zukunft.
territories-error-already-assigned = Das Gebiet ist schon zugeteilt. Nimm es zuerst zurück.
territories-error-overlap = Es überschneidet sich mit einer anderen Zuteilung dieses Gebiets im Verzeichnis.
territories-error-assignment-gone = Diese Zuteilung gibt es nicht mehr.
territories-error-import-empty = Die Datei enthält keine Flächen, Linien oder Punkte.
territories-error-import-geojson = Die Datei ist kein gültiges GeoJSON.

## Kartenanbieter

territories-provider-esri = Esri-Satellit
territories-provider-osm-description = Die Standardkarte, mit Hausnummern beim Hineinzoomen.
territories-provider-topo-description = Höhenlinien und Wege, für ländliche Gebiete. Bis Zoomstufe 17.
territories-provider-esri-description = Luftbilder: Gebäude und Gärten, keine Straßennamen.

## Zuteilungsetiketten einer neuen Versammlung

territories-default-label-memorial = Gedächtnismahl-Aktion
territories-default-label-convention = Kongress-Aktion
territories-default-label-special = Sonderaktion

## Gebietskarte (PDF)

territories-card-no-images = Kartenbilder waren nicht verfügbar: nur die Grenze.
territories-card-dnc = NICHT BESUCHEN ({ $count })
territories-card-more = +{ $count } weitere in der App
territories-card-printed = Gedruckt am { $date }

## Seite Gebiete

territories-only-servant-title = Nur für den Gebietsdiener und seine Helfer
territories-only-servant-description = Deine eigenen Gebiete stehen im Widget Meine Gebiete auf der Startseite. Frag einen Administrator, wenn du Zugriff brauchst.
territories-export = Exportieren
territories-export-cards = Gebietskarten
territories-export-cards-description = PDF, eine Seite pro angezeigtem Gebiet, mit Karte
territories-export-registry-pdf = Verzeichnis als PDF
territories-export-registry-pdf-description = Wer jedes Gebiet hatte, das Neueste zuerst
territories-export-registry-docx = Verzeichnis als Word
territories-export-registry-docx-description = Dasselbe, zum Bearbeiten
territories-export-registry-csv = Verzeichnis als CSV
territories-export-registry-csv-description = Für Tabellenkalkulationen
territories-add = Gebiet hinzufügen
territories-page-subtitle = { $congregation } · Wer welches Gebiet hat, die Karten und das Verzeichnis
territories-tab-statistics = Statistik
territories-part-assigned = Zugeteilt ({ $count })
territories-part-assigned-late = Zugeteilt ({ $count } · { $late } überfällig)
territories-part-available = Frei ({ $count })
territories-registry = Verzeichnis
territories-empty-title = Noch keine Gebiete
territories-empty-writer = Füge das erste Gebiet hinzu: einen Titel, seine Fläche auf der Karte und die Nicht-besuchen-Adressen.
territories-empty-reader = Sie erscheinen hier, sobald der Gebietsdiener sie hinzufügt.
territories-search = Titel, Adresse, Verkündiger suchen…
territories-count = { $total ->
    [one] { $shown } von { $total } Gebiet
   *[other] { $shown } von { $total } Gebieten
}
territories-nothing-to-print = Es gibt keine Gebiete zum Drucken.
territories-preparing-cards = { $count ->
    [one] Karte wird vorbereitet…
   *[other] { $count } Karten werden vorbereitet…
}
territories-registry-title = Verzeichnis der Gebietszuteilungen
territories-registry-export-title = { $congregation } · Verzeichnis der Gebietszuteilungen
territories-registry-export-subtitle = Pro Gebiet das Neueste zuerst · { $date }
territories-column-assigned = Zugeteilt
territories-column-completed = Bearbeitet
territories-column-days = Tage

## Zuteilungen

territories-all-assigned-title = Alle Gebiete sind zugeteilt
territories-all-assigned-description = Zurückgegebene Gebiete erscheinen hier.
territories-available-order = Am längsten nicht bearbeitete zuerst.
territories-none-assigned-title = Kein Gebiet ist zugeteilt
territories-none-assigned-description = Teile eines unter Frei zu.
territories-registry-help = Eine Spalte pro Gebiet, das Neueste zuerst. Blau: jetzt zugeteilt. Rot: überfällig.
territories-add-past-assignment = Frühere Zuteilung hinzufügen
territories-view-list = Liste
territories-view-map = Karte
territories-no-match-title = Kein Gebiet passt
territories-no-match-description = Ändere die Suche oder die Filter.
territories-map-legend = Grün: frei. Blau: zugeteilt. Rot: überfällig. Tippe auf ein Gebiet, um es zu öffnen.
territories-no-area = Keine Fläche auf der Karte
territories-choose-publisher-error = Wähle einen Verkündiger.
territories-assigned-toast = Gebiet zugeteilt.
territories-assign-title = Gebiet { $title } zuteilen
territories-assign = Zuteilen
territories-dnc-remind = Erinnere den Verkündiger daran: Sie stehen auf der Gebietsseite und auf der Karte.
territories-completed-toast = Gebiet bearbeitet. Es ist wieder frei.
territories-has-it-since = { $name } hat es seit { $date } ({ $duration }).
territories-completed = Bearbeitet
territories-completed-help = Wann der Verkündiger es bearbeitet zurückgegeben hat. Dann ist es wieder frei.
territories-correct-assignment = Diese Zuteilung korrigieren
territories-choose-territory = Gebiet wählen
territories-choose-both = Wähle das Gebiet und den Verkündiger.
territories-registry-saved = Verzeichnis gespeichert.
territories-correct-title = Zuteilung korrigieren
territories-assignment-dialog-description = Für Fehler, oder um das Verzeichnis auf Papier in die App zu übertragen.
territories-completed-empty-help = Leer: noch zugeteilt.
territories-delete-line-title = Diese Zeile des Verzeichnisses löschen?
territories-delete-line-message = Nur bei einem Fehler. Wenn das Gebiet zurückkam, markiere es stattdessen als bearbeitet.
territories-line-deleted = Zeile gelöscht.

## Statistik ($period: last12, last24 oder all)

territories-stats-last-12 = Letzte 12 Monate
territories-stats-last-24 = Letzte 24 Monate
territories-stats-assigned-available = { $assigned } zugeteilt · { $available } frei
territories-stats-over-days = über { $days } Tage
territories-stats-average = Durchschnittliche Zuteilungsdauer
territories-stats-completed-in-period = { $period ->
    [last12] { $count } bearbeitet in den letzten 12 Monaten
    [last24] { $count } bearbeitet in den letzten 24 Monaten
   *[all] { $count } bearbeitet seit Beginn
}
territories-stats-covered = Abgedeckt
territories-stats-covered-in-period = { $period ->
    [last12] { $covered } von { $total } bearbeitet in den letzten 12 Monaten
    [last24] { $covered } von { $total } bearbeitet in den letzten 24 Monaten
   *[all] { $covered } von { $total } bearbeitet seit Beginn
}
territories-stats-per-category = Gebiete pro Kategorie
territories-stats-no-categories = Noch keine Kategorien. Füge sie in den Einstellungen hinzu.
territories-stats-per-label = Gebiete pro Etikett
territories-stats-no-labels = Noch keine Etiketten. Füge sie in den Einstellungen hinzu.
territories-stats-not-worked = Am längsten nicht bearbeitet
territories-stats-per-assignment-label = Zuteilungen pro Etikett
territories-stats-no-assignment-labels = Keine Zuteilungsetiketten. Füge sie in den Einstellungen hinzu.
territories-stats-given-out = { $period ->
    [last12] In den letzten 12 Monaten ausgegebene Gebiete, nach Etikett.
    [last24] In den letzten 24 Monaten ausgegebene Gebiete, nach Etikett.
   *[all] Seit Beginn ausgegebene Gebiete, nach Etikett.
}
territories-stats-per-publisher = Pro Verkündiger
territories-stats-nobody = { $period ->
    [last12] In den letzten 12 Monaten hatte niemand ein Gebiet.
    [last24] In den letzten 24 Monaten hatte niemand ein Gebiet.
   *[all] Seit Beginn hatte niemand ein Gebiet.
}
territories-stats-per-publisher-help = { $period ->
    [last12] Bearbeitet in den letzten 12 Monaten, und wie viele sie jetzt haben.
    [last24] Bearbeitet in den letzten 24 Monaten, und wie viele sie jetzt haben.
   *[all] Bearbeitet seit Beginn, und wie viele sie jetzt haben.
}
territories-stats-done = { $count } bearbeitet
territories-stats-has-now = hat jetzt { $count }

## Ein Gebiet

territories-not-available-title = Dieses Gebiet ist nicht verfügbar
territories-not-available-description = Es wurde gelöscht oder ist dir nicht zugeteilt.
territories-directions = Route
territories-card-pdf = Karte (PDF)
territories-dnc-title = Nicht besuchen ({ $count })
territories-no-map-title = Noch keine Karte
territories-no-map-writer = Bearbeite das Gebiet, um seine Fläche zu zeichnen.
territories-no-map-reader = Der Gebietsdiener hat es noch nicht gezeichnet.
territories-view-saved = Das ist jetzt die Standardansicht der Karte.
territories-no-description = Keine Beschreibung.
territories-markers = Markierungen: { $list }
territories-completed-ellipsis = Bearbeitet…
territories-available-sentence = Frei.
territories-assign-ellipsis = Zuteilen…

## Editor

territories-only-servant-edit-title = Nur der Gebietsdiener kann Gebiete ändern
territories-ask-write-access = Frag einen Administrator nach Schreibzugriff auf Gebiete.
territories-not-found-page = Gebiet nicht gefunden
territories-not-found-title = Dieses Gebiet gibt es nicht
territories-not-found-description = Es wurde vielleicht gelöscht.
territories-saved = Gebiet gespeichert.
territories-added = Gebiet hinzugefügt.
territories-shape-counts = { $areas ->
    [one] { $areas } Fläche
   *[other] { $areas } Flächen
} · { $lines ->
    [one] { $lines } Linie
   *[other] { $lines } Linien
} · { $markers ->
    [one] { $markers } Markierung
   *[other] { $markers } Markierungen
}
territories-edit-title = Gebiet { $title } bearbeiten
territories-new-title = Neues Gebiet
territories-editor-subtitle = Der Titel, die Fläche auf der Karte und was Verkündiger wissen müssen
territories-title-field = Titel oder Nummer
territories-title-help = Eindeutig in der Versammlung, zum Beispiel 12 oder Altstadt 3.
territories-title-placeholder = Zum Beispiel: 12
territories-no-labels = Noch keine Etiketten.
territories-description-placeholder = Zum Beispiel: am besten samstags vormittags; an der Schule parken.
territories-link-help = Optional, zum Beispiel das Gebiet in einer anderen App.
territories-map = Karte
territories-draw-help = Zeichne die Fläche mit dem Flächenwerkzeug (mehrere Flächen sind möglich), Linien für Grenzen wie „nur diese Straßenseite“ und Markierungen für nützliche Punkte. Andere Gebiete erscheinen grau.
territories-default-view-set = Standardansicht festgelegt. Sie wird mit dem Gebiet gespeichert.
territories-default-view-chosen = Standardansicht: gewählt
territories-default-view-fit = Standardansicht: passt sich den Formen an
territories-fit-shapes = An Formen anpassen
territories-import = GeoJSON oder KML importieren
territories-imported = { $count ->
    [one] { $count } Form aus der Datei hinzugefügt.
   *[other] { $count } Formen aus der Datei hinzugefügt.
}
territories-do-not-call = Nicht besuchen
territories-dnc-help = Adressen, die Verkündiger nicht besuchen dürfen. Sie erscheinen rot im Gebiet und auf der Karte.
territories-address-placeholder = Straße, Hausnummer, Wohnung
territories-dnc-since = Seit
territories-remove-address = Diese Adresse entfernen
territories-add-address = Adresse hinzufügen
territories-delete-title = Dieses Gebiet löschen?
territories-delete-message = Seine Karte und seine Zeilen im Verzeichnis werden ebenfalls gelöscht.
territories-deleted = Gebiet gelöscht.

## Kategorien und Etiketten

territories-tags-categories-title = Kategorien der Gebiete
territories-tags-labels-title = Etiketten der Gebiete
territories-tags-assignment-title = Etiketten der Zuteilungen
territories-territories-count = { $count ->
    [one] { $count } Gebiet
   *[other] { $count } Gebiete
}
territories-assignments-count = { $count ->
    [one] { $count } Zuteilung
   *[other] { $count } Zuteilungen
}
territories-tags-category-description = Ein Gebiet hat eine Kategorie, zum Beispiel Geschäfte oder Ländlich.
territories-tags-label-description = Ein Gebiet kann mehrere Etiketten haben, zum Beispiel Mit Aufzug oder Schwer zugänglich.
territories-tags-assignment-description = Setze sie auf eine Zuteilung, zum Beispiel wenn ein Gebiet für die Gedächtnismahl-Aktion ausgegeben wird.
territories-tag-new-category = Neue Kategorie
territories-tag-new-label = Neues Etikett
territories-tag-change-category = Kategorie ändern
territories-tag-change-label = Etikett ändern
territories-tag-placeholder-category = Zum Beispiel: Geschäfte
territories-tag-placeholder-label = Zum Beispiel: Mit Aufzug
territories-tag-placeholder-assignment = Zum Beispiel: Gedächtnismahl-Aktion
territories-colour = Farbe
territories-save = Speichern
territories-add-tag = Hinzufügen
territories-tag-delete-category = Diese Kategorie löschen?
territories-tag-delete-label = Dieses Etikett löschen?
territories-tag-delete-assignment-message = Es wird von jeder Zuteilung entfernt, die es hat.
territories-tag-delete-territory-message = Es wird von jedem Gebiet entfernt, das es hat.

## Einstellungen

territories-settings-only-servant = Nur der Gebietsdiener kann die Einstellungen ändern
territories-settings-subtitle = Gebiete: wann ein Gebiet überfällig ist, die Karte, Kategorien und Etiketten
territories-settings-late-card = Überfällige Gebiete
territories-settings-late-after = Überfällig nach (Tagen)
territories-settings-late-help = Ein Gebiet, das länger als { $days } Tage (etwa { $months }) zugeteilt ist, gilt als überfällig. Üblich sind { $usual } Tage ({ $usual_months }).
territories-settings-show-images = Kartenbilder anzeigen
territories-settings-show-images-off = Aus: Die Flächen werden auf einem schlichten Hintergrund gezeichnet.
territories-settings-provider = Kartenanbieter
territories-settings-provider-help = Welche Karte bei dir am besten funktioniert. Du kannst sie jederzeit ändern.
territories-settings-preview = Vorschau und Startpunkt
territories-settings-preview-help = Neue Gebiete öffnen sich hier. Verschiebe die Karte und drück den Zielknopf, um diese Ansicht zu verwenden.
territories-settings-home-saved = Startpunkt gespeichert.
territories-settings-privacy = Datenschutz: Der Kartenanbieter sieht, welcher Bereich angesehen wird und von welcher Internetadresse. Grenzen, Namen oder Adressen erhält er nie.
territories-settings-categories-text = Eine pro Gebiet. { $list }
territories-settings-manage-categories = Kategorien verwalten
territories-settings-labels-text = Mehrere pro Gebiet. { $list }
territories-settings-manage-labels = Etiketten verwalten
territories-settings-assignment-labels = Zuteilungsetiketten
territories-settings-assignment-labels-text = Für eine Zuteilung, zum Beispiel für eine Aktion. { $list }
territories-settings-manage-assignment-labels = Zuteilungsetiketten verwalten
territories-settings-maps-title = Kartenbilder einschalten?
territories-settings-maps-message = Die Bilder kommen vom Kartenanbieter, den du wählst. Er sieht, welcher Bereich angesehen wird und von welcher Internetadresse, wie jede Website. Grenzen, Namen oder Adressen erhält er nie: Sie bleiben verschlüsselt auf deinen Geräten.
territories-settings-maps-on = Kartenbilder sind eingeschaltet.

## Widgets der Startseite

territories-widget-not-linked = Deine Gebiete erscheinen hier, wenn dein Konto mit deiner Person unter Benutzer verknüpft ist.
territories-widget-none = Du hast gerade kein Gebiet.
territories-widget-more = und { $count } weitere: Mach das Widget höher, um sie zu sehen.
territories-widget-late = { $count ->
    [0] keins überfällig
   *[other] { $count } überfällig
}

## Eigene Aufgaben

territories-tasks-title = Eigene Aufgaben
territories-tasks-subtitle = { $congregation } · Jede andere Aufgabe, und wer sie erledigt
territories-tasks-add = Aufgabe hinzufügen
territories-tasks-search = Nach Aufgabe oder Person suchen
territories-tasks-count = { $total ->
    [one] { $shown } von { $total } Aufgabe
   *[other] { $shown } von { $total } Aufgaben
}
territories-tasks-empty-title = Noch keine eigenen Aufgaben
territories-tasks-no-match = Keine Aufgabe passt
territories-tasks-empty-description = Zum Beispiel die Literaturausgabe, die Konten oder der Garten.
territories-tasks-saved = Aufgabe gespeichert.
territories-tasks-dialog-title = Eigene Aufgabe
territories-tasks-dialog-description = Eine Aufgabe ohne eigene Seite, und die Personen, die sie erledigen.
territories-tasks-name-placeholder = Zum Beispiel: Literaturausgabe
territories-tasks-who = Wer erledigt sie
territories-tasks-chosen = { $count } ausgewählt.
territories-tasks-delete-title = Diese Aufgabe löschen?
territories-tasks-delete-message = Die Aufgabe und ihre Personenliste werden entfernt.
territories-tasks-deleted = Aufgabe gelöscht.
territories-tasks-error-name = Gib einen Namen für die Aufgabe ein.
territories-tasks-error-taken = Es gibt schon eine Aufgabe mit diesem Namen.
territories-tasks-scheduled = An festen Tagen
territories-tasks-scheduled-help = Wähle Tage und Uhrzeiten und ob sie sich wiederholt. Aus: wann immer nötig.
territories-tasks-start-time = Von
territories-tasks-end-time = Bis
territories-tasks-hours-help = Optional: beide Uhrzeiten oder keine.
territories-tasks-repeat = Wiederholung
territories-tasks-repeat-never = Keine Wiederholung
territories-tasks-repeat-weekly = Jede Woche
territories-tasks-repeat-every-two-weeks = Alle 2 Wochen
territories-tasks-repeat-monthly = Jeden Monat
territories-tasks-repeat-yearly = Jedes Jahr
territories-tasks-until = Bis zum
territories-tasks-until-help = Leer: ohne Ende.
territories-tasks-over = Vorbei
territories-tasks-error-first-day = Wähle den ersten Tag.
territories-tasks-error-last-day = Der letzte Tag kann nicht vor dem ersten liegen.
territories-tasks-error-hours = Gib beide Uhrzeiten ein (das Ende nach dem Beginn) oder keine.
territories-tasks-error-until = Das Ende der Wiederholungen kann nicht vor dem ersten Tag liegen.

territories-export-geojson = Karte (GeoJSON)
territories-export-geojson-description = Flächen, Linien und Markierungen der Gebiete, für QGIS, uMap oder andere Karten-Apps.
territories-export-kml = Karte (KML)
territories-export-kml-description = Flächen, Linien und Markierungen der Gebiete, für Google Earth, Google My Maps oder OsmAnd.

# Departments (duties, cleaning, maintenance)
territories-has-none = Zurzeit kein Gebiet
territories-has-count = { $count ->
    [one] Hat 1 Gebiet
   *[other] Hat { $count } Gebiete
}
territories-group-without = Ohne Gebiet
territories-group-with = Haben schon Gebiete
territories-no-publisher-match = Niemand passt zur Suche oder zu den Filtern.
territories-widget-no-permission = Bitte einen Administrator um die Berechtigung „Eigene Gebiete sehen“ (Berechtigungen).
territories-my-subtitle = Die Gebiete, die du gerade hast. Öffne eines, um die Karte und die Adressen zu sehen, die nicht besucht werden sollen.
territories-my-none-help = Wenn dir der Gebietsdiener ein Gebiet gibt, erscheint es hier.
