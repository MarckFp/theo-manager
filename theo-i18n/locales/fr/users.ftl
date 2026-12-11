# users : français (vouvoiement, phrases courtes).

## Tous les utilisateurs : liste, filtres et export

users-all-users = Tous les utilisateurs
users-all-users-subtitle = { $congregation } · Proclamateurs, étudiants de la Bible et visiteurs
users-count = { $total ->
    [one] { $shown } sur { $total } utilisateur
   *[other] { $shown } sur { $total } utilisateurs
}
users-people-of-total = { $total ->
    [one] { $shown } sur { $total } personne
   *[other] { $shown } sur { $total } personnes
}
users-you = Vous
users-add-user = Ajouter un utilisateur
users-empty-title = Aucun utilisateur pour l’instant
users-empty-description = Ajoutez les proclamateurs, étudiants de la Bible et visiteurs de { $congregation }.
users-no-match = Aucun utilisateur ne correspond
users-card-moved = Parti le { $moved } · supprimé le { $removed }
users-facet-current = Actuels
users-facet-not-anointed = Non oint
users-facet-consent = Consentement
users-facet-consent-yes = Consentement enregistré
users-facet-consent-no = Aucun consentement enregistré
users-facet-emergency = Contact d’urgence
users-facet-emergency-yes = A des contacts d’urgence
users-facet-emergency-no = Aucun contact d’urgence
users-facet-no-labels = Aucune étiquette
users-describe-search = Recherche : « { $query } »
users-describe-filter = { $filter } : { $values }
users-describe-or = {" "}ou{" "}
users-list-and = {" "}et{" "}
users-export-note = Les fichiers exportés ne sont pas chiffrés. Gardez-les en lieu sûr et supprimez-les quand vous n’en avez plus besoin.
users-export-pdf-help = Pour imprimer ou partager
users-export-docx-help = Pour modifier avant d’imprimer
users-export-csv-help = Tous les champs, pour les tableurs
users-export-nothing = Il n’y a rien à exporter. Modifiez d’abord les filtres.
users-export-subtitle = { $count ->
    [one] { $filters } · { $count } utilisateur · { $date }
   *[other] { $filters } · { $count } utilisateurs · { $date }
}

## Partis

users-moved-away-subtitle = Conservés 1 an après leur départ, puis supprimés définitivement.
users-moved-away-empty-title = Personne n’est parti
users-moved-away-empty-description = Quand quelqu’un part dans une autre assemblée, ouvrez sa page et choisissez Parti. La personne reste ici pendant 1 an.

## Page de la personne

