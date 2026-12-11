# people : français (vous ; apostrophe ’ ; espace avant : ? !).
# Familles, groupes de prédication, privilèges, absences, événements.

## Commun à cette partie

people-all-users = Tous les utilisateurs
people-members = Membres
people-members-count = { $count ->
    [one] { $count } membre
   *[other] { $count } membres
}
people-people-shown = { $total ->
    [one] { $shown } sur { $total } personne
   *[other] { $shown } sur { $total } personnes
}
people-whole-congregation = Toute l’assemblée
people-chosen-people = Personnes choisies
people-first-day = Premier jour
people-last-day = Dernier jour
people-choose = Choisir…
people-choose-person = Choisissez une personne…
people-close = Fermer
people-continue = Continuer
people-please-check = À vérifier
people-check-fields = Vérifiez les champs en rouge.
people-delete-named = Supprimer { $name } ?
people-deleted-named = { $name } a été supprimé.
people-after-saving = Après l’enregistrement
people-when = Quand
people-when-now = En cours
people-when-away-now = Absent maintenant
people-when-upcoming = À venir
people-when-past = Passés
people-status-current = Actuels

## Erreurs (vérifiées avant l’enregistrement)

people-error-title = Saisissez un titre.
people-error-first-day = Indiquez le premier jour.
people-error-last-day = Indiquez le dernier jour.
people-error-last-before-first = Le dernier jour ne peut pas être avant le premier.
people-error-person = Choisissez une personne.
people-error-person-or-congregation = Choisissez une personne ou toute l’assemblée.
people-error-event-people = Choisissez au moins une personne, ou faites-le pour toute l’assemblée.

## Familles

people-family-of = Famille de { $name }
people-families-subtitle = { $congregation } · Les familles, leur chef et les liens entre les membres
people-families-search = Rechercher par nom de membre
people-families-shown = { $total ->
    [one] { $shown } sur { $total } famille
   *[other] { $shown } sur { $total } familles
}
people-families-none = Aucune famille pour l’instant
people-families-none-help = Ajoutez une famille, ou ajoutez un proche sur la page d’une personne.
people-families-none-match = Aucune famille ne correspond
people-size-5-or-more = 5 ou plus
people-family-add = Ajouter une famille
people-family-add-help = Choisissez deux personnes qui ne sont pas encore dans une famille. Vous pourrez ajouter d’autres membres sur la page de la famille.
people-family-add-error = Choisissez le chef de famille, une autre personne et leur lien.
people-family-added = Famille ajoutée.
people-family-head-help = Le contact principal de la famille.
people-family-head-help-named = Le contact principal de la famille. La famille porte le nom de son chef.
people-family-another-member = Autre membre
people-family-relation-to-head = Lien avec le chef de famille
people-family-not-found = Famille introuvable
people-family-missing = Cette famille n’existe pas
people-family-missing-help = Elle a peut-être été supprimée.
people-family-member = Membre de la famille
people-family-head-saved = Chef de famille enregistré.
people-family-delete = Supprimer la famille
people-family-moved-title = Cette famille est partie
people-family-moved-help = Tous ses membres sont partis. Ils sont conservés pendant 1 an.
people-family-relationships-hint = Les liens sont indiqués du point de vue du chef de famille. Pour changer un lien, ouvrez la personne et utilisez sa carte Famille.
people-family-remove-member = Retirer de la famille
people-family-removed-last = Retiré. Il ne restait qu’un membre, la famille a donc été supprimée.
people-family-member-removed = Retiré de la famille.
people-family-delete-message = La famille est supprimée. Ses membres et leurs données restent ; ils n’ont simplement plus de famille.
people-family-deleted = Famille supprimée.
people-family-member-added = Membre ajouté.
people-family-add-member = Ajouter un membre
people-family-add-member-help = Seules les personnes qui ne sont pas dans une famille sont proposées.
people-family-relation-to = Lien avec { $name }

## Groupes de prédication

