# service : textes en français. Les ids commencent par "service-".
# Réunions pour la prédication (M-15), témoignage public (M-08) et services (M-05).

## Communs aux réunions pour la prédication et au témoignage public

# "jeudi 3 décembre"
service-day-title = { $weekday } { $day } { $month }
service-status-not-sent = Non envoyé
service-status-changed = Modifié · non envoyé
service-status-removed = Supprimé · non envoyé
service-presets = Modèles
service-preset = Modèle
service-add-preset = Ajouter un modèle
service-preset-on = Actif
service-preset-saved = Modèle enregistré.
service-preset-deleted = Modèle supprimé.
service-delete-preset-title = Supprimer ce modèle ?
service-presets-locked = Seuls les planificateurs peuvent modifier les modèles
service-no-presets-title = Aucun modèle pour l’instant
service-no-presets-yet = Aucun modèle pour l’instant.
service-off-not-filled = Inactif : non utilisé
service-fill-month = Remplir le mois
service-fill = Remplir
service-fill-and-assign = Remplir et attribuer
service-clear-month = Vider le mois
service-send = Envoyer
service-send-count = Envoyer ({ $count })
service-send-title = Envoyer { $month } ?
service-clear-title = Vider { $month } ?
service-month-cleared = Le mois est vidé.
service-changes-sent = { $count ->
    [one] 1 modification envoyée.
   *[other] { $count } modifications envoyées.
}
service-days-skipped = { $count ->
    [one] 1 jour ignoré : l’assemblée est absente.
   *[other] { $count } jours ignorés : l’assemblée est absente.
}
service-view-list = Liste
service-view-calendar = Calendrier
service-view-statistics = Statistiques
service-last-months = { $count } derniers mois
service-nothing-planned = Rien de prévu pour { $month }
service-appear-when-sent = Elles apparaissent ici une fois envoyées.
service-not-sent-help = Pas encore envoyé : seuls les planificateurs le voient.
service-changed-title = Modifié, pas encore envoyé
service-removed-title = Supprimé, pas encore envoyé
service-keep-it = Le garder
service-delete-sent-message = Il a été envoyé : tout le monde le voit jusqu’à ce que vous envoyiez le mois.
service-delete-unsent-message = Il n’a pas été envoyé, personne d’autre ne l’a vu.
service-place = Lieu
service-place-default = Salle du Royaume
service-place-example-hall = Par exemple : Salle du Royaume
service-place-example-square = Par exemple : place du marché
service-start = Début
service-end = Fin
service-other-baptised = Autres proclamateurs baptisés
service-warning-away = Cette personne est absente ce jour-là.
service-warning-not-at-this-time = Cette personne n’est pas disponible à cette heure.
service-nobody-has-privilege = Personne n’a encore ce privilège.
service-availability-per-preset = Disponibilité par modèle
service-fewest-first = Les moins disponibles d’abord : ce sont les plus difficiles à pourvoir.
service-available-of-total = { $count } sur { $total } disponibles
service-highlights = Points marquants
service-fewest-available = Le moins de disponibles : { $preset }
service-most-available = Le plus de disponibles : { $preset }
service-stat-with-privilege = avec le privilège
service-stat-on-average = en moyenne

# Qui convient pour une réunion ou un créneau
service-fit-available = Disponible
service-fit-not-at-this-time = Pas disponible à cette heure
service-fit-already-conducts = Dirige déjà ce jour-là
service-fit-already-has-shift = A déjà un créneau ce jour-là
service-fit-away = Absent
service-fit-not-supervisor = Pas responsable de créneau
service-fit-other-gender = Autre sexe
service-fit-no-privilege = Sans le privilège

# Erreurs de formulaire
service-error-choose-day = Choisissez un jour.
service-error-time = Indiquez l’heure, par exemple 10:00.
service-error-place = Indiquez le lieu.
service-error-date = Indiquez la date.
service-error-preset-exists = Il existe déjà un modèle pour ce jour, cette heure et ce lieu.
service-error-choose-from-list = Choisissez quelqu’un dans la liste.
service-error-start = Indiquez le début, par exemple 09:00.
service-error-end = Indiquez la fin, par exemple 11:00.
service-error-end-after-start = La fin doit être après le début.
service-error-shift-needs-someone = Un créneau demande au moins une personne.
service-error-add-person = Ajoutez au moins une personne.
service-error-person-twice = Quelqu’un occupe deux places de ce créneau.

## Réunions pour la prédication

