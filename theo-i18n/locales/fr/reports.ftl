# reports : français (vouvoiement).
# Rapports d’activité, objectifs, Ma prédication, widgets d’accueil, Mes attributions.

## Report status and kind
reports-status-received = Reçu
reports-status-not-yet = Pas encore reçu
reports-status-missing = Manquant
reports-status-late = En retard
reports-filter-status = État du rapport
reports-kind-auxiliary-month = Pionnier auxiliaire ce mois-ci
reports-kind-pioneer = Pionnier

## Validation (report form)
reports-error-enter-hours = Indiquez les heures.
reports-error-whole-hours = Indiquez des heures entières, par exemple { $example }.
reports-error-month-max-hours = Un mois compte au plus { $max } heures.
reports-error-choose-took-part = Indiquez s’il a participé à la prédication.
reports-error-credit-max = Les heures créditées sont limitées à { $max } par mois.
reports-error-enter-studies = Indiquez le nombre de cours bibliques (0 s’il n’y en a pas).
reports-error-whole-number = Indiquez un nombre entier.
reports-error-notes-too-long = Les notes peuvent compter au plus { $max } caractères.
reports-error-unknown-person = Personne inconnue.
reports-error-future-month = Les rapports ne concernent que les mois passés.
reports-error-too-old = Les rapports ne peuvent être saisis ou modifiés que pour les { $years } dernières années.

## Durations
reports-duration-h-min = { $hours } h { $minutes } min

## Counts and short texts
reports-studies-count = { $count ->
    [one] { $count } cours
   *[other] { $count } cours
}
reports-bible-studies-count = { $count ->
    [one] { $count } cours biblique
   *[other] { $count } cours bibliques
}
reports-publishers-count = { $count ->
    [one] { $count } proclamateur
   *[other] { $count } proclamateurs
}
reports-publishers-shown = { $total ->
    [one] { $shown } sur { $total } proclamateur
   *[other] { $shown } sur { $total } proclamateurs
}
reports-missing-count = { $count } manquants
reports-late-count = { $count } en retard
reports-all-in = Tous reçus
reports-took-part = A participé
reports-did-not-take-part = N’a pas participé
reports-took-part-in-ministry = A participé à la prédication
reports-credit = Crédit
reports-credit-hours = Heures créditées
reports-hours-of-goal = { $hours } sur { $goal } h
reports-hours-slash-goal = { $hours } / { $goal } h
reports-service-year-label = Année de service { $year }
reports-auxiliary-pioneers = Pionniers auxiliaires
reports-regular-pioneers = Pionniers permanents
reports-special-pioneers = Pionniers spéciaux
reports-missionaries = Missionnaires

## Report summaries
reports-summary-hours-credit = { $total } h ({ $hours } + { $credit } créditées) · { $studies }
reports-summary-hours = { $hours } h · { $studies }
reports-summary-took-part = A participé · { $studies }
reports-summary-did-not-take-part = N’a pas participé · { $studies }
reports-report-text-hours = { $hours } h, { $studies }
reports-report-text-hours-credit = { $hours } h + { $credit } créditées, { $studies }
reports-report-text-took-part = A participé, { $studies }

## Goals
reports-goal-infirm = Malade ou âgé : pas d’objectif d’heures, compté comme atteint
reports-goal-on-track-expected = Dans les temps · { $expected } h attendues à ce jour
reports-goal-behind-expected = { $behind } h de retard · { $expected } h attendues à ce jour
reports-goal-months-met = { $months ->
    [one] Objectif atteint { $met } mois sur { $months }
   *[other] Objectif atteint { $met } mois sur { $months }
}
reports-on-track = Dans les temps
reports-hours-behind = { $hours } h de retard
reports-goal-reached = Atteint
reports-hours-to-go = Encore { $hours } h
reports-goal-to-go-days-left = { $days ->
    [one] Encore { $hours } h · { $days } jour restant
   *[other] Encore { $hours } h · { $days } jours restants
}
reports-goal-short = { $hours } h de moins

