# meetings : textes en français. Les ids commencent par "meetings-".

## Sections et types de parties (termes officiels, voir le glossaire)

meetings-section-treasures = Joyaux de la Parole de Dieu
meetings-section-ministry = Applique-toi au ministère
meetings-section-living = Vie chrétienne

meetings-kind-treasures-talk = Discours (Joyaux)
meetings-kind-spiritual-gems = Perles spirituelles
meetings-kind-bible-reading = Lecture de la Bible
meetings-kind-starting-conversation = Engage la conversation
meetings-kind-following-up = Entretiens l’intérêt
meetings-kind-making-disciples = Fais des disciples
meetings-kind-explaining-beliefs = Explique tes croyances
meetings-kind-student-talk = Exposé
meetings-kind-discussion = Discussion sur la prédication
meetings-kind-living = Partie Vie chrétienne
meetings-kind-bible-study = Étude biblique de l’assemblée
meetings-kind-other = Autre partie

## Rôles

meetings-part = Partie
meetings-role-assistant = Interlocuteur
meetings-role-reader = Lecteur
meetings-role-aux-counselor = Conseiller de la salle annexe
meetings-opening-prayer = Prière d’ouverture
meetings-closing-prayer = Prière de conclusion
meetings-role-part-assistant = { $part } · interlocuteur
meetings-role-part-reader = { $part } · lecteur
meetings-role-part-aux = { $part } · salle annexe
meetings-role-part-aux-assistant = { $part } · interlocuteur · salle annexe
meetings-slot-aux-counselor = Conseiller salle annexe
meetings-slot-conductor = Conducteur
meetings-slot-student = Élève
meetings-slot-speaker = Orateur
meetings-slot-aux = Salle annexe
meetings-slot-aux-assistant = Interlocuteur annexe
meetings-aux-classroom = Salle annexe

## Réunion de semaine : erreurs

meetings-error-minutes = Indiquez les minutes, par exemple 5.
meetings-error-minutes-range = Une partie dure de 1 à 120 minutes.
meetings-error-no-plan = Cette semaine n’a pas encore de programme.
meetings-error-part-title = Donnez un titre à la partie.
meetings-error-section-gone = Cette section n’existe plus.
meetings-error-section-title = Donnez un titre à la section.

## Réunion de semaine : page

meetings-midweek-subtitle = { $congregation } · Vie et ministère chrétiens
meetings-no-access = Vous n’avez pas accès à la réunion de semaine
meetings-no-access-help = Vos propres parties sont dans Mes attributions, sur la page d’accueil.
meetings-statistics = Statistiques
meetings-status-sent = Envoyé
meetings-status-not-sent = Non envoyé
meetings-status-changed = Modifié · non envoyé
meetings-plan-updated = { $count ->
    [one] Programme mis à jour depuis le cahier (1 semaine).
   *[other] Programme mis à jour depuis le cahier ({ $count } semaines).
}
meetings-fill-partial = { $filled ->
    [one] 1 place attribuée.
   *[other] { $filled } places attribuées.
} { $left } encore vides : personne ne convient.
meetings-fill-nothing = Chaque place a déjà quelqu’un.
meetings-fill-done = { $filled ->
    [one] 1 place attribuée.
   *[other] { $filled } places attribuées.
}
meetings-cleared = Attributions effacées.
meetings-getting-plan = Récupération du programme…
meetings-autofill = Remplir
meetings-fill-month = Remplir le mois
meetings-fill-week = Remplir cette semaine
meetings-fill-help = Le meilleur candidat pour chaque place vide
meetings-clear-month = Vider le mois
meetings-clear-week = Vider cette semaine
meetings-clear-help = Vide toutes les places
meetings-send = Envoyer
meetings-send-count = Envoyer ({ $count })
meetings-send-month-title = Envoyer { $month } ?
meetings-send-week-title = Envoyer cette semaine ?
meetings-send-message = Tous ceux qui peuvent voir la réunion de semaine voient les attributions telles qu’elles sont maintenant, et seules les personnes dont les parties sont nouvelles, modifiées ou retirées reçoivent un avis.
meetings-weeks-sent = { $count ->
    [one] 1 semaine envoyée.
   *[other] { $count } semaines envoyées.
}
meetings-settings-title = Paramètres de la réunion de semaine
meetings-aux-classroom-help = Une deuxième salle pour la lecture de la Bible et les parties des élèves, avec son propre conseiller. Les nouvelles semaines l’utilisent ; chaque semaine peut la désactiver.

## Cahier

