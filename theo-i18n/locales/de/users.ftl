# users: Deutsch (du, kurze Sätze).

## Alle Benutzer: Liste, Filter und Export

users-all-users = Alle Benutzer
users-all-users-subtitle = { $congregation } · Verkündiger, Bibelschüler und Besucher
users-count = { $total ->
    [one] { $shown } von { $total } Benutzer
   *[other] { $shown } von { $total } Benutzern
}
users-people-of-total = { $total ->
    [one] { $shown } von { $total } Person
   *[other] { $shown } von { $total } Personen
}
users-you = Du
users-add-user = Benutzer hinzufügen
users-empty-title = Noch keine Benutzer
users-empty-description = Füge die Verkündiger, Bibelschüler und Besucher von { $congregation } hinzu.
users-no-match = Kein Benutzer passt
users-card-moved = Weggezogen am { $moved } · gelöscht am { $removed }
users-facet-current = Aktuell
users-facet-not-anointed = Nicht gesalbt
users-facet-consent = Einwilligung
users-facet-consent-yes = Einwilligung erfasst
users-facet-consent-no = Keine Einwilligung erfasst
users-facet-emergency = Notfallkontakt
users-facet-emergency-yes = Hat Notfallkontakte
users-facet-emergency-no = Kein Notfallkontakt
users-facet-no-labels = Keine Etiketten
users-describe-search = Suche: „{ $query }“
users-describe-filter = { $filter }: { $values }
users-describe-or = {" "}oder{" "}
users-list-and = {" "}und{" "}
users-export-note = Exportierte Dateien sind nicht verschlüsselt. Bewahre sie sicher auf und lösche sie, wenn du sie nicht mehr brauchst.
users-export-pdf-help = Zum Drucken oder Teilen
users-export-docx-help = Zum Bearbeiten vor dem Drucken
users-export-csv-help = Alle Felder, für Tabellenkalkulationen
users-export-nothing = Es gibt nichts zu exportieren. Ändere zuerst die Filter.
users-export-subtitle = { $count ->
    [one] { $filters } · { $count } Benutzer · { $date }
   *[other] { $filters } · { $count } Benutzer · { $date }
}

## Weggezogen

users-moved-away-subtitle = Werden nach dem Wegzug 1 Jahr aufbewahrt und dann endgültig gelöscht.
users-moved-away-empty-title = Niemand ist weggezogen
users-moved-away-empty-description = Wenn jemand in eine andere Versammlung zieht, öffne seine Seite und wähle Weggezogen. Er bleibt hier 1 Jahr lang.

## Personenseite

users-not-found-title = Benutzer nicht gefunden
users-not-found-heading = Diesen Benutzer gibt es nicht
users-not-found-description = Er wurde vielleicht gelöscht.
users-new-title = Neuer Benutzer
users-new-subtitle = Füge einen Verkündiger, Bibelschüler oder Besucher hinzu.
users-added = Benutzer hinzugefügt.
users-check-fields = Prüfe die rot markierten Felder.
users-autosave = Änderungen werden automatisch gespeichert.
users-card-personal = Persönliches
users-card-contact = Kontakt
users-card-data-protection = Datenschutz und Notizen
users-choose = Auswählen…
users-birthday = Geburtsdatum
users-age-years = Alter: { $years } Jahre
users-baptised-years = Getauft: { $years } Jahre
users-baptism-date = Taufdatum
users-pioneer-number = Pioniernummer
users-address-line-1 = Adresszeile 1
users-address-line-2 = Adresszeile 2
users-postal-code = Postleitzahl
users-city = Ort
users-consent-date = Einwilligungsdatum
users-consent-date-field = Datum der persönlichen Einwilligung
users-consent-date-help = Das Datum, an dem diese Person zugestimmt hat, dass die Versammlung ihre Daten speichert.
users-notes-help = Nur was die Versammlung braucht. Höchstens 2.000 Zeichen.
users-type-since = Art seit
users-type-since-help = Berichte vor diesem Monat folgen der vorherigen Art: { $previous }.
users-group-help-leads = Auch { $roles } und damit Mitglied dieser Gruppe.
users-lead-overseer-of = Aufseher von { $group }
users-lead-assistant-of = Gehilfe von { $group }
users-group-only-publishers = Nur Verkündiger können in einer Predigtdienstgruppe sein.
users-infirm-help = Kann nicht wie gewohnt in den Predigtdienst gehen, zum Beispiel wegen Alter oder Krankheit. Das Stundenziel gilt dann als erreicht.
users-cleanup-title-existing = Noch nicht gespeichert: Diese Änderung bewirkt auch
users-cleanup-title-new = Beim Speichern
users-not-saved-title = Nicht gespeichert
users-not-saved-text = Korrigiere die rot markierten Felder, um deine Änderungen zu speichern.
users-this-is-you = Das bist du
users-this-is-you-text = Dein Konto ist mit dieser Person verknüpft: Deine Aufgaben und Berichte sind die dieser Person.
users-after-saving = Nach dem Speichern
users-after-saving-cloud = Du kannst Etiketten, Familienbeziehungen und Notfallkontakte hinzufügen und diese Person einladen, damit sie die App nutzen kann.
users-after-saving-local = Du kannst Etiketten, Familienbeziehungen und Notfallkontakte hinzufügen.
users-moved-banner-title = Weggezogen am { $date }
users-moved-banner-text = Theo Manager löscht diese Person und ihren Verlauf am { $date } endgültig. Bis dahin kannst du sie noch bearbeiten oder zurückholen.
users-moved-back = { $name } ist wieder ein aktueller Benutzer. Wähle die Predigtdienstgruppe.