service-meetings-title = Réunions pour la prédication
service-meetings-subtitle = { $congregation } · Où et quand se retrouver pour la prédication, et qui dirige
service-meetings-intro = Les réunions pour la prédication de { $month }. Les modifications apparaissent ici une fois envoyées.
# "Chaque lundi à 10:00"
service-preset-label = Chaque { $weekday } à { $time }
service-conductor = Conducteur
service-no-conductor = Sans conducteur
service-no-conductor-lower = sans conducteur
service-no-conductor-yet = Pas encore de conducteur
service-meetings-add = Ajouter une réunion
service-meetings-add-presets-first = Ajoutez d’abord les réunions de la semaine (Modèles).
service-meetings-filled-none = Le mois a déjà toutes les réunions des modèles.
service-meetings-added = { $count ->
    [one] 1 réunion ajoutée.
   *[other] { $count } réunions ajoutées.
}
service-meetings-with-conductor = { $count ->
    [one] 1 avec un conducteur.
   *[other] { $count } avec un conducteur.
}
service-meetings-without-conductor = { $count ->
    [one] 1 sans conducteur : personne n’est disponible.
   *[other] { $count } sans conducteur : personne n’est disponible.
}
service-conductors-assigned = { $count ->
    [one] 1 conducteur attribué.
   *[other] { $count } conducteurs attribués.
}
service-meetings-left-without = { $count ->
    [one] 1 réunion sans conducteur : personne n’est disponible.
   *[other] { $count } réunions sans conducteur : personne n’est disponible.
}
service-meetings-all-have-conductor = Toutes les réunions ont déjà un conducteur.
service-meetings-export-empty = Aucune réunion à exporter ce mois-ci.
service-meetings-export-csv = Les réunions du mois, pour les tableurs
service-meetings-fill-help = Chaque modèle à ses jours, sans conducteurs
service-meetings-fill-assign-help = Chaque modèle, et un conducteur pour chaque réunion
service-meetings-assign = Attribuer les vides
service-meetings-assign-help = Un conducteur pour les réunions qui n’en ont pas
service-meetings-clear-help = Supprimer toutes les réunions du mois
service-meetings-send-new = { $count ->
    [one] 1 nouvelle
   *[other] { $count } nouvelles
}
service-meetings-send-changed = { $count ->
    [one] 1 modifiée
   *[other] { $count } modifiées
}
service-meetings-send-removed = { $count ->
    [one] 1 supprimée
   *[other] { $count } supprimées
}
service-meetings-send-message = { $changes }. Tous ceux qui peuvent voir les réunions pour la prédication les verront telles qu’elles sont maintenant.
service-meetings-clear-message = Toutes les réunions du mois sont supprimées. Celles qui ont été envoyées restent visibles pour tous jusqu’au prochain envoi.
service-meetings-nothing-help = Utilisez Remplir le mois pour ajouter les réunions de la semaine, ou Ajouter une réunion pour une seule.
service-meetings-nothing-help-no-presets = Ajoutez les réunions de la semaine dans Modèles, puis utilisez Remplir le mois.
service-meetings-unsent = { $count ->
    [one] 1 modification n’est pas encore envoyée : seuls les planificateurs la voient. Envoyez quand le mois est prêt.
   *[other] { $count } modifications ne sont pas encore envoyées : seuls les planificateurs les voient. Envoyez quand le mois est prêt.
}
service-meetings-no-conductor-count = { $count ->
    [one] 1 réunion n’a pas de conducteur.
   *[other] { $count } réunions n’ont pas de conducteur.
}
service-meetings-all-sent = { $count ->
    [one] Tout est envoyé : tout le monde voit cette réunion.
   *[other] Tout est envoyé : tout le monde voit ces { $count } réunions.
}
service-meetings-empty-title = Aucune réunion pour la prédication ce mois-ci
service-meetings-empty-planner = Remplissez le mois à partir des modèles, ou ajoutez une réunion.
service-meetings-calendar-legend = Bleu : envoyée. Jaune : pas encore envoyée. Rouge : sans conducteur.
service-meetings-calendar-empty = Aucune réunion pour la prédication ce mois-ci.
service-meetings-presets-locked-help = Demandez à un administrateur l’accès en écriture aux Réunions pour la prédication.
service-meetings-presets-subtitle = { $congregation } · Réunions pour la prédication : les réunions de la semaine et qui peut les diriger
service-stat-meetings = Réunions
service-stat-sent-meetings = réunions envoyées
service-stat-with-conductor = Avec conducteur
service-stat-conducted = Ont dirigé
service-meetings-per-conductor = Réunions par conducteur
service-meetings-count = { $count ->
    [one] 1 réunion
   *[other] { $count } réunions
}
service-most-meetings = Le plus de réunions : { $name }
service-meetings-in-last-months = { $count ->
    [one] 1 réunion ces { $months } derniers mois
   *[other] { $count } réunions ces { $months } derniers mois
}
service-without-conductor-count = { $count } sans conducteur
service-sent-nobody-conducted = Réunions envoyées que personne n’a dirigées
service-without-meeting-count = { $count } sans réunion
service-meetings-presets-intro = Les réunions habituelles d’une semaine. Remplir le mois les ajoute à chaque jour correspondant et n’attribue que des personnes qui peuvent diriger cette réunion.
service-meetings-nobody-can-conduct = Personne ne peut encore diriger
service-meetings-give-privilege = Donnez le privilège « Réunion pour la prédication » dans Utilisateurs › Privilèges.
service-meetings-presets-example = Par exemple : chaque lundi à 10:00 à la Salle du Royaume.
service-can-conduct-count = { $count } sur { $total } peuvent diriger
service-meetings-preset-title = Réunion de la semaine
service-meetings-preset-description = Une réunion pour la prédication qui a lieu chaque semaine.
service-meetings-preset-off-help = Inactif : Remplir le mois l’ignore, par exemple pendant quelques semaines. Les réunions déjà créées restent. Réactivez-le quand il reprend.
service-who-can-conduct = Qui peut la diriger
service-who-can-conduct-help = { $count } sur { $total } avec le privilège. Cochez qui est disponible à cette heure : seules ces personnes sont attribuées.
service-meetings-nobody-has-privilege = Personne n’a encore le privilège « Réunion pour la prédication ».
service-meetings-delete-preset-message = Les réunions déjà créées à partir de ce modèle restent. Remplir le mois ne l’ajoute plus.
service-meetings-preset-none = Aucun : une réunion ponctuelle
service-meetings-warning-no-privilege = Cette personne n’a pas le privilège « Réunion pour la prédication ».
service-meetings-warning-busy = Cette personne dirige déjà une autre réunion ce jour-là.
service-meetings-saved = Réunion enregistrée. Envoyez-la quand le mois est prêt.
service-meetings-added-one = Réunion ajoutée. Envoyez-la quand le mois est prêt.
service-meetings-dialog-description = Quand et où, et qui dirige.
service-meetings-still-sees-sent = Tout le monde voit encore la version envoyée : { $version }.
service-meetings-removed-help = Tout le monde voit encore cette réunion jusqu’à ce que vous envoyiez le mois.
service-meetings-kept = La réunion est gardée.
service-meetings-delete-title = Supprimer cette réunion ?
service-meetings-deleted = Réunion supprimée.