meetings-workbook-week-missing = Cette semaine n’est pas encore dans les cahiers.
meetings-workbook-not-on-device = Cahier absent de cet appareil
meetings-workbook-error-invalid = Le fichier n’est pas un EPUB valide.
meetings-workbook-error-too-big = Le fichier est trop volumineux pour un cahier.
meetings-workbook-error-compression = L’EPUB utilise une compression que l’application ne sait pas lire.
meetings-workbook-error-no-contents = L’EPUB n’a pas de table des matières.
meetings-workbook-error-no-weeks = Aucune semaine de réunion trouvée. S’agit-il bien d’un Cahier pour la réunion Vie et ministère ?
meetings-workbook-error-unreachable = Impossible de joindre jw.org : { $error }
meetings-workbook-error-not-available = Ce cahier n’est pas encore disponible dans cette langue.
meetings-workbook-error-browser = Les navigateurs ne peuvent pas télécharger le cahier eux-mêmes.
meetings-workbook-error-download = Le cahier n’a pas pu être téléchargé : { $error }

## Semaine

meetings-away-that-day = Absent ce jour-là
meetings-no-plan = Pas encore de programme pour cette semaine
meetings-no-plan-help-planner = Obtenez le cahier ci-dessus, ou planifiez la semaine à la main.
meetings-no-plan-help = Il apparaîtra ici quand les responsables l’auront préparé.
meetings-plan-by-hand = Préparer cette semaine à la main
meetings-not-sent-yet = Pas encore envoyé
meetings-not-sent-yet-short = Pas encore envoyé.
meetings-not-sent-yet-help = Les attributions de cette semaine apparaissent ici quand elles sont envoyées.
meetings-time-minutes = { $time } · { $minutes } min
meetings-time-minutes-counsel = { $time } · { $minutes } min + { $counsel } de conseil
meetings-span-minutes = { $from } – { $to } · { $minutes } min
meetings-places-filled = { $filled } places sur { $places }
meetings-event-no-meeting = Il n’y a normalement pas de réunion de semaine cette semaine. Activez « Pas de réunion cette semaine ».
meetings-event-in-week = Cet évènement a lieu la semaine de la réunion.
meetings-reading-not-set = Lecture de la Bible non indiquée
meetings-songs-list = { " · " }Cantiques { $songs }
meetings-reading-and-songs = Lecture et cantiques
meetings-reading-and-songs-title = Lecture de la Bible et cantiques
meetings-no-meeting = Pas de réunion
meetings-no-meeting-week = Pas de réunion cette semaine
meetings-no-meeting-week-help = Par exemple une semaine d’assemblée.
meetings-aux-this-week = Salle annexe cette semaine
meetings-aux-this-week-help = La lecture de la Bible et les parties des élèves sont présentées dans les deux salles.
meetings-nothing-to-assign = Rien à attribuer.
meetings-opening = Ouverture
meetings-closing = Conclusion
meetings-chairman-help = Préside toute la réunion.
meetings-opening-comments = Paroles d’introduction
meetings-concluding-comments = Paroles de conclusion
meetings-by-the-chairman = Par le président.
meetings-section-up = Monter la section
meetings-section-down = Descendre la section
meetings-no-parts = Aucune partie.
meetings-add-part = Ajouter une partie
meetings-edit-part = Modifier la partie
meetings-delete-section = Supprimer la section
meetings-add-section = Ajouter une section
meetings-add-section-help = Par exemple pour la visite du responsable de circonscription.
meetings-section-added = Section ajoutée.
meetings-delete-section-title = Supprimer cette section ?
meetings-delete-section-message = Ses parties et leurs attributions sont supprimées de cette semaine.
meetings-opening-song = Cantique d’ouverture
meetings-middle-song = Cantique du milieu
meetings-closing-song = Cantique de conclusion

## Choisir une personne

meetings-ago-this-week = cette semaine
meetings-ago-weeks = { $count ->
    [one] il y a 1 semaine
   *[other] il y a { $count } semaines
}
meetings-ago-months = { $count ->
    [one] il y a 1 mois
   *[other] il y a { $count } mois
}
meetings-last-this-part = Cette partie { $when }
meetings-never-this-part = N’a jamais eu cette partie
meetings-last-any-part = une partie { $when }
meetings-never-any-part = jamais de partie
meetings-away = Absent
meetings-also = Aussi : { $role }
meetings-group-available = Disponibles
meetings-group-busy = A déjà une partie cette semaine
meetings-choose-help = { $day } · Ceux qui attendent depuis le plus longtemps d’abord.
meetings-choose-nobody = Personne n’a le privilège pour cette partie. Attribuez-le dans Utilisateurs › Privilèges.

## Dialogue de la partie

meetings-part-saved = Partie enregistrée.
meetings-part-deleted = Partie supprimée.
meetings-part-help = Les modifications sont conservées quand le cahier est actualisé.
meetings-part-kind = Type
meetings-part-kind-help = Détermine qui peut l’avoir.

