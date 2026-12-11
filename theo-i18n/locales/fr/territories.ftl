# territories : français (vouvoiement).

## Partagés dans le domaine

territories-territory-title = Territoire { $title }
territories-unknown-person = Personne inconnue
territories-category = Catégorie
territories-categories = Catégories
territories-label = Étiquette
territories-no-category = Sans catégorie
territories-status-available = Disponible
territories-status-assigned = Attribué
territories-status-late = En retard
territories-never-completed = Jamais terminé
territories-never-completed-sentence = Jamais terminé.
territories-never-assigned = Jamais attribué
territories-still-assigned = Toujours attribué
territories-last-completed = Terminé pour la dernière fois le { $date }
territories-last-completed-sentence = Terminé pour la dernière fois le { $date }.
territories-last-completed-ago = Terminé le { $date } · il y a { $duration }
territories-since = Depuis le { $date }
territories-since-date = depuis le { $date }
territories-person-since = { $name } · depuis le { $date }
territories-held-since = { $name } depuis le { $date }
territories-person-late = { $name } · en retard
territories-late-for = En retard · { $duration }
territories-dnc-count = { $count } à ne pas visiter
territories-late-rule = Attribué depuis plus de { $days } jours (environ { $months }).
territories-late-count = { $count ->
    [one] { $count } territoire est en retard
   *[other] { $count } territoires sont en retard
}
territories-late-shown-first = { $rule } Ils apparaissent en premier.
territories-assignment-labels-help = Par exemple quand il a été remis pour une campagne.
territories-choose-publisher = Choisissez un proclamateur
territories-person-has = { $name } · en a { $count }
territories-open-territory = Ouvrir le territoire
territories-assigned-on = Attribué le
territories-completed-on = Terminé le
territories-link = Lien
territories-none-yet = Aucune pour l’instant.

## Durées et mois

territories-months = { $count ->
    [one] { $months } mois
   *[other] { $months } mois
}
territories-duration-years = { $count ->
    [one] { $years } an
   *[other] { $years } ans
}

## Règles et erreurs (theo-core)

territories-error-title-required = Donnez au territoire un titre ou un numéro.
territories-error-title-taken = Il existe déjà un territoire « { $title } ».
territories-error-link = Le lien commence par https://
territories-error-dnc-address = Chaque adresse à ne pas visiter doit avoir une adresse.
territories-error-dnc-date = Une date n’est pas valide.
territories-error-tag-name = Donnez-lui un nom.
territories-error-tag-taken = « { $name } » existe déjà.
territories-error-territory-gone = Ce territoire n’existe plus.
territories-error-not-publisher = Choisissez un proclamateur. Les étudiants de la Bible et les visiteurs ne peuvent pas recevoir de territoire.
territories-error-assigned-date = La date d’attribution n’est pas valide.
territories-error-assigned-future = La date d’attribution est dans le futur.
territories-error-completed-date = La date de fin n’est pas valide.
territories-error-completed-before = Il ne peut pas être terminé avant d’avoir été attribué.
territories-error-completed-future = La date de fin est dans le futur.
territories-error-already-assigned = Le territoire est déjà attribué. Reprenez-le d’abord.
territories-error-overlap = Cela chevauche une autre attribution de ce territoire dans le registre.
territories-error-assignment-gone = Cette attribution n’existe plus.
territories-error-import-empty = Le fichier ne contient ni zones, ni lignes, ni points.
territories-error-import-geojson = Le fichier n’est pas un GeoJSON valide.

## Fournisseurs de cartes

territories-provider-esri = Satellite Esri
territories-provider-osm-description = La carte standard, avec les numéros de maison quand vous zoomez.
territories-provider-topo-description = Courbes de niveau et chemins, pour les territoires ruraux. Jusqu’au zoom 17.
territories-provider-esri-description = Photos aériennes : bâtiments et jardins, sans noms de rue.

## Étiquettes d’attribution d’une nouvelle assemblée

territories-default-label-memorial = Campagne du Mémorial
territories-default-label-convention = Campagne de l’assemblée régionale
territories-default-label-special = Campagne spéciale

## Carte de territoire (PDF)

territories-card-no-images = Les images de la carte n’étaient pas disponibles : limites seulement.
territories-card-dnc = NE PAS VISITER ({ $count })
territories-card-more = +{ $count } de plus dans l’application
territories-card-printed = Imprimé le { $date }

## Page des territoires