## Témoignage public

service-witnessing-subtitle = { $congregation } · Créneaux aux présentoirs et aux stands, et qui y participe
service-witnessing-intro = Les créneaux de témoignage public de { $month }. Les modifications apparaissent ici une fois envoyées.
# "Chaque lundi 09:00–11:00"
service-shift-preset-label = Chaque { $weekday } { $start }–{ $end }
service-role-supervisor = Responsable du créneau
service-role-supervisor-short = Responsable
service-role-supervisors = Responsables de créneau
service-role-supervisors-short = Responsables
service-role-brothers = Frères
service-role-sisters = Sœurs
service-role-anyone = Frères ou sœurs
service-role-anyone-short = Indifférent
service-needs-supervisors = { $count ->
    [one] 1 responsable
   *[other] { $count } responsables
}
service-needs-brothers = { $count ->
    [one] 1 frère
   *[other] { $count } frères
}
service-needs-sisters = { $count ->
    [one] 1 sœur
   *[other] { $count } sœurs
}
service-needs-anyone = { $count ->
    [one] 1 frère ou sœur
   *[other] { $count } frères ou sœurs
}
service-choose-supervisor = Choisir un responsable du créneau
service-choose-brother = Choisir un frère
service-choose-sister = Choisir une sœur
service-choose-publisher = Choisir un proclamateur
service-nobody-yet = Personne pour l’instant
service-people-filled = { $count } sur { $total } personnes
service-no-supervisor = Sans responsable
service-shifts-add = Ajouter un créneau
service-shifts-add-presets-first = Ajoutez d’abord les créneaux de la semaine (Horaires), ou activez-en un.
service-shifts-filled-none = Le mois a déjà tous les créneaux des horaires.
service-shifts-added = { $count ->
    [one] 1 créneau ajouté.
   *[other] { $count } créneaux ajoutés.
}
service-places-filled = { $count ->
    [one] 1 place pourvue.
   *[other] { $count } places pourvues.
}
service-places-empty = { $count ->
    [one] 1 place vide : personne ne convient.
   *[other] { $count } places vides : personne ne convient.
}
service-places-still-empty = { $count ->
    [one] 1 encore vide : personne ne convient.
   *[other] { $count } encore vides : personne ne convient.
}
service-every-place-filled = Toutes les places ont déjà quelqu’un.
service-shifts-export-empty = Aucun créneau à exporter ce mois-ci.
service-shifts-export-csv = Les créneaux du mois, pour les tableurs
service-shifts-fill-help = Chaque horaire à ses jours, sans personnes
service-shifts-fill-assign-help = Chaque horaire, et des personnes pour chaque place
service-shifts-assign = Pourvoir les places vides
service-shifts-assign-help = Des personnes pour les places qui n’ont personne
service-shifts-clear-help = Supprimer tous les créneaux du mois
service-shifts-send-new = { $count ->
    [one] 1 nouveau
   *[other] { $count } nouveaux
}
service-shifts-send-changed = { $count ->
    [one] 1 modifié
   *[other] { $count } modifiés
}
service-shifts-send-removed = { $count ->
    [one] 1 supprimé
   *[other] { $count } supprimés
}
service-shifts-send-message = { $changes }. Tous ceux qui peuvent voir le témoignage public verront les créneaux tels qu’ils sont maintenant, et les personnes concernées reçoivent un avis.
service-shifts-clear-message = Tous les créneaux du mois sont supprimés. Ceux qui ont été envoyés restent visibles pour tous jusqu’au prochain envoi.
service-shifts-nothing-help = Utilisez Remplir le mois pour ajouter les créneaux de la semaine à partir des horaires, ou Ajouter un créneau pour un seul.
service-shifts-unsent = { $count ->
    [one] 1 modification n’est pas encore envoyée : seuls les planificateurs la voient.
   *[other] { $count } modifications ne sont pas encore envoyées : seuls les planificateurs les voient.
}
service-places-without-anyone = { $count ->
    [one] 1 place est sans personne.
   *[other] { $count } places sont sans personne.
}
service-shifts-without-supervisor = { $count ->
    [one] 1 créneau n’a pas de responsable.
   *[other] { $count } créneaux n’ont pas de responsable.
}
service-shifts-all-done = Tout est envoyé et toutes les places sont pourvues.
service-shifts-empty-title = Aucun créneau ce mois-ci
service-shifts-empty-planner = Remplissez le mois à partir des horaires, ou ajoutez un créneau.
service-shifts-calendar-legend = Bleu : envoyé et complet. Jaune : pas encore envoyé ou places vides. Rouge : personne pour l’instant.
service-shifts-calendar-empty = Aucun créneau ce mois-ci.
service-people-per-shift = Personnes par créneau
service-shifts-presets-locked-help = Demandez à un administrateur l’accès en écriture au Témoignage public.
service-shifts-presets-subtitle = { $congregation } · Témoignage public : les créneaux de la semaine et les responsables de créneau
service-shifts-presets-intro = Les créneaux habituels d’une semaine. Remplir le mois les ajoute à chaque jour correspondant et n’attribue que des personnes cochées comme disponibles.
service-shifts-nobody-can-take-part = Personne ne peut encore participer
service-shifts-give-privilege = Donnez le privilège « Témoignage public » dans Utilisateurs › Privilèges.
service-supervisors-switch = Les créneaux ont un responsable
service-supervisors-switch-help = Un frère ou une sœur responsable des personnes du créneau. Chaque horaire indique combien.
service-supervisors-count = { $count } sur { $total } peuvent être responsables de créneau.
service-choose-who = Choisir qui
service-shifts-presets-example = Par exemple : chaque mardi 09:00–11:00 sur la place du marché, avec 1 responsable et 2 proclamateurs.
service-supervisors-dialog-description = Qui peut être responsable de créneau. Seulement des personnes avec le privilège « Témoignage public ».
service-supervisors-saved = Responsables de créneau enregistrés.
service-chosen-count = { $count ->
    [one] 1 choisi.
   *[other] { $count } choisis.
}
service-shifts-preset-title = Créneau de la semaine
service-shifts-preset-description = Un créneau de témoignage public qui a lieu chaque semaine.
service-shifts-preset-off-help = Inactif : Remplir le mois l’ignore, par exemple pendant quelques semaines. Les créneaux déjà créés restent.
service-who-is-available = Qui est disponible
service-who-is-available-help = { $count } sur { $total } avec le privilège. Cochez qui peut participer à cette heure : seules ces personnes sont attribuées.
service-shifts-nobody-has-privilege = Personne n’a encore le privilège « Témoignage public ».
service-shifts-delete-preset-message = Les créneaux déjà créés à partir de cet horaire restent. Remplir le mois ne l’ajoute plus.
service-shifts-preset-none = Aucun : un créneau ponctuel
service-place-empty = Vide
service-shifts-saved = Créneau enregistré. Envoyez-le quand le mois est prêt.
service-shifts-added-one = Créneau ajouté. Envoyez-le quand le mois est prêt.
service-shifts-dialog-title = Créneau de témoignage public
service-shifts-dialog-description = Quand et où, et qui participe.
service-shifts-still-sees-sent = Tout le monde voit encore la version envoyée jusqu’à ce que vous envoyiez le mois.
service-shifts-removed-help = Tout le monde voit encore ce créneau jusqu’à ce que vous envoyiez le mois.
service-shifts-kept = Le créneau est gardé.
service-who-takes-part = Qui participe
service-who-takes-part-help = Touchez une personne pour la changer. × la retire (une place vide disparaît). Le nombre de personnes de chaque sorte se règle dans l’horaire.
service-add-person = Ajouter une personne
service-add-supervisor = Ajouter un responsable
service-no-shift-supervisor = Pas de responsable du créneau
service-no-shift-supervisor-help = Les responsables de créneau sont activés, mais personne dans ce créneau n’en est un. Ajoutez un responsable, ou enregistrez tel quel.
service-shifts-delete-title = Supprimer ce créneau ?
service-shifts-deleted = Créneau supprimé.
service-nobody-leave-empty = Personne (laisser vide)
service-stat-shifts = Créneaux
service-stat-sent-shifts = créneaux envoyés
service-stat-places-filled = Places pourvues
service-stat-took-part = Ont participé
service-shifts-per-person = Créneaux par personne
service-as-supervisor-count = { $count } comme responsable du créneau
service-shifts-count = { $count ->
    [one] 1 créneau
   *[other] { $count } créneaux
}
service-not-enough-for-shift = { $place } · pas assez pour un créneau
service-most-shifts = Le plus de créneaux : { $name }
service-shifts-in-last-months = { $count ->
    [one] 1 créneau ces { $months } derniers mois
   *[other] { $count } créneaux ces { $months } derniers mois
}
service-without-shift-count = { $count } sans créneau