people-group-role = Rôle
people-group-assistant-named = Adjoint : { $name }
people-group-no-leaders = Pas encore de responsable ni d’adjoint
people-groups-export-title = { $congregation } · Groupes de prédication
people-groups-export-subtitle = { $groups ->
    [one] { $groups } groupe
   *[other] { $groups } groupes
} · { $people ->
    [one] { $people } personne
   *[other] { $people } personnes
}
people-group-no-overseer = Pas de responsable
people-group-no-assistant = Pas d’adjoint
people-group-irregular-count = { $count ->
    [one] { $count } irrégulier ou inactif
   *[other] { $count } irréguliers ou inactifs
}
people-groups-nothing-to-export = Il n’y a encore aucun groupe à exporter.
people-groups-subtitle = { $congregation } · Groupes, responsables et adjoints
people-groups-csv-description = Tous les groupes, une ligne par personne
people-group-add = Ajouter un groupe
people-groups-unassigned = { $count ->
    [one] { $count } proclamateur n’est dans aucun groupe
   *[other] { $count } proclamateurs ne sont dans aucun groupe
}
people-groups-unassigned-help = Chaque proclamateur devrait faire partie d’un groupe de prédication.
people-groups-show-unassigned = Les afficher
people-groups-none = Aucun groupe de prédication pour l’instant
people-groups-none-help = Créez les groupes de { $congregation }, puis ajoutez leurs proclamateurs.
people-groups-search = Rechercher par groupe ou nom de membre
people-groups-shown = { $total ->
    [one] { $shown } sur { $total } groupe
   *[other] { $shown } sur { $total } groupes
}
people-groups-none-match = Aucun groupe ne correspond
people-groups-none-match-help = Essayez une autre recherche.
people-group-not-found = Groupe introuvable
people-group-missing = Ce groupe n’existe pas
people-group-missing-help = Il a peut-être été supprimé.
people-group-new = Nouveau groupe
people-group-new-subtitle = Un groupe de proclamateurs avec un responsable et un adjoint.
people-group-delete-consequence = { $count ->
    [one] { $count } personne n’aura plus de groupe de prédication, sauf si elle dirige un autre groupe.
   *[other] { $count } personnes n’auront plus de groupe de prédication, sauf si elles dirigent un autre groupe.
}
people-group-added = Groupe ajouté. Ajoutez maintenant ses membres.
people-group-name-help = Par exemple le quartier ou le lieu où le groupe se réunit.
people-group-overseer = Responsable du groupe
people-group-assistant = Adjoint du groupe
people-group-leaders-help = Uniquement des frères baptisés. Les anciens et les assistants ministériels apparaissent en premier. Le responsable et l’adjoint sont toujours membres du groupe.
people-group-no-members = Pas encore de membres.
people-group-remove-member = Retirer du groupe
people-group-member-removed = Retiré du groupe.
people-activity-active-help = Un rapport chaque mois
people-activity-irregular-help = Quelques mois sans rapport
people-activity-inactive-help = Aucun rapport en 6 mois
people-activity-period = Rapports d’activité des 6 derniers mois complets.
people-age-years = { $age } ans
people-group-all-birthdays = Tous les membres ont une date de naissance
people-group-birthdays = { $count ->
    [one] { $count } membre sur { $total } a une date de naissance
   *[other] { $count } membres sur { $total } ont une date de naissance
}
people-group-in-numbers = Les membres en chiffres
people-appointed = Nommés
people-group-pioneers-help = Pionniers permanents et spéciaux, missionnaires
people-group-continuous-auxiliary = Pionniers auxiliaires permanents
people-every-month = Chaque mois
people-average-age = Âge moyen
people-group-after-saving-help = Vous pourrez ajouter les membres du groupe.
people-group-delete-message = Le groupe est supprimé. Ses membres et leurs données restent.
people-group-now-in = actuellement dans { $group }
people-group-leads = dirige { $group }
people-group-candidate-no-group = { $kind } · sans groupe
people-group-add-members = Ajouter des membres
people-group-add-members-help = Seuls les proclamateurs sans groupe sont proposés. Pour changer quelqu’un de groupe, retirez-le d’abord de son groupe.
people-group-add-members-count = { $count ->
    [one] Ajouter { $count } membre
   *[other] Ajouter { $count } membres
}
people-group-members-added = { $count ->
    [one] { $count } membre ajouté.
   *[other] { $count } membres ajoutés.
}
people-group-everyone-has-group = Tous les proclamateurs sont déjà dans un groupe.
people-group-no-candidates-match = Personne sans groupe ne correspond à cette recherche.

## Privilèges