## Reports page
reports-subtitle = { $congregation } · Rapports, statistiques et objectifs
reports-tab-statistics = Statistiques
reports-tab-goals = Objectifs
reports-month-intro-current = Les proclamateurs remettent maintenant le rapport de { $month }. Les rapports sont attendus avant le { $warn } ; après le { $late }, ils sont en retard.
reports-month-intro-past = Rapports de { $month }.
reports-export-csv-description = Tous les champs, pour les tableurs
reports-export-title = { $congregation } · Rapports d’activité · { $month }
reports-column-kind = Catégorie
reports-stat-hours-pioneers = Heures (pionniers)
reports-no-publishers-match = Aucun proclamateur ne correspond

## Statistics
reports-no-reports-in-year = Pas encore de rapports pour cette année de service
reports-stat-took-part-average = Ont participé (moyenne par mois)
reports-stat-received-average = Rapports reçus (moyenne)
reports-stat-pioneer-hours-total = Heures des pionniers (total)
reports-stat-studies-average = Cours bibliques (moyenne par mois)
reports-chart-took-part = Proclamateurs ayant participé, par mois
reports-averages-per-publisher = Moyennes par proclamateur
reports-hours-per-pioneer = Heures par pionnier et par mois
reports-pioneers-count = { $count ->
    [one] { $count } pionnier permanent ou spécial ou missionnaire
   *[other] { $count } pionniers permanents ou spéciaux et missionnaires
}
reports-studies-per-publisher = Cours bibliques par proclamateur et par mois
reports-share-took-part = Part ayant participé
reports-average-of-months = Moyenne des mois
reports-group-stats = { $tookpart } sur { $members } participent par mois · { $studies } cours bibliques par mois · { $hours } h des pionniers
reports-received-percent = { $percent } % reçus

## Goals tab and goal settings
reports-continuous-aux-in-month = Pionniers auxiliaires permanents · { $month }
reports-aux-in-month = Pionniers auxiliaires · { $month }
reports-goal-settings = Réglage des objectifs
reports-no-goals = Personne n’a d’objectif pour cette année de service
reports-aux-pioneers-in = Pionniers auxiliaires en
reports-aux-pioneers-in-help = Les pionniers auxiliaires ont un objectif chaque mois : { $full } heures, ou { $short } pendant les mois choisis dans Réglage des objectifs.
reports-no-aux-in-month = Aucun pionnier auxiliaire ce mois-là.
reports-goal-settings-title = Réglage des objectifs · { $year }
reports-goal-settings-description = Chaque mois, les pionniers auxiliaires ont un objectif de { $full } heures. Choisissez { $short } heures pour des mois comme la campagne du Mémorial, la campagne de l’assemblée régionale ou la visite du responsable de circonscription.
reports-goal-pioneers-title = Pionniers permanents et spéciaux, missionnaires
reports-per-service-year = Par année de service
reports-per-month-as-set = Par mois, comme réglé ci-dessus
reports-full-or-short-hours = { $full } ou { $short } h
reports-credit-hours-note = Pionniers seulement ; elles comptent pour l’objectif
reports-credit-max-per-month = max. { $max } h / mois

## Report form
reports-form-description-pioneer = { $publisher } · objectif { $goal } h par année de service
reports-form-description-goal = { $kind } · objectif { $goal } h ce mois-ci
reports-report-saved = Rapport enregistré.
reports-aux-goal-in-month = Objectif { $goal } h en { $month }.
reports-credit-help = Au plus { $max }. Elles comptent pour l’objectif.
reports-total-goal-reached = Total { $total } h · objectif de { $goal } h atteint
reports-total-to-goal = Total { $total } h · encore { $left } h pour l’objectif de { $goal } h
reports-total = Total : { $total } h
reports-notes-help = Ce qu’il faut savoir sur ce mois.

## Person page card
reports-no-reports-yet = Pas encore de rapports
reports-show-last-six = Voir les 6 derniers mois
reports-show-all-months = { $count ->
    [one] Voir { $count } mois
   *[other] Voir les { $count } mois
}
reports-aux-pioneer-short = Pionn. aux.
reports-status-tap-to-enter = { $status } · touchez pour saisir
reports-no-aux-planned = Aucun service de pionnier auxiliaire prévu.
reports-aux-planned = Pionnier auxiliaire en { $months }.
reports-auxiliary-pioneering = Service de pionnier auxiliaire
reports-all-reports = Tous les rapports
reports-aux-plan-title = Service de pionnier auxiliaire · { $name }
reports-aux-plan-description = Choisissez les mois, à l’avance ou une fois le mois commencé. L’objectif de chaque mois est indiqué.
reports-aux-plan-chip = { $month } · { $goal } h