## Services (Départements)

service-department-audio-video = Audio, vidéo et estrade
service-department-attendants = Préposés à l’accueil
service-department-microphones = Micros
service-department-cleaning = Nettoyage
service-department-maintenance = Entretien
service-duty-audio = Audio
service-duty-video = Vidéo
service-duty-stage = Estrade
service-duty-zoom-host = Hôte Zoom
service-duty-zoom-attendant = Préposé Zoom
service-duty-entrance = Entrée
service-duty-hall = Salle
service-duty-roving-microphones = Micros baladeurs
service-duty-numbered = { $name } { $number }
service-duty-removed = Service supprimé
service-duties-notice-title = Services · { $meeting }
service-error-duty-name = Indiquez un nom pour le service.
service-error-duty-not-scheduled = Le nettoyage et l’entretien ne se planifient pas par réunion.
service-error-duty-name-taken = Ce département a déjà un service avec ce nom.
service-error-duty-slots = Un service compte de 1 à { $max } personnes par réunion.
service-error-duty-meeting = Choisissez au moins une réunion.
service-error-duty-gone = Ce service n’existe plus.
service-error-duty-fewer-places = Ce service a moins de places.
service-error-may-not-do-duty = { $name } ne peut pas assurer ce service.
service-error-cleaning-weeks = Chaque groupe nettoie au moins une semaine.
service-error-cleaning-start = Indiquez la première semaine du roulement.
service-error-maintenance-title = Indiquez ce qu’il faut faire.
service-error-maintenance-due = Indiquez l’échéance sous forme de date.
service-error-maintenance-every = Une tâche répétée revient après au moins un jour.
service-duty-busy-other = { $meeting } : { $what }
service-duties-notice-title-department = { $meeting } · { $department }