## Mois et statistiques

meetings-no-plan-yet = Pas encore de programme.
meetings-open-week = Ouvrir la semaine
meetings-last-months = { $count } derniers mois
meetings-stat-planned-weeks = semaines programmées
meetings-stat-places-filled = Places attribuées
meetings-stat-had-part = Ont eu une partie
meetings-stat-with-privilege = avec un privilège
meetings-stat-parts-per-person = Parties par personne
meetings-stat-on-average = en moyenne
meetings-stat-per-person = Attributions par personne
meetings-stat-nobody = Personne n’a encore de privilège pour la réunion de semaine.
meetings-parts-count = { $count ->
    [one] 1 partie
   *[other] { $count } parties
}
meetings-stat-longest = Le plus longtemps sans partie
meetings-last-part = Dernière partie { $when }
meetings-never-part = N’a jamais eu de partie
meetings-stat-by-kind = Parties par type

## Exporter

meetings-export-song-opening-prayer = Cantique { $number } · prière d’ouverture
meetings-export-song-closing-prayer = Cantique { $number } · prière de conclusion
meetings-export-part = { $number }. { $title } ({ $minutes } min)
meetings-export-assigned = Attribué à
meetings-export-second = Interlocuteur ou lecteur
meetings-export-as-sent = { $range } · tel qu’envoyé
meetings-export-count = { $count ->
    [one] 1 réunion.
   *[other] { $count } réunions.
}
meetings-export-empty = Il n’y a aucune réunion à exporter pour ces mois.
meetings-export-title = Exporter la réunion de semaine
meetings-export-help = Toutes les réunions des mois choisis, une ligne par partie, avec l’heure et qui l’a.
meetings-export-how-many = Nombre de mois

## La réunion de cette semaine (accueil)

meetings-day-no-meeting = { $day } · pas de réunion
meetings-line-part-aux = { $number }. { $title } · salle annexe

## Réunion de week-end

meetings-weekend-hospitality = Hospitalité
meetings-weekend-interpreter = Interprète
meetings-weekend-bilingual = Assemblée bilingue
meetings-weekend-bilingual-help = Le discours public a un interprète (privilège Interprète).
meetings-weekend-wt-conductor = Conducteur de l’Étude de La Tour de Garde
meetings-weekend-wt-reader = Lecteur de La Tour de Garde
meetings-weekend-talk-number = Discours public { $number }
meetings-weekend-talk-and-prayer = Discours public et prière de conclusion
meetings-weekend-talk-number-and-prayer = Discours public { $number } et prière de conclusion
meetings-weekend-chairman-and-prayer = Président et prière d’ouverture
meetings-outgoing-talk = Discours à l’extérieur
meetings-circuit-overseer = Responsable de circonscription
meetings-talk-number = Discours { $number }
meetings-talk-not-chosen = Discours non choisi
meetings-talk-no-speaker = { $talk } · pas encore d’orateur
meetings-error-not-a-speaker = Ce frère ne prononce pas de discours publics.
meetings-error-choose-visiting-speaker = Choisissez un orateur visiteur dans la liste.
meetings-error-not-talk-number = { $number } n’est pas un numéro de discours.
meetings-error-add-week-first = Ajoutez d’abord la semaine.
meetings-error-co-gives-talk = Le responsable de circonscription prononce le discours cette semaine.

## Discours publics

meetings-error-not-talk-numbers = Ce ne sont pas des numéros de discours : { $list }.
meetings-error-congregation-name = Indiquez le nom de l’assemblée.
meetings-error-congregation-exists = Il existe déjà une assemblée avec ce nom.
meetings-error-not-email = « { $email } » n’est pas une adresse e-mail.
meetings-error-congregation-has-speakers = Déplacez ou supprimez d’abord les orateurs de cette assemblée.
meetings-error-congregation-has-talks = Cette assemblée a des discours à l’extérieur. Supprimez-les d’abord.
meetings-error-speaker-name = Indiquez le prénom et le nom de l’orateur.
meetings-error-speaker-congregation = Choisissez l’assemblée de l’orateur.
meetings-error-speaker-privilege = Seuls les frères qui ont le privilège du discours public prononcent des discours publics.
meetings-unknown-person = Personne inconnue
meetings-unknown-speaker = Orateur inconnu
meetings-warning-talk-not-in-use = Le discours { $number } est marqué comme non utilisé.
meetings-warning-talk-not-in-list = Le discours { $number } n’est pas dans la liste de l’orateur.
meetings-warning-talk-repeated = Le discours { $number } est aussi prononcé la semaine du { $week }.
meetings-error-talk-date = Indiquez la date du discours.
meetings-error-choose-speaker = Choisissez l’orateur.
meetings-error-not-outgoing-speaker = Ce frère ne prononce pas de discours publics dans d’autres assemblées.
meetings-error-choose-congregation = Choisissez l’assemblée.
meetings-error-time = Indiquez l’heure au format HH:MM.
meetings-warning-speaker-away = L’orateur a une absence ce jour-là.
meetings-warning-speaker-weekend-part = L’orateur a une partie à la réunion de week-end ici cette semaine-là.
meetings-warning-outgoing-per-month = L’orateur a { $count } discours à l’extérieur ce mois-ci.
meetings-outgoing-title = Discours public à { $congregation }
meetings-outgoing-title-time = Discours public à { $congregation } à { $time }
meetings-outgoing-title-talk = Discours public à { $congregation }, discours { $number }
meetings-outgoing-title-time-talk = Discours public à { $congregation } à { $time }, discours { $number }