## Wegzug

users-move-title = { $name } ist weggezogen
users-move-description = Die Person verlässt die aktuellen Benutzer und wird 1 Jahr aufbewahrt, dann mit ihrem Verlauf endgültig gelöscht.
users-move-date = Datum des Wegzugs
users-move-date-error = Gib ein Datum ein, das nicht in der Zukunft liegt.
users-move-invite-error = Die Einladung konnte nicht widerrufen werden, daher hat sich nichts geändert: { $error }
users-moved-away-done = Als weggezogen markiert.
users-move-family = Die Familie ist auch weggezogen
users-move-family-help = { $names } ziehen ebenfalls weg und bleiben eine Familie.
users-move-consequences-title = Das ändert sich auch

## Löschen

users-delete-self-title = Du kannst dich nicht selbst löschen
users-delete-self-local = Dies ist eine lokale Versammlung: Du bist ihr einziger Benutzer und kannst dich daher nicht daraus löschen.
users-delete-self-only-admin = Du bist der einzige Administrator. Mache zuerst jemand anderen zum Administrator (Benutzer › Berechtigungen), dann kannst du gehen.
users-delete-self-confirm-title = Dich aus { $congregation } löschen?
users-delete-self-message = Du verlierst deinen Zugang zu { $congregation }: Sie wird aus deinen Versammlungen entfernt. Ein Administrator kann dich erneut einladen.
users-left-congregation = Du hast die Versammlung verlassen.
users-remove-account-first = Entferne zuerst das Konto
users-delete-title = { $name } löschen?
users-delete-message = Die Person verschwindet aus Listen, Filtern und Exporten. Frühere Aufgaben und Berichte behalten ihren Namen. Eine offene Einladung funktioniert nicht mehr.
users-delete-invite-error = Die Einladung konnte nicht widerrufen werden, daher wurde nichts gelöscht: { $error }
users-deleted = { $name } wurde gelöscht.

## Konto und Einladung