people-privileges-title = Privilèges
people-privileges-subtitle = { $congregation } · Ce à quoi chaque personne peut participer
people-privilege = Privilège
people-no-privileges = Aucun privilège
people-by-person = Par personne
people-by-privilege = Par privilège
people-privileges-open-person-hint = Pour ouvrir plutôt la page d’une personne, utilisez Utilisateurs › Tous les utilisateurs.
people-privilege-holders-title = Qui a ce privilège
people-privilege-who-may = Qui peut l’avoir : { $rule }. { $holders ->
    [one] { $holders } sur { $eligible } l’a.
   *[other] { $holders } sur { $eligible } l’ont.
}
people-privilege-nobody-eligible = Personne ici ne peut avoir ce privilège
people-privilege-nobody-eligible-help = Changez les filtres ou choisissez un autre privilège.
people-privilege-hidden = { $count ->
    [one] { $count } personne de la liste ne peut pas avoir ce privilège ; elle n’est donc pas affichée.
   *[other] { $count } personnes de la liste ne peuvent pas avoir ce privilège ; elles ne sont donc pas affichées.
}
people-privileges-not-shown = { $count ->
    [one] { $count } privilège n’est pas affiché : le type « { $kind } » ne peut pas l’avoir.
   *[other] { $count } privilèges ne sont pas affichés : le type « { $kind } » ne peut pas les avoir.
}
people-privileges-dialog-title = Privilèges · { $name }
people-privileges-dialog-help = Touchez pour donner ou retirer un privilège. Les changements sont enregistrés aussitôt.
people-privileges-visitors = Les visiteurs n’ont pas de privilèges.
people-privileges-none-yet = Pas encore de privilèges.
people-privileges-edit = Modifier les privilèges

# Qui peut avoir un privilège
people-rule-baptised-male = Frères baptisés
people-rule-male = Frères, y compris les étudiants de la Bible
people-rule-baptised = Proclamateurs baptisés
people-rule-anyone = Tous sauf les visiteurs

# Sections des privilèges
people-section-both-meetings = Les deux réunions
people-section-duties = Tâches
people-section-other = Prédication et soin

# Les privilèges
people-privilege-mw-chairman-full = Président (réunion de semaine)
people-privilege-we-chairman-full = Président (réunion de week-end)
people-privilege-aux-chairman = Président de la salle annexe
people-privilege-treasures = Joyaux de la Parole de Dieu
people-privilege-gems = Perles spirituelles
people-privilege-bible-reading = Lecture de la Bible
people-privilege-ministry-discussion = Discussion sur la prédication
people-privilege-starting = Engage la conversation
people-privilege-following-up = Entretiens l’intérêt
people-privilege-making-disciples = Fais des disciples
people-privilege-assistant = Interlocuteur
people-privilege-student-talk = Exposé d’élève
people-privilege-living = Vie chrétienne
people-privilege-cbs-conductor = Étude biblique de l’assemblée
people-privilege-cbs-reader = Lecteur de l’étude biblique de l’assemblée
people-privilege-public-talk-away = Discours public dans d’autres assemblées
people-privilege-wt-conductor = Conducteur de l’Étude de La Tour de Garde
people-privilege-wt-reader = Lecteur de l’Étude de La Tour de Garde
people-privilege-interpreter = Interprète
people-privilege-attendant = Préposé à l’accueil
people-privilege-zoom = Préposé à Zoom
people-privilege-entrance = Préposé à l’entrée
people-privilege-stage = Estrade
people-privilege-audio = Audio
people-privilege-video = Vidéo
people-privilege-microphones = Micros
people-privilege-cleaning = Nettoyage
people-privilege-hospitality = Hospitalité
people-privilege-elderly-care = Aide aux personnes âgées

## Absences

people-absences-title = Absences
people-absences-subtitle = { $congregation } · Qui est absent et quand. Les programmes n’attribuent rien aux personnes absentes.
people-absence = Absence
people-absence-add = Ajouter une absence
people-absence-who = Qui
people-absence-one-person = Une personne
people-absences-shown = { $total ->
    [one] { $shown } sur { $total } absence
   *[other] { $shown } sur { $total } absences
}
people-absences-none = Aucune absence ici
people-absences-none-help = Ajoutez-en une, ou changez les filtres.
people-absence-everyone-tag = Tout le monde
people-absence-event-tag = Événement
people-absence-event-title = Absence liée à un événement
people-absence-event-alert = Modifiée avec son événement
people-absence-from-event = Elle vient de l’événement « { $title } » ({ $period }). Elle change avec l’événement : ouvrez Événements pour la modifier ou la supprimer.
people-absence-from-hidden-event = Elle vient d’un événement que vous ne pouvez pas voir. Elle change avec l’événement.
people-open-events = Ouvrir les événements
people-absence-saved = { $count ->
    [one] Absence enregistrée.
   *[other] Absence enregistrée pour { $count } personnes.
}
people-absences-deleted = { $count ->
    [one] Absence supprimée.
   *[other] { $count } absences supprimées.
}
people-absence-family-title = La famille est-elle aussi absente ?
people-absence-family-help = { $name } est absent { $period }. Choisissez les membres de la famille qui sont aussi absents.
people-absence-only = Seulement { $name }
people-absence-save-for = Enregistrer pour { $count } personnes
people-absence-dialog-help = Du premier au dernier jour (inclus), pour une personne ou toute l’assemblée.
people-absence-notes-help = Facultatif. Affiché seulement ici, pas dans la liste.
people-absence-delete-title = Supprimer cette absence ?
people-absence-delete-family-help = Ces membres de la famille ont la même absence. Choisissez de qui supprimer aussi l’absence.
people-absence-delete-message = Les programmes pourront de nouveau leur attribuer ces jours-là.