## Assistance aux réunions

meetings-attendance-title = Assistance aux réunions
meetings-attendance-subtitle = { $congregation } · Combien assistent à chaque réunion, mois par mois
meetings-attendance-csv-help = Le relevé annuel, pour les tableurs
meetings-attendance-months = Mois
meetings-attendance-service-year = Année de service { $year }
meetings-attendance-delta = { $diff } par rapport à { $against }
meetings-attendance-col-midweek-meetings = Réunions de semaine
meetings-attendance-col-midweek-total = Total semaine
meetings-attendance-col-midweek-average = Moyenne semaine
meetings-attendance-col-weekend-meetings = Réunions de week-end
meetings-attendance-col-weekend-total = Total week-end
meetings-attendance-col-weekend-average = Moyenne week-end
meetings-attendance-nothing-entered = Rien de saisi pour l’instant
meetings-attendance-month-average = Moyenne : semaine { $midweek } · week-end { $weekend }
meetings-attendance-not-entered = Non saisi
meetings-meetings-count = { $count ->
    [one] 1 réunion
   *[other] { $count } réunions
}
meetings-attendance-empty-year = Aucune assistance pour cette année de service
meetings-attendance-empty-year-help = Saisissez l’assistance d’un mois dans l’onglet Mois.
meetings-attendance-peak-week = { $meeting } · { $month }, semaine { $week }
meetings-attendance-both-averages = Semaine { $midweek } · week-end { $weekend }
meetings-attendance-midweek-average = Réunion de semaine (moyenne)
meetings-attendance-weekend-average = Réunion de week-end (moyenne)
meetings-attendance-highest = Assistance la plus élevée
meetings-attendance-vs-publishers = Moyenne du week-end par rapport aux proclamateurs
meetings-publishers-count = { $count ->
    [one] 1 proclamateur
   *[other] { $count } proclamateurs
}
meetings-attendance-per-month = Assistance moyenne par mois
meetings-attendance-ranked = Mois selon l’assistance moyenne
meetings-attendance-ranked-help = Les deux réunions ensemble, de la plus élevée à la plus basse.
meetings-attendance-highlights = Points marquants
meetings-attendance-best-month = Meilleur mois : { $month }
meetings-attendance-lowest-month = Mois le plus bas : { $month }
meetings-attendance-average-detail = Moyenne { $average } · { $detail }
meetings-attendance-more-weekend = { $count ->
    [one] 1 personne de plus à la réunion de week-end
   *[other] { $count } personnes de plus à la réunion de week-end
}
meetings-attendance-fewer-weekend = { $count ->
    [one] 1 personne de moins à la réunion de week-end
   *[other] { $count } personnes de moins à la réunion de week-end
}
meetings-attendance-gap-percent = { $percent } par rapport à la réunion de semaine, en moyenne
meetings-attendance-recorded = { $count ->
    [one] 1 réunion enregistrée
   *[other] { $count } réunions enregistrées
}
meetings-attendance-recorded-detail = { $midweek } en semaine, { $weekend } le week-end · { $people } personnes au total
meetings-attendance-yearly-record = Relevé annuel
meetings-attendance-caption = Assistance aux réunions, année de service { $year }
meetings-attendance-month-not-found = Mois introuvable
meetings-attendance-no-record = Il n’y a pas de relevé pour ce mois
meetings-attendance-no-record-help = Choisissez un mois dans la liste.
meetings-attendance-week-n = Semaine { $number }
meetings-attendance-card = Assistance
meetings-attendance-help = Comptez toutes les personnes présentes à chaque réunion, sur place et en visioconférence ensemble. Laissez une semaine vide s’il n’y a pas eu de réunion (par exemple pendant une assemblée).
meetings-attendance-autosave = Les modifications sont enregistrées automatiquement.