users-not-found-title = Utilisateur introuvable
users-not-found-heading = Cet utilisateur n’existe pas
users-not-found-description = Il a peut-être été supprimé.
users-new-title = Nouvel utilisateur
users-new-subtitle = Ajoutez un proclamateur, un étudiant de la Bible ou un visiteur.
users-added = Utilisateur ajouté.
users-check-fields = Vérifiez les champs en rouge.
users-autosave = Les modifications sont enregistrées automatiquement.
users-card-personal = Informations personnelles
users-card-contact = Coordonnées
users-card-data-protection = Protection des données et notes
users-choose = Choisir…
users-birthday = Date de naissance
users-age-years = Âge : { $years } ans
users-baptised-years = Baptisé : { $years } ans
users-baptism-date = Date de baptême
users-pioneer-number = Numéro de pionnier
users-address-line-1 = Adresse, ligne 1
users-address-line-2 = Adresse, ligne 2
users-postal-code = Code postal
users-city = Ville
users-consent-date = Date de consentement
users-consent-date-field = Date du consentement personnel
users-consent-date-help = La date à laquelle cette personne a accepté que l’assemblée conserve ses données.
users-notes-help = Seulement ce dont l’assemblée a besoin. 2 000 caractères au maximum.
users-type-since = Type depuis
users-type-since-help = Les rapports avant ce mois suivent le type précédent : { $previous }.
users-group-help-leads = Aussi { $roles }, et donc membre de ce groupe.
users-lead-overseer-of = responsable de { $group }
users-lead-assistant-of = adjoint de { $group }
users-group-only-publishers = Seuls les proclamateurs peuvent être dans un groupe de prédication.
users-infirm-help = Ne peut pas prêcher comme d’habitude, par exemple à cause de l’âge ou d’une maladie. Son objectif d’heures est alors considéré comme atteint.
users-cleanup-title-existing = Pas encore enregistré : cette modification entraîne aussi
users-cleanup-title-new = À l’enregistrement
users-not-saved-title = Non enregistré
users-not-saved-text = Corrigez les champs en rouge pour enregistrer vos modifications.
users-this-is-you = C’est vous
users-this-is-you-text = Votre compte est lié à cette personne : vos attributions et vos rapports sont ceux de cette personne.
users-after-saving = Après l’enregistrement
users-after-saving-cloud = Vous pourrez ajouter des étiquettes, des liens familiaux et des contacts d’urgence, et inviter cette personne à utiliser l’application.
users-after-saving-local = Vous pourrez ajouter des étiquettes, des liens familiaux et des contacts d’urgence.
users-moved-banner-title = Parti le { $date }
users-moved-banner-text = Theo Manager supprime définitivement cette personne et son historique le { $date }. D’ici là, vous pouvez encore la modifier ou la faire revenir.
users-moved-back = { $name } est de nouveau un utilisateur actuel. Choisissez son groupe de prédication.

## Départ

users-move-title = { $name } est parti
users-move-description = La personne quitte les utilisateurs actuels et est conservée 1 an, puis supprimée définitivement avec son historique.
users-move-date = Date du départ
users-move-date-error = Saisissez une date qui n’est pas dans le futur.
users-move-invite-error = L’invitation n’a pas pu être annulée, donc rien n’a changé : { $error }
users-moved-away-done = Marqué comme parti.
users-move-family = La famille est partie aussi
users-move-family-help = { $names } partent aussi et restent une famille.
users-move-consequences-title = Cela change aussi

## Suppression

users-delete-self-title = Vous ne pouvez pas vous supprimer
users-delete-self-local = C’est une assemblée Locale : vous en êtes le seul utilisateur, vous ne pouvez donc pas vous en supprimer.
users-delete-self-only-admin = Vous êtes le seul administrateur. Nommez d’abord quelqu’un d’autre administrateur (Utilisateurs › Autorisations), puis vous pourrez partir.
users-delete-self-confirm-title = Vous supprimer de { $congregation } ?
users-delete-self-message = Vous perdez votre accès à { $congregation } : elle est retirée de vos assemblées. Un administrateur peut vous inviter à nouveau.
users-left-congregation = Vous avez quitté l’assemblée.
users-remove-account-first = Retirez d’abord le compte
users-delete-title = Supprimer { $name } ?
users-delete-message = La personne disparaît des listes, des filtres et des exports. Les attributions et rapports passés gardent son nom. Une invitation en cours ne fonctionne plus.
users-delete-invite-error = L’invitation n’a pas pu être annulée, donc rien n’a été supprimé : { $error }
users-deleted = { $name } a été supprimé.

## Compte et invitation