users-account = Konto
users-account-none = Kein Konto. Lade die Person ein, damit sie ihre Aufgaben sieht, Abwesenheiten einträgt und ihre Berichte abgibt.
users-remove-account = Konto entfernen
users-remove-account-title = Das Konto von { $name } entfernen?
users-remove-account-description = Die Person kann diese Versammlung nicht mehr öffnen. Ihr Eintrag bleibt in Alle Benutzer.
users-account-removed-full = Konto entfernt. Teile das neue Versammlungspasswort den anderen Mitgliedern mit vollem Zugriff persönlich mit.
users-account-removed = Konto entfernt. Ihre Schlüssel wurden ersetzt.
users-remove-account-keys = Der Server weist die Person sofort ab. Die Schlüssel, die sie hatte, werden ersetzt: Neue Daten verwenden neue Schlüssel, die nur die verbleibenden Mitglieder bekommen. Was schon auf ihren Geräten ist, lässt sich nicht zurückholen.
users-checking-access = Zugriff wird geprüft…
users-full-access-title = Die Person hat vollen Zugriff
users-full-access-text = Sie kennt das Versammlungspasswort, daher wird es auch ersetzt. Notiere das neue jetzt und teile es den anderen Mitgliedern mit vollem Zugriff persönlich mit; sie öffnen die Versammlung weiter mit ihrem Kontopasswort.
users-new-congregation-password = Neues Versammlungspasswort
users-invite-title = { $name } einladen
users-invite-description = Die Person bekommt ein eigenes Konto, das mit diesem Eintrag verknüpft ist.
users-link-copied = Link kopiert.
users-link-copy-failed = Der Link konnte nicht kopiert werden. Markiere ihn und kopiere ihn.
users-create-invitation = Einladung erstellen
users-invitation-created = Einladung erstellt. Sende den Link privat.
users-invite-send-title = Sende diesen Link privat an { $name }
users-invite-send-text = Persönlich oder in einer privaten Nachricht. Er wird nur jetzt angezeigt: Kopiere ihn, bevor du dieses Fenster schließt. Er funktioniert einmal und läuft nach 48 Stunden ab.
users-invite-preset = Was die Person tun darf
users-invite-preset-help = Ein Ausgangspunkt: Du kannst die Berechtigungen nach dem Beitritt ändern, unter Benutzer › Berechtigungen.
users-invite-admin-option = Administrator: voller Zugriff
users-invite-admin-warning = Voller Zugriff: Nach dem Beitritt gibt die Person auch das Versammlungspasswort ein. Sag es ihr persönlich, nie im Link oder in einer Nachricht.
users-invite-member-note = Die Person öffnet die Versammlung mit ihrem eigenen Kontopasswort; sie braucht das Versammlungspasswort nie. Der Link gibt ihr nur die Schlüssel für das, was sie lesen darf.
users-invite-link-note = Der Link funktioniert einmal und läuft nach 48 Stunden ab. Er enthält nie das Versammlungspasswort.
users-invite-cancelled = Die Einladung wurde widerrufen. Ihr Link funktioniert nicht mehr.
users-invite-expired = Einladung abgelaufen
users-invite-expired-text = Der Link ist am { $date } abgelaufen, ohne benutzt zu werden. Widerrufe ihn und erstelle einen neuen.
users-cancel-invite = Einladung widerrufen
users-invited = Eingeladen
users-invite-waiting-until = Wartet auf den Beitritt; der Link funktioniert bis { $date }. Er wurde einmal angezeigt, als er erstellt wurde. Verloren? Widerrufe die Einladung und erstelle eine neue.
users-invite-waiting = Wartet auf den Beitritt. Der Link wurde einmal angezeigt, als er erstellt wurde; er funktioniert einmal und läuft nach 48 Stunden ab. Verloren? Widerrufe die Einladung und erstelle eine neue.
users-invite-send-sample = Sende diesen Link privat, zum Beispiel persönlich oder in einer privaten Nachricht. Er funktioniert einmal und läuft nach 48 Stunden ab.
users-linked = Verknüpft
users-linked-text = Meldet sich als @{ $username } an. Berechtigungen: { $permissions }.
users-edit-permissions = Berechtigungen bearbeiten

## Familie

users-family-member = Familienmitglied
users-choose-person = Person auswählen…
users-relative-error = Wähle eine Person und eine Beziehung.
users-relative-added = Angehöriger hinzugefügt.
users-family-is-head = Familienhaupt.
users-family-of = Familie von { $head }.
users-family-head-changed = Familienhaupt geändert.
users-leave-family = Familie verlassen
users-left-family-new-head = Aus der Familie entfernt. { $name } ist jetzt das Familienhaupt.
users-left-family = Aus der Familie entfernt.
users-no-family = In keiner Familie. Füge einen Angehörigen hinzu, um eine zu beginnen.
users-relative = Angehöriger
users-relative-kind = Dieser Angehörige ist sein/ihr
users-add-relative = Angehörigen hinzufügen
users-relation-father = Vater
users-relation-mother = Mutter
users-relation-spouse = Ehepartner
users-relation-son = Sohn
users-relation-daughter = Tochter
users-relation-brother = Bruder
users-relation-sister = Schwester
users-relation-other = Anderer Angehöriger
users-relation-error-same-person = Wähle eine andere Person.
users-relation-error-gender = { $kind ->
    [father] { $name } kann nicht der Vater sein (prüfe das Geschlecht).
    [mother] { $name } kann nicht die Mutter sein (prüfe das Geschlecht).
    [son] { $name } kann nicht der Sohn sein (prüfe das Geschlecht).
    [daughter] { $name } kann nicht die Tochter sein (prüfe das Geschlecht).
    [brother] { $name } kann nicht der Bruder sein (prüfe das Geschlecht).
    [sister] { $name } kann nicht die Schwester sein (prüfe das Geschlecht).
   *[other] { $name } kann diese Beziehung nicht haben (prüfe das Geschlecht).
}
users-relation-error-exists = Diese beiden Personen haben schon eine Beziehung.
users-relation-error-one-spouse = Eine Person kann nur einen Ehepartner haben.
users-relation-error-other-family = { $name } ist schon in der Familie von { $head }. Entferne die Person zuerst aus dieser Familie.