territories-only-servant-title = Réservé au responsable des territoires et à ses aides
territories-only-servant-description = Vos territoires sont dans le widget Mes territoires de la page d’accueil. Demandez l’accès à un administrateur si vous en avez besoin.
territories-export = Exporter
territories-export-cards = Cartes de territoire
territories-export-cards-description = PDF, une page par territoire affiché, avec sa carte
territories-export-registry-pdf = Registre en PDF
territories-export-registry-pdf-description = Qui a eu chaque territoire, du plus récent au plus ancien
territories-export-registry-docx = Registre en Word
territories-export-registry-docx-description = La même chose, à modifier
territories-export-registry-csv = Registre en CSV
territories-export-registry-csv-description = Pour les tableurs
territories-add = Ajouter un territoire
territories-page-subtitle = { $congregation } · Qui a quel territoire, les cartes et le registre
territories-tab-statistics = Statistiques
territories-part-assigned = Attribués ({ $count })
territories-part-assigned-late = Attribués ({ $count } · { $late } en retard)
territories-part-available = Disponibles ({ $count })
territories-registry = Registre
territories-empty-title = Aucun territoire pour l’instant
territories-empty-writer = Ajoutez le premier territoire : un titre, sa zone sur la carte et les adresses à ne pas visiter.
territories-empty-reader = Ils apparaîtront ici quand le responsable des territoires les ajoutera.
territories-search = Rechercher un titre, une adresse, un proclamateur…
territories-count = { $total ->
    [one] { $shown } sur { $total } territoire
   *[other] { $shown } sur { $total } territoires
}
territories-nothing-to-print = Il n’y a aucun territoire à imprimer.
territories-preparing-cards = { $count ->
    [one] Préparation de la carte…
   *[other] Préparation de { $count } cartes…
}
territories-registry-title = Registre des attributions de territoires
territories-registry-export-title = { $congregation } · Registre des attributions de territoires
territories-registry-export-subtitle = Du plus récent au plus ancien par territoire · { $date }
territories-column-assigned = Attribué
territories-column-completed = Terminé
territories-column-days = Jours

## Attributions

territories-all-assigned-title = Tous les territoires sont attribués
territories-all-assigned-description = Les territoires rendus apparaissent ici.
territories-available-order = D’abord ceux qui n’ont pas été terminés depuis le plus longtemps.
territories-none-assigned-title = Aucun territoire n’est attribué
territories-none-assigned-description = Attribuez-en un depuis Disponibles.
territories-registry-help = Une colonne par territoire, du plus récent au plus ancien. Bleu : attribué actuellement. Rouge : en retard.
territories-add-past-assignment = Ajouter une attribution passée
territories-view-list = Liste
territories-view-map = Carte
territories-no-match-title = Aucun territoire ne correspond
territories-no-match-description = Modifiez la recherche ou les filtres.
territories-map-legend = Vert : disponible. Bleu : attribué. Rouge : en retard. Touchez un territoire pour l’ouvrir.
territories-no-area = Aucune zone sur la carte
territories-choose-publisher-error = Choisissez un proclamateur.
territories-assigned-toast = Territoire attribué.
territories-assign-title = Attribuer le territoire { $title }
territories-assign = Attribuer
territories-dnc-remind = Rappelez-les au proclamateur : elles sont sur la page du territoire et sur la carte.
territories-completed-toast = Territoire terminé. Il est de nouveau disponible.
territories-has-it-since = { $name } l’a depuis le { $date } ({ $duration }).
territories-completed = Terminé
territories-completed-help = Quand le proclamateur l’a rendu parcouru. Il est alors de nouveau disponible.
territories-correct-assignment = Corriger cette attribution
territories-choose-territory = Choisissez un territoire
territories-choose-both = Choisissez le territoire et le proclamateur.
territories-registry-saved = Registre enregistré.
territories-correct-title = Corriger l’attribution
territories-assignment-dialog-description = Pour corriger une erreur ou recopier le registre papier dans l’application.
territories-completed-empty-help = Vide : toujours attribué.
territories-delete-line-title = Supprimer cette ligne du registre ?
territories-delete-line-message = Seulement en cas d’erreur. Si le territoire a été rendu, marquez-le plutôt comme terminé.
territories-line-deleted = Ligne supprimée.

## Statistiques ($period : last12, last24 ou all)