users-account = Compte
users-account-none = Aucun compte. Invitez cette personne pour qu’elle voie ses attributions, ajoute ses absences et envoie ses rapports.
users-remove-account = Retirer le compte
users-remove-account-title = Retirer le compte de { $name } ?
users-remove-account-description = La personne ne peut plus ouvrir cette assemblée. Elle reste dans Tous les utilisateurs.
users-account-removed-full = Compte retiré. Communiquez en personne le nouveau mot de passe de l’assemblée aux autres membres à accès complet.
users-account-removed = Compte retiré. Ses clés ont été remplacées.
users-remove-account-keys = Le serveur la refuse aussitôt. Les clés qu’elle détenait sont remplacées : les nouvelles données utilisent de nouvelles clés que seuls les membres restants reçoivent. Ce qui se trouve déjà sur ses appareils ne peut pas être récupéré.
users-checking-access = Vérification de son accès…
users-full-access-title = Cette personne a un accès complet
users-full-access-text = Elle connaît le mot de passe de l’assemblée, qui est donc remplacé aussi. Notez le nouveau maintenant et communiquez-le en personne aux autres membres à accès complet ; ils continuent d’ouvrir l’assemblée avec le mot de passe de leur compte.
users-new-congregation-password = Nouveau mot de passe de l’assemblée
users-invite-title = Inviter { $name }
users-invite-description = La personne reçoit son propre compte, lié à cette fiche.
users-link-copied = Lien copié.
users-link-copy-failed = Le lien n’a pas pu être copié. Sélectionnez-le et copiez-le.
users-create-invitation = Créer l’invitation
users-invitation-created = Invitation créée. Envoyez le lien en privé.
users-invite-send-title = Envoyez ce lien à { $name } en privé
users-invite-send-text = En personne ou dans un message privé. Il n’est affiché que maintenant : copiez-le avant de fermer cette fenêtre. Il fonctionne une fois et expire après 48 heures.
users-invite-preset = Ce que la personne peut faire
users-invite-preset-help = Un point de départ : vous pourrez modifier ses autorisations après son arrivée, dans Utilisateurs › Autorisations.
users-invite-admin-option = Administrateur : accès complet
users-invite-admin-warning = Accès complet : après avoir rejoint, la personne saisit aussi le mot de passe de l’assemblée. Communiquez-le-lui en personne, jamais dans le lien ou un message.
users-invite-member-note = La personne ouvre l’assemblée avec le mot de passe de son propre compte ; elle n’a jamais besoin du mot de passe de l’assemblée. Le lien ne lui donne que les clés de ce qu’elle peut lire.
users-invite-link-note = Le lien fonctionne une fois et expire après 48 heures. Il ne contient jamais le mot de passe de l’assemblée.
users-invite-cancelled = L’invitation a été annulée. Son lien ne fonctionne plus.
users-invite-expired = Invitation expirée
users-invite-expired-text = Le lien a expiré le { $date } sans avoir été utilisé. Annulez-le, puis créez-en un nouveau.
users-cancel-invite = Annuler l’invitation
users-invited = Invité
users-invite-waiting-until = En attente de son arrivée ; le lien fonctionne jusqu’au { $date }. Il a été affiché une fois, à sa création. Perdu ? Annulez l’invitation et créez-en une nouvelle.
users-invite-waiting = En attente de son arrivée. Le lien a été affiché une fois, à sa création ; il fonctionne une fois et expire après 48 heures. Perdu ? Annulez l’invitation et créez-en une nouvelle.
users-invite-send-sample = Envoyez ce lien en privé, par exemple en personne ou dans un message privé. Il fonctionne une fois et expire après 48 heures.
users-linked = Lié
users-linked-text = Se connecte en tant que @{ $username }. Autorisations : { $permissions }.
users-edit-permissions = Modifier les autorisations

## Famille

users-family-member = Membre de la famille
users-choose-person = Choisir une personne…
users-relative-error = Choisissez une personne et un lien de parenté.
users-relative-added = Parent ajouté.
users-family-is-head = Chef de famille.
users-family-of = Famille de { $head }.
users-family-head-changed = Chef de famille modifié.
users-leave-family = Quitter la famille
users-left-family-new-head = Retiré de la famille. { $name } est maintenant le chef de famille.
users-left-family = Retiré de la famille.
users-no-family = Pas dans une famille. Ajoutez un parent pour en créer une.
users-relative = Parent
users-relative-kind = Ce parent est son
users-add-relative = Ajouter un parent
users-relation-father = Père
users-relation-mother = Mère
users-relation-spouse = Conjoint
users-relation-son = Fils
users-relation-daughter = Fille
users-relation-brother = Frère
users-relation-sister = Sœur
users-relation-other = Autre parent
users-relation-error-same-person = Choisissez une autre personne.
users-relation-error-gender = { $kind ->
    [father] { $name } ne peut pas être le père (vérifiez le sexe).
    [mother] { $name } ne peut pas être la mère (vérifiez le sexe).
    [son] { $name } ne peut pas être le fils (vérifiez le sexe).
    [daughter] { $name } ne peut pas être la fille (vérifiez le sexe).
    [brother] { $name } ne peut pas être le frère (vérifiez le sexe).
    [sister] { $name } ne peut pas être la sœur (vérifiez le sexe).
   *[other] { $name } ne peut pas avoir ce lien de parenté (vérifiez le sexe).
}
users-relation-error-exists = Ces deux personnes ont déjà un lien de parenté.
users-relation-error-one-spouse = Une personne ne peut avoir qu’un seul conjoint.
users-relation-error-other-family = { $name } est déjà dans la famille de { $head }. Retirez d’abord cette personne de cette famille.