## Notfallkontakte

users-emergency-contacts = Notfallkontakte
users-emergency-contact = Notfallkontakt
users-no-emergency-contact = Noch kein Notfallkontakt.
users-add-emergency-contact = Notfallkontakt hinzufügen
users-emergency-contact-saved = Notfallkontakt gespeichert.
users-emergency-contact-deleted = Notfallkontakt gelöscht.
users-emergency-contact-description = Jemand, den man anruft, wenn diese Person nicht erreichbar ist oder Hilfe braucht.
users-contact-someone-else = Jemand anderes (unten eingeben)
users-contact-from-family = Aus der Familie
users-contact-from-family-help = Füllt die Angaben aus. Die meisten Notfallkontakte sind nicht in der Versammlung: Gib sie dann unten ein.
users-contact-notes-help = Zum Beispiel, wie sie verwandt sind.
users-contact-delete-title = Diesen Notfallkontakt löschen?
users-contact-delete-message = Der Kontakt wird bei dieser Person entfernt.
users-contact-error-name = Gib Vor- und Nachnamen ein.

## Etiketten

users-labels-none-congregation = Die Versammlung hat noch keine Etiketten.
users-labels-description = Etiketten der Versammlung. Vergib sie an Personen und filtere in Alle Benutzer danach.
users-labels-none = Noch keine Etiketten.
users-labels-count = { $count ->
    [one] { $count } Etikett.
   *[other] { $count } Etiketten.
}
users-label-saved = Etikett gespeichert.
users-label-added = Etikett hinzugefügt.
users-label-deleted = Etikett gelöscht.
users-label-preview = Vorschau
users-label-change = Etikett ändern
users-label-new = Neues Etikett
users-label-placeholder = Zum Beispiel: Braucht eine Mitfahrgelegenheit
users-colour = Farbe
users-label-save = Etikett speichern
users-label-add = Etikett hinzufügen
users-label-delete-title = Dieses Etikett löschen?
users-label-delete-message = Das Etikett wird bei allen entfernt, die es haben.
users-label-error-name-missing = Gib einen Namen für das Etikett ein.
users-label-error-name-taken = Es gibt schon ein Etikett mit diesem Namen.
users-color-gray = Grau
users-color-blue = Blau
users-color-green = Grün
users-color-yellow = Gelb
users-color-red = Rot

## Prüfungen und was eine Änderung auch bewirkt