territories-stats-last-12 = 12 derniers mois
territories-stats-last-24 = 24 derniers mois
territories-stats-assigned-available = { $assigned } attribués · { $available } disponibles
territories-stats-over-days = plus de { $days } jours
territories-stats-average = Durée moyenne d’attribution
territories-stats-completed-in-period = { $period ->
    [last12] { $count } terminés ces 12 derniers mois
    [last24] { $count } terminés ces 24 derniers mois
   *[all] { $count } terminés depuis le début
}
territories-stats-covered = Couverts
territories-stats-covered-in-period = { $period ->
    [last12] { $covered } sur { $total } terminés ces 12 derniers mois
    [last24] { $covered } sur { $total } terminés ces 24 derniers mois
   *[all] { $covered } sur { $total } terminés depuis le début
}
territories-stats-per-category = Territoires par catégorie
territories-stats-no-categories = Aucune catégorie pour l’instant. Ajoutez-en dans Paramètres.
territories-stats-per-label = Territoires par étiquette
territories-stats-no-labels = Aucune étiquette pour l’instant. Ajoutez-en dans Paramètres.
territories-stats-not-worked = Non parcourus depuis le plus longtemps
territories-stats-per-assignment-label = Attributions par étiquette
territories-stats-no-assignment-labels = Aucune étiquette d’attribution. Ajoutez-en dans Paramètres.
territories-stats-given-out = { $period ->
    [last12] Territoires remis ces 12 derniers mois, par étiquette.
    [last24] Territoires remis ces 24 derniers mois, par étiquette.
   *[all] Territoires remis depuis le début, par étiquette.
}
territories-stats-per-publisher = Par proclamateur
territories-stats-nobody = { $period ->
    [last12] Personne n’a eu de territoire ces 12 derniers mois.
    [last24] Personne n’a eu de territoire ces 24 derniers mois.
   *[all] Personne n’a eu de territoire depuis le début.
}
territories-stats-per-publisher-help = { $period ->
    [last12] Terminés ces 12 derniers mois, et combien ils en ont maintenant.
    [last24] Terminés ces 24 derniers mois, et combien ils en ont maintenant.
   *[all] Terminés depuis le début, et combien ils en ont maintenant.
}
territories-stats-done = { $count } terminés
territories-stats-has-now = en a { $count } maintenant

## Un territoire

territories-not-available-title = Ce territoire n’est pas disponible
territories-not-available-description = Il a été supprimé, ou il ne vous est pas attribué.
territories-directions = Itinéraire
territories-card-pdf = Carte (PDF)
territories-dnc-title = Ne pas visiter ({ $count })
territories-no-map-title = Pas encore de carte
territories-no-map-writer = Modifiez le territoire pour dessiner sa zone.
territories-no-map-reader = Le responsable des territoires ne l’a pas encore dessiné.
territories-view-saved = C’est maintenant la vue par défaut de la carte.
territories-no-description = Aucune description.
territories-markers = Repères : { $list }
territories-completed-ellipsis = Terminé…
territories-available-sentence = Disponible.
territories-assign-ellipsis = Attribuer…

## Éditeur

territories-only-servant-edit-title = Seul le responsable des territoires peut modifier les territoires
territories-ask-write-access = Demandez à un administrateur l’accès en écriture à Territoires.
territories-not-found-page = Territoire introuvable
territories-not-found-title = Ce territoire n’existe pas
territories-not-found-description = Il a peut-être été supprimé.
territories-saved = Territoire enregistré.
territories-added = Territoire ajouté.
territories-shape-counts = { $areas ->
    [one] { $areas } zone
   *[other] { $areas } zones
} · { $lines ->
    [one] { $lines } ligne
   *[other] { $lines } lignes
} · { $markers ->
    [one] { $markers } repère
   *[other] { $markers } repères
}
territories-edit-title = Modifier le territoire { $title }
territories-new-title = Nouveau territoire
territories-editor-subtitle = Le titre, la zone sur la carte et ce que les proclamateurs doivent savoir
territories-title-field = Titre ou numéro
territories-title-help = Unique dans l’assemblée, par exemple 12 ou Vieille ville 3.
territories-title-placeholder = Par exemple : 12
territories-no-labels = Aucune étiquette pour l’instant.
territories-description-placeholder = Par exemple : plutôt le samedi matin ; se garer à l’école.
territories-link-help = Facultatif, par exemple le territoire dans une autre application.
territories-map = Carte
territories-draw-help = Dessinez la zone avec l’outil zone (plusieurs zones sont possibles), des lignes pour des limites comme « seulement ce côté de la rue », et des repères pour les points utiles. Les autres territoires sont en gris.
territories-default-view-set = Vue par défaut définie. Elle est enregistrée avec le territoire.
territories-default-view-chosen = Vue par défaut : choisie
territories-default-view-fit = Vue par défaut : ajustée aux formes
territories-fit-shapes = Ajuster aux formes
territories-import = Importer GeoJSON ou KML
territories-imported = { $count ->
    [one] { $count } forme ajoutée depuis le fichier.
   *[other] { $count } formes ajoutées depuis le fichier.
}
territories-do-not-call = Ne pas visiter
territories-dnc-help = Adresses où les proclamateurs ne doivent pas passer. Elles apparaissent en rouge sur le territoire et sur la carte.
territories-address-placeholder = Rue, numéro, appartement
territories-dnc-since = Depuis
territories-remove-address = Retirer cette adresse
territories-add-address = Ajouter une adresse
territories-delete-title = Supprimer ce territoire ?
territories-delete-message = Sa carte et ses lignes dans le registre sont aussi supprimées.
territories-deleted = Territoire supprimé.