## Contacts d’urgence

users-emergency-contacts = Contacts d’urgence
users-emergency-contact = Contact d’urgence
users-no-emergency-contact = Aucun contact d’urgence pour l’instant.
users-add-emergency-contact = Ajouter un contact d’urgence
users-emergency-contact-saved = Contact d’urgence enregistré.
users-emergency-contact-deleted = Contact d’urgence supprimé.
users-emergency-contact-description = Quelqu’un à appeler quand cette personne est injoignable ou a besoin d’aide.
users-contact-someone-else = Quelqu’un d’autre (saisir ci-dessous)
users-contact-from-family = Dans la famille
users-contact-from-family-help = Remplit ses coordonnées. La plupart des contacts d’urgence sont hors de l’assemblée : saisissez-les alors ci-dessous.
users-contact-notes-help = Par exemple leur lien de parenté.
users-contact-delete-title = Supprimer ce contact d’urgence ?
users-contact-delete-message = Le contact est retiré de cette personne.
users-contact-error-name = Saisissez le prénom et le nom.

## Étiquettes

users-labels-none-congregation = L’assemblée n’a pas encore d’étiquettes.
users-labels-description = Étiquettes de l’assemblée. Attribuez-les aux personnes et filtrez par étiquette dans Tous les utilisateurs.
users-labels-none = Aucune étiquette pour l’instant.
users-labels-count = { $count ->
    [one] { $count } étiquette.
   *[other] { $count } étiquettes.
}
users-label-saved = Étiquette enregistrée.
users-label-added = Étiquette ajoutée.
users-label-deleted = Étiquette supprimée.
users-label-preview = Aperçu
users-label-change = Modifier l’étiquette
users-label-new = Nouvelle étiquette
users-label-placeholder = Par exemple : A besoin d’être véhiculé
users-colour = Couleur
users-label-save = Enregistrer l’étiquette
users-label-add = Ajouter l’étiquette
users-label-delete-title = Supprimer cette étiquette ?
users-label-delete-message = L’étiquette est retirée de tous ceux qui l’ont.
users-label-error-name-missing = Saisissez un nom pour l’étiquette.
users-label-error-name-taken = Une étiquette porte déjà ce nom.
users-color-gray = Gris
users-color-blue = Bleu
users-color-green = Vert
users-color-yellow = Jaune
users-color-red = Rouge

## Vérifications et effets d’une modification