## Home widget values
reports-widget-reports-for = Rapports de { $month }
reports-irregular-or-inactive = { $count } irréguliers ou inactifs

## My ministry
reports-not-linked-title = Votre compte n’est lié à aucune personne
reports-not-linked-description = Demandez à un administrateur de lier votre compte à votre fiche dans Utilisateurs.
reports-only-publishers-title = Seuls les proclamateurs remettent un rapport
reports-only-publishers-description = Les étudiants de la Bible et les visiteurs ne remettent pas de rapport d’activité.
reports-day-credit = +{ $time } créditées
reports-changed-since-sent = Modifié depuis l’envoi
reports-changed-since-sent-body = Votre relevé de { $month } ne correspond plus au rapport. Envoyez-le à nouveau pour le mettre à jour.
reports-month-sent = { $month } est envoyé
reports-month-sent-body = { $report }.
reports-month-in-progress = { $month } est en cours
reports-month-in-progress-body = Notez votre prédication chaque jour. À la fin du mois, appuyez sur Envoyer le rapport : les totaux deviennent votre rapport.
reports-month-not-sent = { $month } n’est pas encore envoyé
reports-month-not-sent-body = Vérifiez vos jours et appuyez sur Envoyer le rapport.
reports-logged = Noté : { $time }
reports-nothing-logged = Rien de noté
reports-history-sent = { $logged } · Envoyé : { $report }
reports-history-not-sent = { $logged } · Non envoyé
reports-sent = Envoyé
reports-not-sent = Non envoyé
reports-my-ministry-subtitle = Notez chaque jour, puis envoyez le mois comme rapport d’activité
reports-my-goal = Mon objectif
reports-set-goal = Fixer un objectif
reports-send-again = Envoyer à nouveau
reports-send-report = Envoyer le rapport
reports-for-the-report = pour le rapport
reports-most-in-one-week = maximum en une semaine
reports-monthly-average = Moyenne mensuelle
reports-pioneer-goal = Objectif de pionnier
reports-days = Jours
reports-days-help = Touchez un jour pour noter votre temps, vos heures créditées et vos cours bibliques.
reports-earlier-months = Mois précédents
reports-nothing-yet = Rien pour l’instant.
reports-day-saved = Jour enregistré.
reports-day-cleared = Jour effacé.
reports-day-description = Votre prédication de ce jour. Vous seul voyez ce relevé.
reports-credit-hours-day-help = Par exemple un projet théocratique, comme l’ont indiqué les anciens.
reports-credit-minutes = Minutes créditées
reports-studies-conducted = Cours bibliques dirigés
reports-day-note-help = Pour vous seul, par exemple qui vous avez visité.
reports-report-sent = Rapport de { $month } envoyé.
reports-send-title = Envoyer { $month }
reports-send-description = Votre rapport est établi à partir de votre relevé. Le secrétaire le voit tout de suite ; un nouvel envoi le remplace.
reports-send-early = Le mois n’est pas encore terminé. Vous pouvez envoyer maintenant et renvoyer plus tard : le rapport le plus récent compte.
reports-days-logged = Jours notés
reports-leftover = Les rapports utilisent des heures entières : il reste { $minutes } min.
reports-carry-to = Reporter { $minutes } min sur { $month }
reports-carried = { $minutes } min ajoutées au { $date }.
reports-different-studies = Cours bibliques différents ce mois-ci
reports-different-studies-help = Le nombre de personnes différentes avec qui vous avez étudié. On part du maximum que vous avez eu en une semaine.
reports-my-goal-description = Heures par mois que vous aimeriez atteindre. Vous seul le voyez ; il ne change pas votre rapport.
reports-goal-removed = Objectif supprimé.
reports-goal-saved = Objectif enregistré.
reports-hours-per-month = Heures par mois
reports-hours-per-month-help = Par exemple 10. Affiché sur cette page et dans le widget Mon objectif.

## My ministry log (theo-core)
reports-day-invalid-date = La date n’est pas valide.
reports-day-future = Vous pouvez noter des jours jusqu’à aujourd’hui.
reports-day-too-long = Une journée compte au plus 24 heures.
reports-send-not-started = Ce mois n’a pas encore commencé.
reports-send-only-publishers = Seuls les proclamateurs envoient un rapport.
reports-carry-nothing = Il ne reste aucune minute.
reports-carry-too-early = Reportez les minutes une fois le mois terminé.
reports-carried-note = { $minutes } min reportées