# Departments (duties, cleaning, maintenance)
service-duties-subtitle = { $congregation } · les deux réunions de chaque semaine
service-duties-fill-help = Le meilleur candidat libre pour chaque place vide (d’abord ceux qui n’ont rien d’autre cette semaine)
service-duties-send-message = Tous ceux qui peuvent voir { $department } voient les attributions telles qu’elles sont maintenant, et seules les personnes dont les attributions sont nouvelles, changées ou retirées reçoivent un avis. Les autres départements s’envoient sur leurs pages.
service-duties-sent = { $count ->
    [one] 1 réunion envoyée.
   *[other] { $count } réunions envoyées.
}
service-duties-count = { $count ->
    [one] 1 attribution
   *[other] { $count } attributions
}
service-week-of = Semaine du { $date }
service-no-duty-types = Pas encore d’attributions
service-no-duty-types-help = Ajoutez les attributions de ce département dans Types d’attribution (Réglages).
service-no-duties-at-meeting = Pas d’attributions de ce département à cette réunion.
service-place-number = Place { $number }
service-duty-optional = Facultative
service-duty-optional-help = Une place vide est acceptable (par exemple un préposé Zoom quand personne ne suit en ligne) : elle ne compte pas comme manquante.
service-choose-duty-help = { $meeting } · { $day } · D’abord ceux qui n’ont rien d’autre cette semaine et sont restés le plus longtemps sans cette attribution.
service-choose-nobody = Personne ne peut faire cette attribution. Donnez le privilège dans Utilisateurs › Privilèges, ou changez qui peut la faire dans Types d’attribution.
service-group-busy-week = A déjà quelque chose cette semaine
service-last-this-duty = Cette attribution { $when }
service-never-this-duty = N’a jamais eu cette attribution
service-last-duty = Dernière attribution { $when }
service-never-duty = N’a jamais eu d’attribution ici
service-duty-types = Types d’attribution
service-duty-types-help = Ce qui se fait aux réunions, par combien de personnes et qui peut le faire. L’ordre ici est celui de la page.
service-duty-add = Ajouter une attribution
service-duty-edit = Modifier l’attribution
service-duty-people = Personnes par réunion
service-duty-people-help = De 1 à 10.
service-duty-who = Qui peut la faire
service-duty-who-people = Personnes choisies
service-duty-who-privilege = Privilège { $privilege }
service-duty-who-nobody = Personne de choisi
service-duty-both-meetings = Les deux réunions
service-duty-saved = Attribution enregistrée.
service-duty-deleted = Attribution supprimée.
service-duty-delete-title = Supprimer cette attribution ?
service-duty-delete-message = Ses places sont retirées des réunions non envoyées. Les réunions envoyées gardent ce qui a été envoyé.
service-stat-with-duty = Ont eu une attribution
service-stat-who-may = parmi ceux qui peuvent
service-stat-per-person = Attributions par personne
service-stat-never = N’en ont jamais eu
service-stat-never-help = sur cette période
service-stat-nobody = Personne ne peut encore faire ces attributions.
service-stat-per-duty = Places remplies par attribution
service-stat-longest = Le plus longtemps sans attribution
service-cleaning-subtitle = { $congregation } · qui nettoie et quand
service-cleaning-add = Ajouter un programme
service-cleaning-edit = Modifier le programme
service-cleaning-times = Dates
service-cleaning-schedules = Programmes
service-cleaning-none = Pas encore de programme de nettoyage
service-cleaning-none-help = Ils apparaissent ici quand le nettoyage est planifié.
service-cleaning-none-help-planner = Ajoutez un programme : après les réunions, toutes les quelques semaines ou une fois par mois, par les groupes de prédication à tour de rôle, par des personnes choisies ou par n’importe qui.
service-cleaning-no-times = Pas de nettoyage ce mois-ci.
service-cleaning-cancelled = Pas de nettoyage
service-cleaning-changed = Modifié
service-cleaning-past = Passé
service-cleaning-away = { $count ->
    [one] 1 absent
   *[other] { $count } absents
}
service-cleaning-group-people = { $group } ({ $count })
service-cleaning-change-help = { $schedule } · Un autre groupe ou d’autres personnes pour cette fois seulement, ou pas de nettoyage.
service-cleaning-change-saved = Cette date est modifiée.
service-cleaning-group = Groupe
service-cleaning-cancel-time = Pas de nettoyage cette fois
service-cleaning-undo-change = Revenir au programme
service-cleaning-when = Quand
service-cleaning-who = Qui
service-cleaning-when-after = Après les réunions
service-cleaning-when-weeks = Toutes les quelques semaines
service-cleaning-when-monthly = Une fois par mois
service-cleaning-after-both = Après la réunion de semaine et celle du week-end
service-cleaning-after-midweek = Après la réunion de semaine
service-cleaning-after-weekend = Après la réunion du week-end
service-cleaning-every-week = Chaque { $weekday }
service-cleaning-every-weeks = Toutes les { $count } semaines, le { $weekday }
service-cleaning-monthly = Le { $nth } { $weekday } du mois
service-cleaning-nth-1 = premier
service-cleaning-nth-2 = deuxième
service-cleaning-nth-3 = troisième
service-cleaning-nth-4 = quatrième
service-cleaning-nth-last = dernier
service-cleaning-every-how-many = Toutes les combien de semaines
service-cleaning-weekday = Jour
service-cleaning-which = Lequel
service-cleaning-time-help = Facultatif.
service-cleaning-who-groups-short = Groupes à tour de rôle
service-cleaning-who-people-short = Personnes choisies
service-cleaning-who-everyone-short = N’importe qui
service-cleaning-who-groups = { $count ->
    [one] Le groupe { $names }
   *[other] { $count } groupes à tour de rôle : { $names }
}
service-cleaning-who-people = { $count } personnes à tour de rôle, { $per } à la fois
service-cleaning-who-everyone = Tout proclamateur à tour de rôle, { $per } à la fois
service-cleaning-times-each = Fois de suite par groupe
service-cleaning-per-time = Personnes à chaque fois
service-cleaning-groups-help = Les groupes se relaient dans l’ordre où vous les choisissez.
service-cleaning-everyone-help = Chaque proclamateur a son tour, par ordre alphabétique ; ceux qui sont absents ce jour-là sont passés.
service-cleaning-dialog-help = Quand a lieu le nettoyage et qui le fait. Ceux qui sont absents sont passés.
service-cleaning-name-placeholder = Par exemple : Après les réunions
service-cleaning-saved = Programme enregistré.
service-cleaning-deleted = Programme supprimé.
service-cleaning-delete-title = Supprimer ce programme ?
service-cleaning-delete-message = Ses dates et leurs modifications sont retirées.
service-cleaning-error-name = Saisissez un nom pour le programme.
service-cleaning-error-name-taken = Il existe déjà un programme avec ce nom.
service-cleaning-error-start = Choisissez le premier jour.
service-cleaning-error-until = La fin ne peut pas être avant le premier jour.
service-cleaning-error-time = Saisissez l’heure au format HH:MM.
service-cleaning-error-meeting = Choisissez au moins une réunion.
service-cleaning-error-every = Choisissez la fréquence.
service-cleaning-error-groups = Choisissez au moins un groupe.
service-cleaning-error-people = Choisissez au moins une personne.
service-cleaning-stat-times = Nettoyages
service-cleaning-stat-cancelled = { $count ->
    [one] 1 sans nettoyage
   *[other] { $count } sans nettoyage
}
service-cleaning-stat-people = Personnes ayant nettoyé
service-cleaning-stat-people-help = au moins une fois
service-cleaning-stat-next = 30 prochains jours
service-cleaning-stat-next-help = nettoyages prévus
service-cleaning-stat-per-group = Nettoyages par groupe
service-cleaning-stat-no-groups = Pas de programme par groupes.
service-cleaning-stat-nobody = Personne n’a nettoyé sur cette période.
service-maintenance-subtitle = { $congregation } · { $open } ouvertes, { $overdue } en retard
service-maintenance-add = Ajouter une tâche
service-maintenance-tags = Catégories et étiquettes
service-maintenance-categories = Catégories
service-maintenance-categories-help = Regroupez les tâches (par exemple électricité, bâtiment, sécurité).
service-maintenance-labels-help = Marquez des tâches de différentes catégories (par exemple urgent, extérieur).
service-maintenance-tab-open = Ouvertes
service-maintenance-tab-done = Faites
service-maintenance-search = Rechercher des tâches
service-maintenance-none-open = Pas de tâche ouverte
service-maintenance-none-done = Pas encore de tâche faite
service-maintenance-none-help = Les tâches ont une date, les personnes qui s’en occupent et une catégorie. Elles font leur compte rendu depuis Mes attributions.
service-maintenance-no-category = Sans catégorie
service-maintenance-done = Faite
service-maintenance-open = Ouverte
service-maintenance-overdue-since = En retard depuis le { $date }
service-maintenance-due-on = Pour le { $date }
service-maintenance-nobody = Personne ne s’en occupe encore
service-maintenance-reported-done = Faite
service-maintenance-reported-not-done = Pas terminée
service-maintenance-dialog-help = Quoi faire, pour quand et qui s’en occupe. Elle reste ouverte jusqu’à ce que quelqu’un dise qu’elle est faite.
service-maintenance-title-placeholder = Par exemple : Vérifier les extincteurs
service-maintenance-date = Date
service-maintenance-every = Répéter tous les (jours)
service-maintenance-every-help = Vide : une fois.
service-maintenance-category = Catégorie
service-maintenance-who = Qui s’en occupe
service-maintenance-who-help = Les personnes avec le privilège Entretien. Ceux qui sont absents à la date sont signalés.
service-maintenance-no-people = Personne n’a encore le privilège Entretien. Donnez-le dans Utilisateurs › Privilèges.
service-maintenance-reports = Comptes rendus
service-maintenance-mark-done = Marquer comme faite
service-maintenance-marked-done = Tâche marquée comme faite.
service-maintenance-saved = Tâche enregistrée.
service-maintenance-deleted = Tâche supprimée.
service-maintenance-delete-title = Supprimer cette tâche ?
service-maintenance-delete-message = Ses comptes rendus sont conservés.
service-maintenance-tag-saved = Enregistré.
service-maintenance-tasks-count = { $count ->
    [one] 1 tâche
   *[other] { $count } tâches
}
service-maintenance-error-gone = Cette tâche n’existe plus.
service-maintenance-error-not-yours = Seules les personnes qui s’occupent d’une tâche peuvent en rendre compte.
service-maintenance-error-date = Choisissez une date valide.
service-maintenance-error-note = Dites ce qui manque, pour que les autres sachent pourquoi elle reste ouverte.
service-maintenance-error-tag-name = Saisissez un nom.
service-maintenance-error-tag-taken = Ce nom est déjà utilisé.
service-maintenance-stat-overdue = En retard
service-maintenance-stat-reports = Déclarées faites
service-maintenance-stat-by-category = Tâches par catégorie
service-maintenance-stat-category-detail = { $open } ouvertes · { $overdue } en retard · { $done } faites
service-maintenance-stat-done-per-month = Déclarées faites par mois
service-maintenance-stat-person-detail = { $done } faites · { $not_done } pas terminées
service-export-title = Exporter { $what }
service-export-empty = Il n’y a rien à exporter pour ces mois.
service-export-lines = { $count ->
    [one] 1 ligne
   *[other] { $count } lignes
}
service-export-meeting = Réunion
service-export-duties-help = Chaque réunion des mois choisis, une ligne par réunion, avec qui a chaque attribution.
service-export-cleaning-help = Chaque nettoyage des mois choisis, avec qui nettoie.
service-export-maintenance-help = Chaque tâche avec sa catégorie, son état, ses personnes et son dernier compte rendu.
service-export-state = État
service-export-last-report = Dernier compte rendu
service-cleaning-schedule = Programme
service-maintenance-error-future = Le jour où elle a été faite ne peut pas être dans le futur.
service-maintenance-done-on = Faite le
service-maintenance-done-on-help = Le jour où elle a été faite ; la prochaine date compte à partir de ce jour.