## Événements

people-events-title = Événements
people-events-subtitle = { $congregation } · Assemblées, le Mémorial, la visite du responsable de circonscription et plus
people-event = Événement
people-event-add = Ajouter un événement
people-view-list = Liste
people-view-calendar = Calendrier
people-event-for = Pour
people-events-search = Rechercher des événements
people-events-shown = { $total ->
    [one] { $shown } sur { $total } événement
   *[other] { $shown } sur { $total } événements
}
people-events-none = Aucun événement pour l’instant
people-events-none-match = Aucun événement ne correspond
people-events-none-help = Ajoutez un événement, ou changez les filtres.
people-event-away-tag = Absents des réunions
people-events-none-in-month = Aucun événement ce mois-ci.
people-event-absence-help-everyone = Toute l’assemblée est absente de ses propres réunions ces jours-là (par exemple lors d’une assemblée). Cela apparaît dans Utilisateurs › Absences.
people-event-absence-help-people = Les personnes choisies sont absentes des réunions ces jours-là. Cela apparaît dans Utilisateurs › Absences.
people-event-private-help = Seuls ces personnes et les administrateurs voient cet événement. { $count ->
    [one] { $count } choisie.
   *[other] { $count } choisies.
}
people-event-saved = Événement enregistré.
people-event-added = Événement ajouté.
people-event-dialog-help = Choisissez un type pour remplir le titre et les jours habituels, puis modifiez ce qu’il faut.
people-event-title-placeholder = Par exemple : Journée de nettoyage de la Salle du Royaume
people-event-absence-everyone = Créer une absence pour toute l’assemblée
people-event-absence-people = Créer une absence pour les personnes choisies
people-event-delete-title = Supprimer cet événement ?
people-event-delete-with-absences = L’événement et les absences qu’il a créées sont supprimés.
people-event-delete-message = L’événement est supprimé.
people-event-deleted = Événement supprimé.

# Types d’événement ; aussi le titre d’un nouvel événement.
people-event-kind-regional-convention = Assemblée régionale
people-event-kind-circuit-assembly = Assemblée de circonscription
people-event-kind-memorial = Mémorial
people-event-kind-co-visit = Visite du responsable de circonscription
people-event-kind-custom = Autre événement
people-privilege-maintenance = Entretien
people-limit-reached = Une assemblée garde au plus { $max } personnes, y compris celles qui sont parties. Supprimez d’abord quelqu’un qui est parti.
people-error-absence-not-yours = Vous ne pouvez modifier que les absences que vous avez ajoutées vous-même.
people-my-absences = Mes absences
people-my-absences-subtitle = Quand vous êtes absent, pour qu’on ne vous attribue rien ces jours-là
people-my-absences-none = Aucune absence
people-my-absences-none-help = Ajoutez les jours où vous serez absent (vacances, voyage, séjour à l’hôpital). Personne ne vous attribuera rien ces jours-là.
people-my-absences-others-help = Les absences que l’assemblée a ajoutées pour vous se modifient seulement sur la page Absences.
people-my-absence-dialog-help = Les jours où vous êtes absent, inclus. Les responsables les voient ; eux seuls lisent les notes.
people-absence-by-congregation = Ajoutée par l’assemblée
people-absence-own-tag = Ajoutée par la personne
people-absence-own-title = { $name } a ajouté cette absence
people-absence-own-help = Elle l’a ajoutée dans Mes absences, et elle seule peut la modifier.
people-absence-witnessing-only = Seulement le témoignage public et les réunions pour la prédication
people-absence-witnessing-only-help = La personne reçoit toujours des parties aux réunions et d'autres tâches. Seuls les créneaux de témoignage public et les réunions pour la prédication l'écartent.
people-absence-witnessing-tag = Prédication seulement