## Catégories et étiquettes

territories-tags-categories-title = Catégories de territoires
territories-tags-labels-title = Étiquettes de territoires
territories-tags-assignment-title = Étiquettes d’attributions
territories-territories-count = { $count ->
    [one] { $count } territoire
   *[other] { $count } territoires
}
territories-assignments-count = { $count ->
    [one] { $count } attribution
   *[other] { $count } attributions
}
territories-tags-category-description = Un territoire a une catégorie, par exemple Commerces ou Rural.
territories-tags-label-description = Un territoire peut avoir plusieurs étiquettes, par exemple Ascenseur ou Accès difficile.
territories-tags-assignment-description = Mettez-les sur une attribution, par exemple quand un territoire est remis pour la campagne du Mémorial.
territories-tag-new-category = Nouvelle catégorie
territories-tag-new-label = Nouvelle étiquette
territories-tag-change-category = Modifier la catégorie
territories-tag-change-label = Modifier l’étiquette
territories-tag-placeholder-category = Par exemple : Commerces
territories-tag-placeholder-label = Par exemple : Ascenseur
territories-tag-placeholder-assignment = Par exemple : Campagne du Mémorial
territories-colour = Couleur
territories-save = Enregistrer
territories-add-tag = Ajouter
territories-tag-delete-category = Supprimer cette catégorie ?
territories-tag-delete-label = Supprimer cette étiquette ?
territories-tag-delete-assignment-message = Elle est retirée de toutes les attributions qui l’ont.
territories-tag-delete-territory-message = Elle est retirée de tous les territoires qui l’ont.

## Paramètres

territories-settings-only-servant = Seul le responsable des territoires peut modifier les paramètres
territories-settings-subtitle = Territoires : quand un territoire est en retard, la carte, les catégories et les étiquettes
territories-settings-late-card = Territoires en retard
territories-settings-late-after = En retard après (jours)
territories-settings-late-help = Un territoire attribué depuis plus de { $days } jours (environ { $months }) apparaît en retard. Habituellement { $usual } jours ({ $usual_months }).
territories-settings-show-images = Afficher les images de la carte
territories-settings-show-images-off = Désactivé : les zones sont dessinées sur un fond uni.
territories-settings-provider = Fournisseur de cartes
territories-settings-provider-help = La carte qui fonctionne le mieux chez vous. Vous pouvez la changer à tout moment.
territories-settings-preview = Aperçu et point de départ
territories-settings-preview-help = Les nouveaux territoires s’ouvrent ici. Déplacez la carte et appuyez sur le bouton cible pour utiliser cette vue.
territories-settings-home-saved = Point de départ enregistré.
territories-settings-privacy = Confidentialité : le fournisseur de cartes voit quelle zone est consultée et depuis quelle adresse internet. Il ne reçoit jamais les limites, les noms ni les adresses.
territories-settings-categories-text = Une par territoire. { $list }
territories-settings-manage-categories = Gérer les catégories
territories-settings-labels-text = Plusieurs par territoire. { $list }
territories-settings-manage-labels = Gérer les étiquettes
territories-settings-assignment-labels = Étiquettes d’attribution
territories-settings-assignment-labels-text = À mettre sur une attribution, par exemple pour une campagne. { $list }
territories-settings-manage-assignment-labels = Gérer les étiquettes d’attribution
territories-settings-maps-title = Activer les images de la carte ?
territories-settings-maps-message = Les images viennent du fournisseur de cartes que vous choisissez. Il voit quelle zone est consultée et depuis quelle adresse internet, comme n’importe quel site web. Il ne reçoit jamais les limites, les noms ni les adresses : ils restent chiffrés sur vos appareils.
territories-settings-maps-on = Les images de la carte sont activées.