users-unknown-person = Unbekannte Person
users-error-unknown-person = Unbekannte Person.
users-error-type-since-missing = Wähle den Monat, in dem die Art begann.
users-error-type-since-future = Die Art kann nicht in einem künftigen Monat beginnen.
users-error-first-name = Gib den Vornamen ein.
users-error-last-name = Gib den Nachnamen ein.
users-error-gender = Wähle das Geschlecht.
users-error-email = Gib eine E-Mail-Adresse wie name@example.org ein.
users-error-birthday-invalid = Gib das Geburtsdatum als Datum ein.
users-error-birthday-future = Das Geburtsdatum kann nicht in der Zukunft liegen.
users-error-baptism-date-invalid = Gib das Taufdatum als Datum ein.
users-error-baptism-date-future = Das Taufdatum kann nicht in der Zukunft liegen.
users-error-consent-date-invalid = Gib das Einwilligungsdatum als Datum ein.
users-error-consent-date-future = Das Einwilligungsdatum kann nicht in der Zukunft liegen.
users-error-baptism-before-birthday = Das Taufdatum muss nach dem Geburtsdatum liegen.
users-error-notes-too-long = Notizen dürfen höchstens { $max } Zeichen haben.
users-cleanup-pioneer-number = Die Pioniernummer wird entfernt.
users-cleanup-baptism-date = Das Taufdatum wird entfernt.
users-cleanup-appointment = Die Ernennung wird entfernt (nur für getaufte Brüder).
users-cleanup-infirm = „Krank oder betagt“ wird ausgeschaltet (nur für allgemeine Pioniere, Sonderpioniere und Missionare).
users-cleanup-anointed = „Gesalbt“ wird ausgeschaltet (nur für Getaufte).
users-cleanup-group = Die Person verlässt ihre Predigtdienstgruppe (nur für Verkündiger).
users-cleanup-stop-leading = Die Person ist nicht mehr { $role } (nur für getaufte Brüder).
users-cleanup-privileges = { $count ->
    [one] { $count } Aufgabe wird entfernt: { $names }.
   *[other] { $count } Aufgaben werden entfernt: { $names }.
}
users-consequence-new-head = { $name } wird Familienhaupt.
users-consequence-family-removed = Die Familie hat nur noch ein anderes Mitglied, daher wird die Familie gelöscht.
users-consequence-no-overseer = { $group } hat keinen Gruppenaufseher mehr.
users-consequence-no-assistant = { $group } hat keinen Gruppengehilfen mehr.
users-consequence-leaves-group = { $name } verlässt die Gruppe { $group }.
users-consequence-access-ends = Der App-Zugang zu dieser Versammlung endet, und offene Einladungen werden widerrufen.

## Predigtdienstgruppen (Prüfungen)

users-group-error-name-missing = Gib einen Namen für die Gruppe ein.
users-group-error-name-taken = Eine andere Gruppe hat schon diesen Namen.
users-group-error-same-leader = Der Gehilfe muss eine andere Person sein als der Aufseher.
users-group-error-overseer-not-brother = Nur ein getaufter Bruder kann Aufseher sein.
users-group-error-assistant-not-brother = Nur ein getaufter Bruder kann Gehilfe sein.
users-group-warning-no-overseer = Diese Gruppe hat noch keinen Aufseher.
users-group-warning-no-assistant = Diese Gruppe hat noch keinen Gehilfen.
users-group-warning-not-appointed = { $name } ist weder Ältester noch Dienstamtgehilfe. Diese werden zuerst empfohlen.
users-group-warning-stays-member = { $name } ist Mitglied von { $group } und bleibt dort Mitglied.
users-group-warning-also-leads = { $name } leitet auch { $group }.
users-leaders-other-brothers = Andere getaufte Brüder

# An administrator views the app as someone else (to check permissions).
users-viewing-as-title = Ansicht als { $name }
users-viewing-as = Du siehst die App mit ihren Berechtigungen und Aufgaben. Deine Änderungen werden wie gewohnt gespeichert.