# Weekend meeting page
meetings-weekend-subtitle = { $congregation } · Discours public et Étude de La Tour de Garde
meetings-weekend-settings-title = Réglages de la réunion du week-end
meetings-weekend-chairman-prays = Le président fait la prière d’ouverture
meetings-weekend-chairman-prays-help = Pas d’attribution à part pour la prière d’ouverture.
meetings-weekend-chairman-prays-short = Fait aussi la prière d’ouverture
meetings-weekend-speaker-prays = Un orateur local fait la prière de conclusion
meetings-weekend-speaker-prays-help = Avec un orateur de l’assemblée, pas d’attribution à part pour la prière de conclusion. Un orateur visiteur ou le responsable de circonscription la laisse toujours.
meetings-weekend-speaker-prays-short = L’orateur fait aussi la prière de conclusion
meetings-weekend-by-the-speaker = Par l’orateur
meetings-weekend-fill-help = Le meilleur candidat pour chaque attribution vide (pas l’orateur : les discours se règlent avec les orateurs)
meetings-weekend-clear-help = Vider toutes les attributions ; les discours publics restent
meetings-weekend-send-message = Tous ceux qui peuvent voir la réunion du week-end voient les attributions telles qu’elles sont maintenant, et seules les personnes dont les attributions sont nouvelles, changées ou retirées reçoivent un avis.
meetings-weekend-no-plan-help-planner = Planifiez la semaine pour choisir l’orateur et remplir les attributions, ou remplissez un mois entier d’un coup.
meetings-weekend-plan-week = Planifier cette semaine
meetings-weekend-event-no-meeting = Il n’y a généralement pas de réunion du week-end cette semaine. Activez « Pas de réunion cette semaine ».
meetings-weekend-event-co-visit = Le responsable de circonscription visite cette semaine : activez sa visite ; il présente le discours public.
meetings-weekend-co-visit = Visite du responsable de circonscription
meetings-weekend-co-visit-help = Il présente le discours public et un discours de service après une Étude de La Tour de Garde plus courte.
meetings-weekend-co-talk = Discours public du responsable de circonscription
meetings-weekend-co-service-talk = Discours de service du responsable de circonscription
meetings-weekend-songs-and-study = Cantiques et article d’étude
meetings-weekend-wt-not-set = Article d’étude non choisi
meetings-weekend-wt-article = La Tour de Garde { $issue } · article d’étude { $article }
meetings-weekend-wt-study = Étude de La Tour de Garde
meetings-weekend-wt-issue = Numéro de La Tour de Garde
meetings-weekend-wt-issue-help = Le mois de l’édition d’étude, au format AAAA-MM.
meetings-weekend-wt-article-number = Article d’étude
meetings-weekend-note = Note pour les planificateurs
meetings-weekend-note-help = Seuls les planificateurs la voient.
meetings-weekend-conductor = Conducteur
meetings-weekend-reader = Lecteur
meetings-weekend-edit-talk = Discours et orateur
meetings-weekend-talk-help = Qui présente le discours et son numéro. Les titres ne sont pas enregistrés.
meetings-weekend-speaker = Orateur
meetings-weekend-speaker-none = Pas encore
meetings-weekend-speaker-local = De l’assemblée
meetings-weekend-speaker-visiting = Orateur visiteur
meetings-weekend-choose-speaker = Choisissez l’orateur
meetings-weekend-no-visiting-speakers = Il n’y a pas encore d’orateurs visiteurs. On les ajoute dans Discours publics.
meetings-weekend-talk-number-label = Numéro du discours
meetings-weekend-talk-number-help = Le numéro du plan (1–999).
meetings-weekend-gives-talks = Présente les discours { $talks }.
meetings-weekend-hospitality-help = Qui s’occupe de l’orateur visiteur (privilège Hospitalité).
meetings-weekend-talk-saved = Discours public enregistré.
meetings-weekend-stat-had-place = Ont eu une attribution
meetings-weekend-stat-talks = Discours publics
meetings-weekend-stat-talks-split = { $local } locaux · { $visiting } visiteurs
meetings-weekend-stat-nobody = Personne n’a encore de privilège de la réunion du week-end.
meetings-weekend-places-count = { $count ->
    [one] 1 attribution
   *[other] { $count } attributions
}
meetings-weekend-prayers = Prières
meetings-weekend-export-title = Exporter la réunion du week-end
meetings-weekend-export-help = Chaque réunion des mois choisis, une ligne par réunion, avec le discours et qui a chaque attribution.
meetings-weekend-study-not-found = Aucun article d’étude n’a été trouvé dans ce fichier.
meetings-talk-number-title = N° { $number } · { $title }
meetings-weekend-study-getting = Récupération des articles d’étude…
meetings-weekend-study-updated = { $count ->
    [one] 1 semaine avec son étude.
   *[other] { $count } semaines avec leur étude.
}
meetings-weekend-study-not-available = L’édition d’étude n’est pas encore disponible pour cette semaine.
meetings-weekend-main-conductor = Conducteur principal de La Tour de Garde
meetings-weekend-main-conductor-help = Il conduit chaque semaine ; les autres ayant le privilège sont auxiliaires (quand il est absent ou occupé).
meetings-weekend-no-main-conductor = Aucun (à tour de rôle)
meetings-weekend-speaker-prays-week = L’orateur fait la prière de conclusion
meetings-weekend-speaker-prays-week-help = Seulement s’il dit qu’il reste ; sinon, un autre frère est désigné.
meetings-talks-subtitle = { $congregation } · les plans de discours publics et leurs titres
meetings-talks-add = Ajouter un discours
meetings-talks-search = Rechercher par numéro ou titre
meetings-talks-last-given = Présenté ici pour la dernière fois { $when }
meetings-talks-never-given = Pas encore présenté ici
meetings-talks-not-in-use = Non utilisé
meetings-talks-not-in-use-help = La réunion du week-end avertit quand il est choisi.
meetings-talks-own-title = titre propre
meetings-talks-no-match = Aucun discours ne correspond
meetings-talks-no-match-help = Recherchez par le numéro ou par des mots du titre.
meetings-talks-list-help = Les titres viennent avec l’application ; une assemblée peut en changer un ou ajouter un discours. Les planificateurs les modifient en choisissant un discours.
meetings-talks-dialog-help = Le titre affiché avec ce numéro dans la réunion du week-end et ses exports.
meetings-talks-title-help = Vide : le titre fourni avec l’application.
meetings-talks-back-to-built-in = Revenir au titre de l’application : { $title }
meetings-talks-saved = Discours enregistré.
meetings-weekend-study-error-browser = les navigateurs ne peuvent pas télécharger l’édition d’étude eux-mêmes
## Outgoing talks
meetings-outgoing-subtitle = { $congregation } · orateurs locaux qui donnent des discours dans d’autres assemblées
meetings-outgoing-add = Prévoir un discours
meetings-outgoing-empty-title = Aucun discours à l’extérieur ce mois-ci
meetings-outgoing-empty-help = Prévoyez quand un orateur local donne un discours dans une autre assemblée. Une fois envoyé, il le voit dans Mes attributions.
meetings-outgoing-empty-reader = Rien n’a été envoyé pour ce mois.
meetings-outgoing-send-title = Envoyer les discours à l’extérieur de { $month } ?
meetings-outgoing-send-message = Chaque orateur reçoit un avis et voit son discours dans Mes attributions. Si un discours a changé, l’orateur précédent apprend qu’il est annulé.
meetings-outgoing-sent = { $count ->
    [one] 1 discours envoyé.
   *[other] { $count } discours envoyés.
}
meetings-outgoing-choose-congregation = Choisissez une assemblée
meetings-outgoing-no-speakers = Aucun frère n’a encore le privilège « { $privilege } ». Donnez-le dans Utilisateurs › Privilèges.
meetings-outgoing-no-congregations = Il n’y a pas encore d’autres assemblées. Ajoutez-les dans Discours publics › Assemblées.
meetings-outgoing-their-meeting = Leur réunion : { $time }
meetings-outgoing-speaker-help = Frères avec le privilège « { $privilege } ».
meetings-outgoing-congregation = Assemblée
meetings-outgoing-dialog-help = Le discours public d’un orateur local dans une autre assemblée.
meetings-outgoing-saved = Discours à l’extérieur enregistré.
meetings-outgoing-delete-title = Supprimer ce discours à l’extérieur ?
meetings-outgoing-delete-message = Il est retiré du programme.
meetings-outgoing-delete-sent-message = Il est retiré du programme, et l’orateur reçoit un avis d’annulation.
meetings-outgoing-deleted = Discours à l’extérieur supprimé.
## Public talks: tabs, settings, speakers, congregations
meetings-talks-tab-talks = Discours
meetings-talks-tab-speakers = Orateurs
meetings-talks-tab-congregations = Assemblées
meetings-talks-settings-title = Paramètres des discours publics
meetings-talks-repeat-months = Mois avant de répéter un discours
meetings-talks-repeat-months-help = Un discours donné ici plus récemment reçoit un avertissement (0 : jamais).
meetings-talks-max-outgoing = Discours à l’extérieur par orateur et par mois
meetings-talks-max-outgoing-help = Au-delà, un avertissement s’affiche.
meetings-talks-settings-error = Saisissez des nombres entiers : jusqu’à 60 mois, et au moins 1 discours par mois.
meetings-talks-settings-saved = Paramètres enregistrés.
meetings-speakers-no-talks = Aucun discours indiqué
meetings-speakers-gives = Discours { $talks }
meetings-speakers-local = Orateurs locaux
meetings-speakers-no-local = Aucun frère n’a encore le privilège de discours public. Donnez-le dans Utilisateurs › Privilèges.
meetings-speakers-local-help = Frères avec le privilège de discours public. Choisissez-en un pour indiquer les discours qu’il donne.
meetings-speakers-local-dialog-help = Les discours que donne ce frère. La réunion du week-end et les discours à l’extérieur avertissent si un autre est choisi.
meetings-speakers-talks = Discours qu’il donne
meetings-speakers-talks-help = Choisissez dans la liste ; chaque discours apparaît comme une étiquette. × en retire un.
meetings-speakers-visiting = Orateurs visiteurs
meetings-speakers-visiting-one = Orateur visiteur
meetings-speakers-visiting-help = Un orateur d’une autre assemblée qui vient donner des discours ici.
meetings-speakers-add = Ajouter un orateur
meetings-speakers-no-visiting = Pas encore d’orateurs visiteurs
meetings-speakers-no-visiting-help = Ajoutez les orateurs d’autres assemblées qui viennent donner des discours. Ajoutez d’abord leur assemblée.
meetings-speakers-needs-congregation = Ajoutez d’abord l’assemblée de l’orateur, dans l’onglet Assemblées.
meetings-speakers-saved = Orateur enregistré.
meetings-speakers-delete-title = Supprimer { $name } ?
meetings-speakers-delete-message = Les week-ends pas encore envoyés le perdent comme orateur ; ceux envoyés restent tels quels.
meetings-speakers-deleted = Orateur supprimé.
meetings-congregations-add = Ajouter une assemblée
meetings-congregations-empty = Pas encore d’autres assemblées
meetings-congregations-empty-help = Ajoutez les assemblées que visitent vos orateurs et d’où viennent les orateurs visiteurs.
meetings-congregations-dialog-help = D’où viennent les orateurs visiteurs et où vont les orateurs locaux. Rien n’est partagé avec cette assemblée.
meetings-congregations-number = Numéro d’assemblée
meetings-congregations-meeting-time = Réunion du week-end
meetings-congregations-meeting-time-help = Jour et heure : un discours à l’extérieur chez eux les reprend.
meetings-congregations-coordinator = Coordinateur des discours publics
meetings-congregations-coordinator-is = Coordinateur : { $name }
meetings-congregations-speakers = { $count ->
    [one] 1 orateur
   *[other] { $count } orateurs
}
meetings-congregations-outgoing = { $count ->
    [one] 1 discours à l’extérieur
   *[other] { $count } discours à l’extérieur
}
meetings-congregations-saved = Assemblée enregistrée.
meetings-congregations-delete-title = Supprimer { $name } ?
meetings-congregations-delete-message = Possible seulement si aucun orateur visiteur ni discours à l’extérieur n’y est lié.
meetings-congregations-deleted = Assemblée supprimée.
meetings-speakers-add-talk = Ajouter un discours…
meetings-congregations-meeting-day = Réunion du week-end
meetings-outgoing-talk-label = Discours
meetings-outgoing-choose-talk = Choisissez un discours
meetings-outgoing-other-talk = Autre discours (saisir son titre)…
meetings-outgoing-talk-help = Les discours qu’il donne (Discours publics › Orateurs).
meetings-outgoing-talk-no-list = Il n’a pas encore de liste de discours (Discours publics › Orateurs) : tous sont proposés.
meetings-outgoing-talk-title = Titre du discours
meetings-outgoing-talk-title-help = Un discours sans numéro, par exemple pour des funérailles ou un mariage.
meetings-outgoing-enter-title = Saisissez le titre du discours.
meetings-refresh-workbook = Actualiser le cahier
meetings-source-title = Obtenir le cahier de cette semaine
meetings-source-refresh-title = Actualiser cette semaine depuis le cahier
meetings-source-help = Téléchargez le fichier officiel sur jw.org et importez-le ici. Il est lu sur cet appareil uniquement.
meetings-source-missing-help = Cette semaine est planifiée, mais le texte du cahier n'est pas sur cet appareil. Téléchargez le fichier sur jw.org et importez-le.
meetings-source-refresh-help = Seule cette semaine change : ses parties suivent le cahier et les attributions restent. Téléchargez le fichier sur jw.org et importez-le.
meetings-source-obtain = Obtenir sur le web
meetings-source-download = Télécharger sur jw.org
meetings-source-upload = Importer le fichier
meetings-workbook-on-device = Le cahier est maintenant sur cet appareil.
meetings-workbook-file-other-weeks = Ce fichier ne contient pas la semaine affichée. Choisissez le cahier de cette semaine.
meetings-weekend-study-refresh = Actualiser l'étude
meetings-weekend-source-title = Obtenir l'édition d'étude de cette semaine
meetings-weekend-source-refresh-title = Actualiser cette semaine depuis l'édition d'étude
meetings-weekend-source-help = L'édition d'étude de La Tour de Garde donne l'article d'étude et ses cantiques. Téléchargez le fichier officiel sur jw.org et importez-le ici. Il est lu sur cet appareil uniquement.
meetings-weekend-source-missing-help = Cette semaine a son article d'étude, mais son titre n'est pas sur cet appareil. Téléchargez l'édition d'étude sur jw.org et importez-la.
meetings-weekend-source-refresh-help = Seule cette semaine change : son article et ses cantiques suivent l'édition ; le cantique d'ouverture et les attributions restent. Téléchargez le fichier sur jw.org et importez-le.
meetings-weekend-study-on-device = L'édition d'étude est maintenant sur cet appareil.
meetings-weekend-study-file-other-weeks = Ce fichier ne contient pas la semaine affichée. Choisissez l'édition d'étude de cette semaine.
meetings-announcements = Annonces
meetings-announcements-subtitle = Nouvelles et avis pour { $congregation }.
meetings-announcements-count = { $count } annonces sur { $max }
meetings-announcements-none = Aucune annonce
meetings-announcements-none-help = Les annonces pour l’assemblée s’affichent ici et sur la page d’accueil.
meetings-announcements-see-all = Tout voir
meetings-announcements-see-all-count = Voir les { $count }
meetings-announcement = Annonce
meetings-announcement-add = Ajouter une annonce
meetings-announcement-since = À partir du { $date }
meetings-announcement-not-public = Pas encore publique
meetings-announcement-title = Titre
meetings-announcement-description = Description
meetings-announcement-from = Publique à partir du
meetings-announcement-from-help = Tout le monde la voit à partir de ce jour. Avant, seules les personnes qui peuvent modifier les annonces la voient.
meetings-announcement-to = Dernier jour
meetings-announcement-to-help = Facultatif. Le lendemain, elle est supprimée avec son fichier.
meetings-announcement-file = Fichier
meetings-announcement-file-help = Une photo ou un PDF, jusqu’à { $size }. Les grandes photos sont réduites. Le fichier est chiffré comme le reste des données.
meetings-announcement-attach = Joindre une photo ou un PDF
meetings-announcement-replace = Remplacer le fichier
meetings-announcement-remove-file = Retirer le fichier
meetings-announcement-file-too-big = Le fichier est trop gros. Choisissez-en un plus petit (jusqu’à 1,5 Mo).
meetings-announcement-file-kind = Seules les photos (JPEG, PNG, WebP, GIF) et les fichiers PDF peuvent être joints.
meetings-announcement-file-unreadable = Cette photo n’a pas pu être lue. Essayez-en une autre.
meetings-announcement-file-gone = Ce fichier n’est plus disponible.
meetings-announcement-limit-reached = Une assemblée garde jusqu’à { $count } annonces. Supprimez d’abord une ancienne.
meetings-announcement-saved = Annonce enregistrée
meetings-announcement-saving = Enregistrement…
meetings-announcement-deleted = Annonce supprimée
meetings-announcement-delete-title = Supprimer cette annonce ?
meetings-announcement-delete-message = Elle est supprimée pour tout le monde, avec son fichier.
meetings-announcement-download = Télécharger
meetings-announcement-share = Partager
meetings-announcement-no-pdf-viewer = Ce PDF ne peut pas être affiché ici (il est peut-être endommagé ou protégé par un mot de passe). Téléchargez-le pour l’ouvrir.
meetings-congregations-search = Rechercher par nom, numéro, coordinateur ou adresse
meetings-congregations-none-found = Aucune assemblée ne correspond à la recherche.
meetings-weekend-hospitality-setting = Hospitalité pour les orateurs visiteurs
meetings-weekend-hospitality-setting-help = Choisissez qui accueille chaque orateur visiteur. Désactivé : personne n'est sollicité et le programme n'indique pas d'hôte.
meetings-weekend-talk-all-help = Tous les discours sont proposés si aucun orateur n'est choisi ou si l'orateur n'a pas de liste de discours (Discours publics › Orateurs).
meetings-announcement-pages = { $count ->
    [one] 1 page
   *[other] { $count } pages
}