## Assignments and notices
reports-assignment-duty = Service
reports-assignment-outgoing-talk = Discours à l’extérieur
reports-notice-new = Nouveau
reports-notice-changed = Modifié
reports-notice-cancelled = Annulé
reports-my-assignments-subtitle = { $congregation } · Tout ce qui vous est attribué
reports-coming-up-count = À venir ({ $count })
reports-past-count = Passées ({ $count })
reports-changes-for-you-title = Changements pour vous
reports-changes-marked = Les attributions nouvelles et modifiées sont signalées ci-dessous.
reports-got-it = Compris
reports-no-past-assignments = Aucune attribution passée
reports-nothing-coming-up = Rien à venir
reports-assignments-appear = Les attributions apparaissent ici quand elles vous sont envoyées.

## Home page
reports-welcome = Bon retour, { $name }
reports-home-subtitle = { $congregation } · Certains widgets affichent encore des données d’exemple
reports-add-widget = Ajouter un widget
reports-for-you = Pour vous
reports-customize-help = Faites glisser un widget par sa poignée pour le déplacer, faites glisser ses bords ou son coin pour changer sa taille (plus grand, il en montre plus) et retirez-le avec ×. Ajouter un widget le fait revenir.
reports-no-congregation-widgets = Aucun widget de l’assemblée. Ajoutez-en avec Ajouter un widget.
reports-not-linked-assignments = Vos attributions apparaissent ici quand votre compte est lié à votre fiche dans Utilisateurs.
reports-not-linked-reports = Vos rapports apparaissent ici quand votre compte est lié à votre fiche dans Utilisateurs.
reports-not-linked-goal = Votre objectif apparaît ici quand votre compte est lié à votre fiche dans Utilisateurs.
reports-changes-for-you = { $count ->
    [one] { $count } changement pour vous
   *[other] { $count } changements pour vous
}
reports-nothing-coming-up-for-you = Rien à venir pour vous.
reports-so-far = { $month } jusqu’ici : { $time }
reports-so-far-studies = { $month } jusqu’ici : { $time } · { $studies }
reports-nothing-logged-in = Rien de noté en { $month } pour l’instant.
reports-month-sent-short = { $month } envoyé
reports-month-not-sent-short = { $month } non envoyé
reports-log-today = Noter aujourd’hui
reports-send = Envoyer
reports-log = Noter
reports-continuous-auxiliary-short = Auxiliaire permanent
reports-month-my-goal = { $month } · mon objectif
reports-not-pioneering = Vous n’êtes pas pionnier ce mois-ci.
reports-set-personal-goal = Fixer un objectif personnel
reports-month-goal = { $month } · objectif
reports-month-monthly-average = { $month } · moyenne mensuelle
reports-no-service-meetings = Aucune réunion pour la prédication dans les 7 prochains jours.
reports-now = Maintenant
reports-weeks-short = { $count } sem.
reports-no-upcoming-events = Aucun événement à venir.
reports-special-pioneers-and-missionaries = Pionniers spéciaux et missionnaires
reports-continuous-aux-pioneers = Pionniers auxiliaires permanents
reports-aux-pioneers-in-month = Pionniers auxiliaires en { $month }
reports-unbaptised-publishers = Proclamateurs non baptisés
reports-everyone-reported = Tout le monde a remis le rapport de { $month }.
reports-missing-for = Manquants pour { $month } :
reports-open = Ouvrir
reports-territories-assigned = Attribués
reports-territory-person = Territoire { $title } · { $person }
reports-territories-available-late = { $count } disponibles. En retard :
reports-nobody-away = Personne n’est absent cette semaine.
reports-whole-congregation = Toute l’assemblée
reports-midweek-not-sent = Le programme de la réunion de cette semaine n’est pas encore envoyé.
reports-show-all = Tout voir
reports-you-roles = Vous : { $roles }
reports-no-meeting-this-week = Pas de réunion cette semaine.
reports-open-meeting = Ouvrir la réunion
reports-no-attendance = Aucune assistance notée ces 6 derniers mois.
reports-attendance-caption = { $month } : semaine { $midweek } · week-end { $weekend }