service-maintenance-tag-delete-title = Supprimer « { $name } » ?
service-maintenance-tag-delete-message = Les tâches qui l’utilisent gardent leurs autres informations.
service-together-title = Attribuer ensemble
service-together-switch = Les partenaires sont attribués ensemble
service-together-switch-help = En remplissant un mois, les partenaires (par exemple un couple) sont mis dans le même créneau quand les deux peuvent venir. S’ils n’ont aucun créneau disponible en commun, ils sont attribués séparément.
service-together-count = { $count ->
    [one] 1 paire
   *[other] { $count } paires
}
service-together-families = Associer les familles
service-together-families-done = { $count ->
    [one] 1 nouvelle paire depuis les familles.
   *[other] { $count } nouvelles paires depuis les familles.
}
service-together-nobody = Aucun partenaire
service-together-with = Avec { $names }
service-together-dialog-help = Choisissez quelqu’un pour indiquer avec qui il peut être attribué.
service-together-family = Famille
service-together-partners-of = Partenaires de { $name }
service-together-partners-help = Ils sont attribués ensemble quand les deux peuvent venir. Les membres de la famille apparaissent en premier.
service-together-saved = Partenaires enregistrés.
service-apart-title = Ne pas affecter ensemble
service-apart-help = Le remplissage d'un mois ne met jamais ces personnes dans le même créneau. Les choisir à la main affiche un avertissement.
service-apart-count = { $count ->
    [one] 1 paire
   *[other] { $count } paires
}
service-apart-dialog-help = Choisissez quelqu'un pour indiquer avec qui il n'est jamais affecté.
service-apart-from = Pas avec { $names }
service-apart-of = Séparer { $name }
service-apart-people-help = Ils ne sont jamais dans le même créneau. Une personne choisie ici n'est plus un partenaire.
service-apart-tag = Pas ensemble
service-apart-warning = Personnes à ne pas mettre ensemble
service-apart-warning-help = Ces personnes ne sont pas affectées ensemble : { $names }.
service-together-always-title = Toujours ensemble
service-together-always-help = Activé : si les deux peuvent venir, le remplissage d'un mois met les deux dans le créneau ou aucun. Désactivé : ensemble si possible.
service-together-always-with = Toujours avec { $name }
service-together-suggested = Partenaires d'une personne de ce créneau
service-together-with-always = Avec { $names } · { $count } toujours
service-shifts-schedules = Horaires
service-shifts-schedule = Horaire
service-shifts-add-schedule = Ajouter un horaire
service-shifts-schedule-on = Actif
service-shifts-schedule-saved = Horaire enregistré.
service-shifts-schedule-deleted = Horaire supprimé.
service-shifts-delete-schedule-title = Supprimer cet horaire ?
service-shifts-schedules-locked = Seuls les planificateurs peuvent modifier les horaires
service-shifts-no-schedules-title = Aucun horaire pour l’instant
service-shifts-no-schedules-yet = Aucun horaire pour l’instant.
service-shifts-availability-per-schedule = Disponibilité par horaire
service-filter-kept-apart = Séparé de quelqu’un
service-filter-not-kept-apart = Séparé de personne
service-filter-has-partners = A des partenaires
service-filter-no-partner = Sans partenaire
service-filter-chosen = Choisis
service-filter-chosen-yes = Choisi
service-filter-chosen-no = Pas choisi
service-filter-supervisor = Responsable de créneau
service-filter-supervisor-yes = Responsable
service-filter-supervisor-no = Pas responsable
service-filter-nobody = Personne ne correspond à la recherche et aux filtres.