users-unknown-person = Personne inconnue
users-error-unknown-person = Personne inconnue.
users-error-type-since-missing = Choisissez le mois où le type a commencé.
users-error-type-since-future = Le type ne peut pas commencer dans un mois futur.
users-error-first-name = Saisissez le prénom.
users-error-last-name = Saisissez le nom.
users-error-gender = Choisissez le sexe.
users-error-email = Saisissez une adresse e-mail comme nom@example.org.
users-error-birthday-invalid = Saisissez la date de naissance sous forme de date.
users-error-birthday-future = La date de naissance ne peut pas être dans le futur.
users-error-baptism-date-invalid = Saisissez la date de baptême sous forme de date.
users-error-baptism-date-future = La date de baptême ne peut pas être dans le futur.
users-error-consent-date-invalid = Saisissez la date de consentement sous forme de date.
users-error-consent-date-future = La date de consentement ne peut pas être dans le futur.
users-error-baptism-before-birthday = La date de baptême doit être après la date de naissance.
users-error-notes-too-long = Les notes peuvent avoir { $max } caractères au maximum.
users-cleanup-pioneer-number = Le numéro de pionnier sera supprimé.
users-cleanup-baptism-date = La date de baptême sera supprimée.
users-cleanup-appointment = La nomination sera supprimée (seulement pour les frères baptisés).
users-cleanup-infirm = « Malade ou âgé » sera désactivé (seulement pour les pionniers permanents et spéciaux et les missionnaires).
users-cleanup-anointed = « Oint » sera désactivé (seulement pour les personnes baptisées).
users-cleanup-group = La personne quittera son groupe de prédication (seulement pour les proclamateurs).
users-cleanup-stop-leading = La personne ne sera plus { $role } (seulement pour les frères baptisés).
users-cleanup-privileges = { $count ->
    [one] { $count } privilège sera retiré : { $names }.
   *[other] { $count } privilèges seront retirés : { $names }.
}
users-consequence-new-head = { $name } devient chef de famille.
users-consequence-family-removed = Sa famille n’a qu’un autre membre, la famille est donc supprimée.
users-consequence-no-overseer = { $group } n’a plus de responsable de groupe.
users-consequence-no-assistant = { $group } n’a plus d’adjoint de groupe.
users-consequence-leaves-group = { $name } quitte le groupe { $group }.
users-consequence-access-ends = Son accès à cette assemblée dans l’application prend fin, et les invitations en cours sont annulées.

## Groupes de prédication (vérifications)

users-group-error-name-missing = Saisissez un nom pour le groupe.
users-group-error-name-taken = Un autre groupe porte déjà ce nom.
users-group-error-same-leader = L’adjoint doit être une autre personne que le responsable.
users-group-error-overseer-not-brother = Seul un frère baptisé peut être responsable.
users-group-error-assistant-not-brother = Seul un frère baptisé peut être adjoint.
users-group-warning-no-overseer = Ce groupe n’a pas encore de responsable.
users-group-warning-no-assistant = Ce groupe n’a pas encore d’adjoint.
users-group-warning-not-appointed = { $name } n’est ni ancien ni assistant ministériel. Ceux-ci sont recommandés en premier.
users-group-warning-stays-member = { $name } est membre de { $group } et le reste.
users-group-warning-also-leads = { $name } dirige aussi { $group }.
users-leaders-other-brothers = Autres frères baptisés

# An administrator views the app as someone else (to check permissions).
users-viewing-as-title = Vue en tant que { $name }
users-viewing-as = Vous voyez l’application avec ses autorisations et ses tâches. Vos modifications sont enregistrées comme d’habitude.