# Users › Elderly care (M-14).
users-care-kind-transport = Fahrdienst
users-care-kind-visit = Besuch
users-care-kind-error-name = Gib der Art der Hilfe einen Namen.
users-care-kind-error-taken = Es gibt schon eine Art der Hilfe mit diesem Namen.
users-care-kind-error-used = Aufgaben verwenden diese Art der Hilfe: Ändere oder lösche sie zuerst.
users-care-error-kind = Wähle eine Art der Hilfe.
users-care-error-person = Wähle, wem geholfen wird.
users-care-error-taken = Diese Person hat schon eine Aufgabe dieser Art: Öffne sie stattdessen.
users-care-error-date = Wähle den Tag.
users-care-error-future = Trage Besuche und Fahrten ein, die stattgefunden haben, keine künftigen.
users-care-error-task = Diese Aufgabe gibt es nicht mehr.
users-care-subtitle = Fahrten zu den Zusammenkünften, Besuche und andere Hilfe für Ältere oder Kranke.
users-care-kind = Art der Hilfe
users-care-kinds = Arten der Hilfe
users-care-kinds-description = Fahrdienst und Besuch sind dabei; füge die andere Hilfe hinzu, die deine Versammlung organisiert.
users-care-add = Hilfe hinzufügen
users-care-search = Nach Person, Helfer oder Notiz suchen
users-care-count = { $shown } von { $total } Aufgaben
users-care-empty-title = Noch keine Hilfe geplant
users-care-no-match = Keine Aufgabe passt
users-care-empty-description = Plane, wer einen älteren Menschen zu den Zusammenkünften fährt oder wer jemanden besucht, der krank ist.
users-care-no-helper = Kein Helfer
users-care-last = Zuletzt: { $date }
users-care-helpers-list = Hilfe von { $names }
users-care-dialog-title = Hilfe
users-care-dialog-description = Eine Art von Hilfe für eine Person: an welchen Tagen und wer helfen kann.
users-care-person = Wem geholfen wird
users-care-person-help = Jemand aus der Versammlung.
users-care-notes = Notizen
users-care-notes-help = Nur Praktisches (Adresse, was mitzubringen ist). Keine Gesundheitsangaben.
users-care-helpers = Nur diese Personen helfen dieser Person
users-care-history = Besuche und Fahrten
users-care-history-empty = Noch keine eingetragen.
users-care-visit-date = Tag
users-care-visit-by = Von
users-care-visit-by-nobody = Keine Angabe
users-care-visit-note = Notiz
users-care-visit-add = Eintragen
users-care-visit-saved = Eingetragen.
users-care-saved = Gespeichert.
users-care-deleted = Gelöscht.
users-care-delete-title = Diese Hilfe löschen?
users-care-delete-message = Ihre Besuche und Fahrten werden auch gelöscht.
users-care-kind-built-in = In der App enthalten
users-care-tasks-count = { $count } Aufgaben
users-care-kind-new = Neue Art der Hilfe
users-care-kind-edit = Hinzufügen oder ändern
users-care-kind-name-help = Leer: ihr eigener Name, in der verwendeten Sprache.
users-care-kind-placeholder = Zum Beispiel: Einkaufen
users-care-kind-saved = Gespeichert.
users-care-kind-delete-title = „{ $name }“ löschen?
users-care-kind-delete-message = Nur möglich, wenn keine Aufgabe sie verwendet.
users-care-helpers-none-for-kind = Noch niemand gibt diese Hilfe: Wähle die Personen hier oder unter Arten der Hilfe.
users-care-helpers-from-kind = Niemand gewählt: Die Einsätze werden mit allen gefüllt, die diese Hilfe geben ({ $names }).
users-care-days = Tage
users-care-days-help = Die Wochentage, an denen die Hilfe gebraucht wird. Monat füllen legt für jeden einen Einsatz an.
users-care-time-help = Zum Beispiel, wann die Fahrt losgeht. Optional.
users-care-per-turn = Helfer pro Einsatz
users-care-kind-helpers = Wer diese Hilfe geben kann
users-care-kind-helpers-help = { $count ->
    [one] 1 Person gewählt. Die Einsätze werden reihum mit ihnen gefüllt.
   *[other] { $count } Personen gewählt. Die Einsätze werden reihum mit ihnen gefüllt.
}
users-care-kind-helpers-count = { $count ->
    [one] 1 Helfer
   *[other] { $count } Helfer
}
users-care-tab-help = Hilfe
users-care-tab-turns = Einsätze
users-care-turn-add = Einsatz hinzufügen
users-care-turns-no-days = Noch keine Hilfe hat Tage. Öffne eine Hilfe und wähle zuerst ihre Tage.
users-care-turns-filled-none = Keine neuen Einsätze: Jeder Tag hat schon einen.
users-care-turns-added = { $count ->
    [one] 1 Einsatz hinzugefügt.
   *[other] { $count } Einsätze hinzugefügt.
}
users-care-turns-helpers-given = { $count ->
    [one] 1 Helfer eingeteilt.
   *[other] { $count } Helfer eingeteilt.
}
users-care-turns-left = { $count ->
    [one] 1 Platz ist leer: Alle sind abwesend oder helfen an dem Tag schon.
   *[other] { $count } Plätze sind leer: Alle sind abwesend oder helfen an dem Tag schon.
}
users-care-turns-unassigned = Die Helfer des Monats wurden entfernt.
users-care-turns-fill-assign-help = Ein Einsatz für jeden Tag jeder Hilfe, dann Helfer reihum.
users-care-turns-fill-help = Ein Einsatz für jeden Tag jeder Hilfe, ohne Helfer.
users-care-turns-assign = Helfer einteilen
users-care-turns-assign-help = Einsätze ohne genug Helfer bekommen welche. Gewählte Helfer bleiben.
users-care-turns-unassign = Helfer entfernen
users-care-turns-unassign-help = Alle Einsätze des Monats verlieren ihre Helfer. Die Einsätze bleiben.
users-care-turns-clear-help = Löscht alle Einsätze des Monats.
users-care-turns-send-message = Die Helfer sehen ihre Einsätze unter Meine Aufgaben und bekommen einen Hinweis auf Änderungen.
users-care-turns-clear-message = Alle Einsätze des Monats werden gelöscht. Schon gesendete bleiben sichtbar, bis du wieder sendest.
users-care-turns-empty-planner = Wähle die Tage jeder Hilfe und nutze dann Monat füllen.
users-care-turns-without = { $count ->
    [one] 1 Einsatz braucht noch einen Helfer.
   *[other] { $count } Einsätze brauchen noch einen Helfer.
}
users-care-turns-calendar-empty = Keine Einsätze in diesem Monat.
users-care-turn-no-helper = Kein Helfer
users-care-turn-title = Einsatz
users-care-turn-description = { $count ->
    [one] Eine Person hilft jedes Mal.
   *[other] { $count } Personen helfen jedes Mal.
}
users-care-turn-task = Hilfe
users-care-turn-helpers = Wer hilft
users-care-turn-helpers-help = { $chosen } von { $wanted } gewählt. Wer diese Hilfe geben kann, steht oben.
users-care-turn-no-tasks = Füge zuerst eine Hilfe hinzu.
users-care-turn-saved = Einsatz gespeichert.
users-care-turn-deleted = Einsatz gelöscht.
users-care-turn-delete-title = Diesen Einsatz löschen?
users-care-turn-delete-message = Wenn er gesendet wurde, sehen die Helfer ihn, bis du wieder sendest.
users-care-turn-removed-help = Gelöscht, aber die Helfer sehen ihn, bis du wieder sendest.
users-care-turn-changed-help = Geändert: Die Helfer sehen die zuletzt gesendete Fassung, bis du wieder sendest.
users-care-fit-busy = Hilft an dem Tag schon
users-care-fit-not-listed = Nicht unter den Helfern dieser Hilfe
users-reset-password-link = Link zum Ändern des Passworts senden
users-reset-password-help = Passwort vergessen? Mit einem Link wählt die Person ein neues und behält ihren Benutzernamen. Er funktioniert einmal, 24 Stunden lang.
users-reset-link-ready = Passwort-Link bereit
users-reset-link-text = Schick ihn nur dieser Person (wer ihn hat, kann das Passwort setzen). Ihr Zugang kommt von selbst zurück, sobald sie sich mit dem neuen Passwort angemeldet hat, während deine App offen ist.
users-care-export-title = Einsätze exportieren
users-care-export-turns-help = Jeder Einsatz der gewählten Monate, mit den Helfern.
users-care-export-csv = Eine Zeile pro Hilfe, für Tabellen
users-care-export-empty = Es gibt keine Hilfe zum Exportieren.
users-care-export-helpers = Helfer
users-care-export-last = Letzter Besuch oder letzte Fahrt
users-care-stat-turns = Einsätze
users-care-stat-sent = gesendete Einsätze
users-care-stat-short = Ohne genug Helfer
users-care-stat-short-help = der gesendeten Einsätze
users-care-stat-helped = Geholfen
users-care-stat-visits = Besuche und Fahrten
users-care-stat-recorded = bei der Hilfe eingetragen
users-care-stat-per-helper = Einsätze pro Helfer
users-care-stat-per-kind = Einsätze pro Art der Hilfe
users-care-stat-per-person = Einsätze pro unterstützter Person
users-care-stat-nobody = Noch niemand hilft: Wähle die Helfer unter Arten der Hilfe.
users-care-stat-none = In diesem Zeitraum wurden keine Einsätze gesendet.
users-care-turns-count = { $count ->
    [one] 1 Einsatz
   *[other] { $count } Einsätze
}
users-alias = Aliasname
users-alias-help = Wird in der App statt des Namens gezeigt, zum Beispiel „Mike Brown“. Berichte verwenden ihn auch, außer die Versammlung schaltet das aus (Standardanzeige).