## Widget titles
reports-widget-my-reports = Mes rapports d’activité
reports-widget-my-territories = Mes territoires
reports-widget-service-meetings = Réunions pour la prédication
reports-widget-events = Événements à venir
reports-widget-away = Absents cette semaine
reports-widget-attendance = Assistance aux réunions
reports-widget-duties = Services de la semaine

# Chronomètre de prédication
reports-timer = Chronomètre de prédication
reports-timer-today = Prédication du jour
reports-timer-help = Lancez-le quand vous sortez ; il continue de compter application fermée.
reports-timer-running = En cours
reports-timer-paused = En pause
reports-timer-start = Démarrer
reports-timer-resume = Reprendre
reports-timer-pause = Pause
reports-timer-add = Ajouter à aujourd’hui
reports-timer-added = { $time } ajouté à aujourd’hui.
reports-timer-reset = Remettre à zéro
reports-timer-reset-title = Remettre le chronomètre à zéro ?
reports-timer-reset-message = Le temps compté ({ $time }) n’est pas ajouté à votre relevé.
reports-timer-auto-stopped = Arrêté tout seul après 24 heures : vérifiez le temps avant de l’ajouter.
reports-timer-log = Enregistrer
reports-timer-delete = Supprimer
reports-timer-notification-running = En cours · { $time } jusqu’ici
reports-timer-notification-paused = En pause à { $time }
reports-timer-notification-auto = Arrêté tout seul après 24 heures à { $time }

reports-assignment-task = Tâche
reports-assignment-until = jusqu’au { $date }

# Departments (duties, cleaning, maintenance)
reports-assignment-cleaning = Nettoyage
reports-assignment-maintenance = Entretien
reports-assignment-overdue = { $title } · en retard depuis le { $date }
reports-maintenance-tasks = Tâches d’entretien
reports-maintenance-tasks-help = Dites comment cela s’est passé : la tâche reste ouverte jusqu’à ce que quelqu’un dise qu’elle est faite.
reports-maintenance-report = Rendre compte
reports-maintenance-report-help = Avez-vous pu la faire ? Sinon, dites ce qui manque ; la tâche reste ouverte.
reports-maintenance-could = Je l’ai faite
reports-maintenance-could-not = Je n’ai pas pu la terminer
reports-maintenance-note-help-done = Facultatif.
reports-maintenance-note-help-open = Obligatoire : ce qui manque ou ce qui s’est passé.
reports-maintenance-reported-done = Merci : la tâche est faite.
reports-maintenance-reported-open = Merci : la tâche reste ouverte avec votre note.
reports-no-duties-week = Pas d’attributions cette semaine.
reports-maintenance-date = Quand
reports-maintenance-date-help = Le jour où vous l’avez faite ou avez essayé.

reports-assignment-elderly-care = Aide aux personnes âgées
reports-first-steps-title = Premiers pas
reports-first-steps-help = Quelques éléments à préparer pour que l’application planifie pour vous ({ $done } sur { $total } faits). Chaque étape ouvre sa page.
reports-first-steps-people = Ajoutez les personnes de l’assemblée
reports-first-steps-privileges = Attribuez les privilèges : qui peut avoir quelles parties
reports-first-steps-groups = Créez les groupes de prédication
reports-first-steps-meetings = Préparez une réunion de semaine ou du week-end
reports-first-steps-invite = Invitez ceux qui vous aident à planifier
reports-first-steps-backup = Exportez une sauvegarde
reports-first-steps-done = Fait
reports-first-steps-todo = À faire
reports-first-steps-hide = Masquer cette liste
reports-backup-title = C’est le moment d’une sauvegarde
reports-backup-due = Cette assemblée n’est enregistrée que sur cet appareil. Exportez-la de temps en temps (Paramètres › Exporter) et gardez le fichier en lieu sûr, pour ne pas la perdre si l’appareil est perdu ou cassé.
reports-backup-export = Exporter maintenant
reports-backup-later = Me le rappeler dans une semaine
reports-assignment-with = Avec { $names }
reports-assignment-assistant = Interlocuteur : { $name }
reports-assignment-student = Avec { $name }
reports-assignment-reader = Lecteur : { $name }
reports-assignment-conductor = Conducteur : { $name }
reports-assignment-main-hall = Salle principale