# Users › Elderly care (M-14).
users-care-kind-transport = Transport
users-care-kind-visit = Visite d’encouragement
users-care-kind-error-name = Donnez un nom au type d’aide.
users-care-kind-error-taken = Un type d’aide porte déjà ce nom.
users-care-kind-error-used = Des tâches utilisent ce type d’aide : modifiez-les ou supprimez-les d’abord.
users-care-error-kind = Choisissez un type d’aide.
users-care-error-person = Choisissez la personne aidée.
users-care-error-taken = Cette personne a déjà une tâche de ce type : ouvrez-la.
users-care-error-date = Choisissez le jour.
users-care-error-future = Enregistrez les visites et trajets qui ont eu lieu, pas ceux à venir.
users-care-error-task = Cette tâche n’existe plus.
users-care-subtitle = Trajets vers les réunions, visites d’encouragement et autre aide pour les personnes âgées ou malades.
users-care-kind = Type d’aide
users-care-kinds = Types d’aide
users-care-kinds-description = Transport et Visite d’encouragement sont fournis avec l’application ; ajoutez l’autre aide que votre assemblée organise.
users-care-add = Ajouter une aide
users-care-search = Rechercher par personne, aidant ou note
users-care-count = { $shown } sur { $total } tâches
users-care-empty-title = Aucune aide prévue
users-care-no-match = Aucune tâche ne correspond
users-care-empty-description = Prévoyez qui conduit une personne âgée aux réunions, ou qui rend visite à une personne malade.
users-care-no-helper = Aucun aidant
users-care-last = Dernière : { $date }
users-care-helpers-list = Aidé par { $names }
users-care-dialog-title = Aide
users-care-dialog-description = Un type d'aide pour une personne : quels jours, et qui peut aider.
users-care-person = Personne aidée
users-care-person-help = Quelqu’un de l’assemblée.
users-care-notes = Notes
users-care-notes-help = Seulement des détails pratiques (adresse, quoi apporter). Pas d’informations de santé.
users-care-helpers = Seules ces personnes aident cette personne
users-care-history = Visites et trajets
users-care-history-empty = Aucun enregistré pour l’instant.
users-care-visit-date = Jour
users-care-visit-by = Par
users-care-visit-by-nobody = Non indiqué
users-care-visit-note = Note
users-care-visit-add = Enregistrer
users-care-visit-saved = Enregistré.
users-care-saved = Enregistré.
users-care-deleted = Supprimé.
users-care-delete-title = Supprimer cette aide ?
users-care-delete-message = Ses visites et trajets sont aussi supprimés.
users-care-kind-built-in = Fourni avec l’application
users-care-tasks-count = { $count } tâches
users-care-kind-new = Nouveau type d’aide
users-care-kind-edit = Ajouter ou modifier
users-care-kind-name-help = Vide : son propre nom, dans la langue utilisée.
users-care-kind-placeholder = Par exemple : Courses
users-care-kind-saved = Enregistré.
users-care-kind-delete-title = Supprimer « { $name } » ?
users-care-kind-delete-message = Possible seulement si aucune tâche ne l’utilise.
users-care-helpers-none-for-kind = Personne ne donne encore ce type d'aide : choisissez les personnes ici, ou dans Types d'aide.
users-care-helpers-from-kind = Aucune choisie : les tours sont remplis avec tous ceux qui donnent cette aide ({ $names }).
users-care-days = Jours
users-care-days-help = Les jours de chaque semaine où l'aide est nécessaire. Remplir le mois crée un tour pour chacun.
users-care-time-help = Par exemple l'heure de départ. Facultatif.
users-care-per-turn = Aides à chaque fois
users-care-kind-helpers = Qui peut donner cette aide
users-care-kind-helpers-help = { $count ->
    [one] 1 personne choisie. Les tours sont remplis avec elles, à tour de rôle.
   *[other] { $count } personnes choisies. Les tours sont remplis avec elles, à tour de rôle.
}
users-care-kind-helpers-count = { $count ->
    [one] 1 aide
   *[other] { $count } aides
}
users-care-tab-help = Aide
users-care-tab-turns = Tours
users-care-turn-add = Ajouter un tour
users-care-turns-no-days = Aucune aide n'a encore de jours. Ouvrez une aide et choisissez ses jours d'abord.
users-care-turns-filled-none = Aucun nouveau tour : chaque jour en a déjà un.
users-care-turns-added = { $count ->
    [one] 1 tour ajouté.
   *[other] { $count } tours ajoutés.
}
users-care-turns-helpers-given = { $count ->
    [one] 1 aide attribuée.
   *[other] { $count } aides attribuées.
}
users-care-turns-left = { $count ->
    [one] 1 place sans personne : tous sont absents ou aident déjà ce jour-là.
   *[other] { $count } places sans personne : tous sont absents ou aident déjà ce jour-là.
}
users-care-turns-unassigned = Les aides du mois ont été retirées.
users-care-turns-fill-assign-help = Un tour pour chaque jour de chaque aide, puis les aides à tour de rôle.
users-care-turns-fill-help = Un tour pour chaque jour de chaque aide, sans aides.
users-care-turns-assign = Attribuer les aides
users-care-turns-assign-help = Les tours sans assez d'aides en reçoivent. Les aides choisies restent.
users-care-turns-unassign = Retirer les aides
users-care-turns-unassign-help = Chaque tour du mois perd ses aides. Les tours restent.
users-care-turns-clear-help = Supprime tous les tours du mois.
users-care-turns-send-message = Les aides voient leurs tours dans Mes attributions et reçoivent un avis de ce qui a changé.
users-care-turns-clear-message = Tous les tours du mois sont supprimés. Ceux déjà envoyés restent visibles jusqu'au prochain envoi.
users-care-turns-empty-planner = Choisissez les jours de chaque aide, puis utilisez Remplir le mois.
users-care-turns-without = { $count ->
    [one] 1 tour a encore besoin d'une aide.
   *[other] { $count } tours ont encore besoin d'une aide.
}
users-care-turns-calendar-empty = Aucun tour ce mois-ci.
users-care-turn-no-helper = Sans aide
users-care-turn-title = Tour
users-care-turn-description = { $count ->
    [one] Une personne aide à chaque fois.
   *[other] { $count } personnes aident à chaque fois.
}
users-care-turn-task = Aide
users-care-turn-helpers = Qui aide
users-care-turn-helpers-help = { $chosen } sur { $wanted } choisies. Les personnes qui peuvent donner cette aide viennent d'abord.
users-care-turn-no-tasks = Ajoutez d'abord une aide.
users-care-turn-saved = Tour enregistré.
users-care-turn-deleted = Tour supprimé.
users-care-turn-delete-title = Supprimer ce tour ?
users-care-turn-delete-message = S'il a été envoyé, les aides le voient jusqu'au prochain envoi.
users-care-turn-removed-help = Supprimé, mais les aides le voient jusqu'au prochain envoi.
users-care-turn-changed-help = Modifié : les aides voient la dernière version envoyée jusqu'au prochain envoi.
users-care-fit-busy = Aide déjà ce jour-là
users-care-fit-not-listed = Ne fait pas partie des aides de cette aide
users-reset-password-link = Envoyer un lien pour changer le mot de passe
users-reset-password-help = Mot de passe oublié ? Un lien lui permet d'en choisir un nouveau en gardant son nom d'utilisateur. Il fonctionne une fois, pendant 24 heures.
users-reset-link-ready = Lien de mot de passe prêt
users-reset-link-text = Envoyez-le à cette personne seulement (quiconque l'a peut définir le mot de passe). Son accès revient de lui-même une fois connectée avec le nouveau mot de passe pendant que votre app est ouverte.
users-care-export-title = Exporter les tours
users-care-export-turns-help = Chaque tour des mois choisis, avec qui aide.
users-care-export-csv = Une ligne par aide, pour les tableurs
users-care-export-empty = Il n’y a aucune aide à exporter.
users-care-export-helpers = Aides
users-care-export-last = Dernière visite ou trajet
users-care-stat-turns = Tours
users-care-stat-sent = tours envoyés
users-care-stat-short = Sans assez d’aides
users-care-stat-short-help = des tours envoyés
users-care-stat-helped = Ont aidé
users-care-stat-visits = Visites et trajets
users-care-stat-recorded = notés sur l’aide
users-care-stat-per-helper = Tours par aide
users-care-stat-per-kind = Tours par type d’aide
users-care-stat-per-person = Tours par personne aidée
users-care-stat-nobody = Personne n’aide encore : choisissez les aides dans Types d’aide.
users-care-stat-none = Aucun tour envoyé sur cette période.
users-care-turns-count = { $count ->
    [one] 1 tour
   *[other] { $count } tours
}
users-alias = Alias
users-alias-help = Affiché dans l'application à la place du nom, par exemple « Mike Brown ». Les rapports l'utilisent aussi sauf si l'assemblée le désactive (Affichage par défaut).