## Widgets d’accueil

territories-widget-not-linked = Vos territoires apparaissent ici quand votre compte est lié à votre fiche dans Utilisateurs.
territories-widget-none = Vous n’avez aucun territoire en ce moment.
territories-widget-more = et { $count } de plus : agrandissez le widget pour les voir.
territories-widget-late = { $count ->
    [0] aucun en retard
   *[other] { $count } en retard
}

## Tâches personnalisées

territories-tasks-title = Tâches personnalisées
territories-tasks-subtitle = { $congregation } · Toute autre tâche, et qui s’en occupe
territories-tasks-add = Ajouter une tâche
territories-tasks-search = Rechercher par tâche ou personne
territories-tasks-count = { $total ->
    [one] { $shown } sur { $total } tâche
   *[other] { $shown } sur { $total } tâches
}
territories-tasks-empty-title = Aucune tâche personnalisée pour l’instant
territories-tasks-no-match = Aucune tâche ne correspond
territories-tasks-empty-description = Par exemple le comptoir des publications, les comptes ou le jardin.
territories-tasks-saved = Tâche enregistrée.
territories-tasks-dialog-title = Tâche personnalisée
territories-tasks-dialog-description = Une tâche sans page propre, et les personnes qui s’en occupent.
territories-tasks-name-placeholder = Par exemple : Comptoir des publications
territories-tasks-who = Qui s’en occupe
territories-tasks-chosen = { $count } choisies.
territories-tasks-delete-title = Supprimer cette tâche ?
territories-tasks-delete-message = La tâche et sa liste de personnes sont supprimées.
territories-tasks-deleted = Tâche supprimée.
territories-tasks-error-name = Saisissez un nom pour la tâche.
territories-tasks-error-taken = Il existe déjà une tâche avec ce nom.
territories-tasks-scheduled = À des jours fixes
territories-tasks-scheduled-help = Choisissez ses jours et heures, et si elle revient. Désactivé : quand il le faut.
territories-tasks-start-time = De
territories-tasks-end-time = À
territories-tasks-hours-help = Facultatif : les deux heures, ou aucune.
territories-tasks-repeat = Se répète
territories-tasks-repeat-never = Ne se répète pas
territories-tasks-repeat-weekly = Chaque semaine
territories-tasks-repeat-every-two-weeks = Toutes les 2 semaines
territories-tasks-repeat-monthly = Chaque mois
territories-tasks-repeat-yearly = Chaque année
territories-tasks-until = Jusqu’au
territories-tasks-until-help = Vide : sans fin.
territories-tasks-over = Terminée
territories-tasks-error-first-day = Choisissez le premier jour.
territories-tasks-error-last-day = Le dernier jour ne peut pas être avant le premier.
territories-tasks-error-hours = Saisissez les deux heures (la fin après le début), ou aucune.
territories-tasks-error-until = La fin des répétitions ne peut pas être avant le premier jour.

territories-export-geojson = Carte (GeoJSON)
territories-export-geojson-description = Les zones, lignes et repères des territoires, pour QGIS, uMap ou d’autres applications de cartes.
territories-export-kml = Carte (KML)
territories-export-kml-description = Les zones, lignes et repères des territoires, pour Google Earth, Google My Maps ou OsmAnd.

# Departments (duties, cleaning, maintenance)
territories-has-none = Aucun territoire en ce moment
territories-has-count = { $count ->
    [one] A 1 territoire
   *[other] A { $count } territoires
}
territories-group-without = Sans territoire
territories-group-with = Ont déjà des territoires
territories-no-publisher-match = Personne ne correspond à la recherche ou aux filtres.
territories-widget-no-permission = Demandez à un administrateur l’autorisation Voir ses propres territoires (Autorisations).
territories-my-subtitle = Les territoires que tu as en ce moment. Ouvres-en un pour voir sa carte et les adresses à ne pas visiter.
territories-my-none-help = Quand le serviteur des territoires te confie un territoire, il apparaît ici.
