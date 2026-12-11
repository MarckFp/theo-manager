# territories: español neutro (tú; sin "vosotros" ni regionalismos).

## Compartidos en el área

territories-territory-title = Territorio { $title }
territories-unknown-person = Persona desconocida
territories-category = Categoría
territories-categories = Categorías
territories-label = Etiqueta
territories-no-category = Sin categoría
territories-status-available = Disponible
territories-status-assigned = Asignado
territories-status-late = Atrasado
territories-never-completed = Nunca terminado
territories-never-completed-sentence = Nunca se ha terminado.
territories-never-assigned = Nunca asignado
territories-still-assigned = Todavía asignado
territories-last-completed = Terminado por última vez el { $date }
territories-last-completed-sentence = Terminado por última vez el { $date }.
territories-last-completed-ago = Terminado el { $date } · hace { $duration }
territories-since = Desde el { $date }
territories-since-date = desde el { $date }
territories-person-since = { $name } · desde el { $date }
territories-held-since = { $name } desde el { $date }
territories-person-late = { $name } · atrasado
territories-late-for = Atrasado · { $duration }
territories-dnc-count = { $count } no visitar
territories-late-rule = Asignado hace más de { $days } días (unos { $months }).
territories-late-count = { $count ->
    [one] { $count } territorio está atrasado
   *[other] { $count } territorios están atrasados
}
territories-late-shown-first = { $rule } Aparecen primero.
territories-assignment-labels-help = Por ejemplo, cuando se dio para una campaña.
territories-choose-publisher = Elige un publicador
territories-person-has = { $name } · tiene { $count }
territories-open-territory = Abrir el territorio
territories-assigned-on = Asignado el
territories-completed-on = Terminado el
territories-link = Enlace
territories-none-yet = Todavía no hay ninguna.

## Duraciones y meses

territories-months = { $count ->
    [one] { $months } mes
   *[other] { $months } meses
}
territories-duration-years = { $count ->
    [one] { $years } año
   *[other] { $years } años
}

## Reglas y errores (theo-core)

territories-error-title-required = Ponle al territorio un título o un número.
territories-error-title-taken = Ya hay un territorio «{ $title }».
territories-error-link = El enlace empieza por https://
territories-error-dnc-address = Cada dirección de no visitar necesita una dirección.
territories-error-dnc-date = Una fecha no es válida.
territories-error-tag-name = Ponle un nombre.
territories-error-tag-taken = «{ $name }» ya existe.
territories-error-territory-gone = Este territorio ya no existe.
territories-error-not-publisher = Elige un publicador. Los estudiantes de la Biblia y las visitas no pueden recibir territorio.
territories-error-assigned-date = La fecha de asignación no es válida.
territories-error-assigned-future = La fecha de asignación está en el futuro.
territories-error-completed-date = La fecha en que se terminó no es válida.
territories-error-completed-before = No puede terminarse antes de haberse asignado.
territories-error-completed-future = La fecha en que se terminó está en el futuro.
territories-error-already-assigned = El territorio ya está asignado. Primero recógelo.
territories-error-overlap = Se superpone con otra asignación de este territorio en el registro.
territories-error-assignment-gone = Esta asignación ya no existe.
territories-error-import-empty = El archivo no tiene áreas, líneas ni puntos.
territories-error-import-geojson = El archivo no es un GeoJSON válido.

## Proveedores de mapas

territories-provider-esri = Satélite de Esri
territories-provider-osm-description = El mapa estándar, con números de casa al acercarte.
territories-provider-topo-description = Curvas de nivel y caminos, para territorios rurales. Hasta zoom 17.
territories-provider-esri-description = Fotos aéreas: edificios y jardines, sin nombres de calles.

## Etiquetas de asignación de una congregación nueva

territories-default-label-memorial = Campaña de la Conmemoración
territories-default-label-convention = Campaña de la asamblea regional
territories-default-label-special = Campaña especial

## Tarjeta de territorio (PDF)

territories-card-no-images = No había imágenes del mapa: solo el límite.
territories-card-dnc = NO VISITAR ({ $count })
territories-card-more = +{ $count } más en la aplicación
territories-card-printed = Impreso el { $date }

## Página de territorios

territories-only-servant-title = Solo para el siervo de territorios y sus ayudantes
territories-only-servant-description = Tus territorios están en el widget Mis territorios de la página de inicio. Pide acceso a un administrador si lo necesitas.
territories-export = Exportar
territories-export-cards = Tarjetas de territorio
territories-export-cards-description = PDF, una página por territorio mostrado, con su mapa
territories-export-registry-pdf = Registro en PDF
territories-export-registry-pdf-description = Quién tuvo cada territorio, lo más reciente primero
territories-export-registry-docx = Registro en Word
territories-export-registry-docx-description = Lo mismo, para editar
territories-export-registry-csv = Registro en CSV
territories-export-registry-csv-description = Para hojas de cálculo
territories-add = Añadir territorio
territories-page-subtitle = { $congregation } · Quién tiene cada territorio, los mapas y el registro
territories-tab-statistics = Estadísticas
territories-part-assigned = Asignados ({ $count })
territories-part-assigned-late = Asignados ({ $count } · { $late } atrasados)
territories-part-available = Disponibles ({ $count })
territories-registry = Registro
territories-empty-title = Todavía no hay territorios
territories-empty-writer = Añade el primer territorio: un título, su área en el mapa y las direcciones de no visitar.
territories-empty-reader = Aparecerán aquí cuando el siervo de territorios los añada.
territories-search = Buscar título, dirección, publicador…
territories-count = { $total ->
    [one] { $shown } de { $total } territorio
   *[other] { $shown } de { $total } territorios
}
territories-nothing-to-print = No hay territorios para imprimir.
territories-preparing-cards = { $count ->
    [one] Preparando la tarjeta…
   *[other] Preparando { $count } tarjetas…
}
territories-registry-title = Registro de asignación de territorios
territories-registry-export-title = { $congregation } · Registro de asignación de territorios
territories-registry-export-subtitle = Lo más reciente primero en cada territorio · { $date }
territories-column-assigned = Asignado
territories-column-completed = Terminado
territories-column-days = Días

## Asignaciones

territories-all-assigned-title = Todos los territorios están asignados
territories-all-assigned-description = Los territorios devueltos aparecen aquí.
territories-available-order = Primero los que llevan más tiempo sin terminarse.
territories-none-assigned-title = No hay ningún territorio asignado
territories-none-assigned-description = Asigna uno desde Disponibles.
territories-registry-help = Una columna por territorio, lo más reciente primero. Azul: asignado ahora. Rojo: atrasado.
territories-add-past-assignment = Añadir una asignación pasada
territories-view-list = Lista
territories-view-map = Mapa
territories-no-match-title = Ningún territorio coincide
territories-no-match-description = Cambia la búsqueda o los filtros.
territories-map-legend = Verde: disponible. Azul: asignado. Rojo: atrasado. Toca un territorio para abrirlo.
territories-no-area = Sin área en el mapa
territories-choose-publisher-error = Elige un publicador.
territories-assigned-toast = Territorio asignado.
territories-assign-title = Asignar el territorio { $title }
territories-assign = Asignar
territories-dnc-remind = Recuérdaselo al publicador: están en la página del territorio y en la tarjeta.
territories-completed-toast = Territorio terminado. Vuelve a estar disponible.
territories-has-it-since = { $name } lo tiene desde el { $date } ({ $duration }).
territories-completed = Terminado
territories-completed-help = Cuando el publicador lo devolvió trabajado. Entonces vuelve a estar disponible.
territories-correct-assignment = Corregir esta asignación
territories-choose-territory = Elige un territorio
territories-choose-both = Elige el territorio y el publicador.
territories-registry-saved = Registro guardado.
territories-correct-title = Corregir la asignación
territories-assignment-dialog-description = Para corregir errores o pasar el registro en papel a la aplicación.
territories-completed-empty-help = Vacío: todavía asignado.
territories-delete-line-title = ¿Eliminar esta línea del registro?
territories-delete-line-message = Solo si fue un error. Si el territorio se devolvió, márcalo como terminado.
territories-line-deleted = Línea eliminada.

## Estadísticas ($period: last12, last24 o all)

territories-stats-last-12 = Últimos 12 meses
territories-stats-last-24 = Últimos 24 meses
territories-stats-assigned-available = { $assigned } asignados · { $available } disponibles
territories-stats-over-days = más de { $days } días
territories-stats-average = Tiempo medio asignado
territories-stats-completed-in-period = { $period ->
    [last12] { $count } terminados en los últimos 12 meses
    [last24] { $count } terminados en los últimos 24 meses
   *[all] { $count } terminados desde el principio
}
territories-stats-covered = Cubiertos
territories-stats-covered-in-period = { $period ->
    [last12] { $covered } de { $total } terminados en los últimos 12 meses
    [last24] { $covered } de { $total } terminados en los últimos 24 meses
   *[all] { $covered } de { $total } terminados desde el principio
}
territories-stats-per-category = Territorios por categoría
territories-stats-no-categories = Todavía no hay categorías. Añádelas en Ajustes.
territories-stats-per-label = Territorios por etiqueta
territories-stats-no-labels = Todavía no hay etiquetas. Añádelas en Ajustes.
territories-stats-not-worked = Más tiempo sin trabajarse
territories-stats-per-assignment-label = Asignaciones por etiqueta
territories-stats-no-assignment-labels = No hay etiquetas de asignación. Añádelas en Ajustes.
territories-stats-given-out = { $period ->
    [last12] Territorios entregados en los últimos 12 meses, por etiqueta.
    [last24] Territorios entregados en los últimos 24 meses, por etiqueta.
   *[all] Territorios entregados desde el principio, por etiqueta.
}
territories-stats-per-publisher = Por publicador
territories-stats-nobody = { $period ->
    [last12] Nadie tuvo un territorio en los últimos 12 meses.
    [last24] Nadie tuvo un territorio en los últimos 24 meses.
   *[all] Nadie ha tenido un territorio desde el principio.
}
territories-stats-per-publisher-help = { $period ->
    [last12] Terminados en los últimos 12 meses, y cuántos tiene ahora.
    [last24] Terminados en los últimos 24 meses, y cuántos tiene ahora.
   *[all] Terminados desde el principio, y cuántos tiene ahora.
}
territories-stats-done = { $count } terminados
territories-stats-has-now = tiene { $count } ahora

## Un territorio

territories-not-available-title = Este territorio no está disponible
territories-not-available-description = Se eliminó o no está asignado a ti.
territories-directions = Cómo llegar
territories-card-pdf = Tarjeta (PDF)
territories-dnc-title = No visitar ({ $count })
territories-no-map-title = Todavía sin mapa
territories-no-map-writer = Edita el territorio para dibujar su área.
territories-no-map-reader = El siervo de territorios todavía no lo ha dibujado.
territories-view-saved = Esta es ahora la vista predeterminada del mapa.
territories-no-description = Sin descripción.
territories-markers = Marcadores: { $list }
territories-completed-ellipsis = Terminado…
territories-available-sentence = Disponible.
territories-assign-ellipsis = Asignar…

## Editor

territories-only-servant-edit-title = Solo el siervo de territorios puede cambiar los territorios
territories-ask-write-access = Pide a un administrador permiso de escritura en Territorios.
territories-not-found-page = Territorio no encontrado
territories-not-found-title = Este territorio no existe
territories-not-found-description = Puede que se haya eliminado.
territories-saved = Territorio guardado.
territories-added = Territorio añadido.
territories-shape-counts = { $areas ->
    [one] { $areas } área
   *[other] { $areas } áreas
} · { $lines ->
    [one] { $lines } línea
   *[other] { $lines } líneas
} · { $markers ->
    [one] { $markers } marcador
   *[other] { $markers } marcadores
}
territories-edit-title = Editar el territorio { $title }
territories-new-title = Nuevo territorio
territories-editor-subtitle = El título, el área en el mapa y lo que los publicadores deben saber
territories-title-field = Título o número
territories-title-help = Único en la congregación, por ejemplo 12 o Centro 3.
territories-title-placeholder = Por ejemplo: 12
territories-no-labels = Todavía no hay etiquetas.
territories-description-placeholder = Por ejemplo: mejor los sábados por la mañana; estacionar en la escuela.
territories-link-help = Opcional, por ejemplo el territorio en otra aplicación.
territories-map = Mapa
territories-draw-help = Dibuja el área con la herramienta de área (puedes dibujar varias), líneas para límites como "solo este lado de la calle" y marcadores para puntos útiles. Los demás territorios se ven en gris.
territories-default-view-set = Vista predeterminada elegida. Se guarda con el territorio.
territories-default-view-chosen = Vista predeterminada: elegida
territories-default-view-fit = Vista predeterminada: se ajusta a las formas
territories-fit-shapes = Ajustar a las formas
territories-import = Importar GeoJSON o KML
territories-imported = { $count ->
    [one] { $count } forma añadida desde el archivo.
   *[other] { $count } formas añadidas desde el archivo.
}
territories-do-not-call = No visitar
territories-dnc-help = Direcciones que los publicadores no deben visitar. Se ven en rojo en el territorio y en la tarjeta.
territories-address-placeholder = Calle, número, piso
territories-dnc-since = Desde
territories-remove-address = Quitar esta dirección
territories-add-address = Añadir una dirección
territories-delete-title = ¿Eliminar este territorio?
territories-delete-message = También se eliminan su mapa y sus líneas del registro.
territories-deleted = Territorio eliminado.

## Categorías y etiquetas

territories-tags-categories-title = Categorías de territorios
territories-tags-labels-title = Etiquetas de territorios
territories-tags-assignment-title = Etiquetas de asignaciones
territories-territories-count = { $count ->
    [one] { $count } territorio
   *[other] { $count } territorios
}
territories-assignments-count = { $count ->
    [one] { $count } asignación
   *[other] { $count } asignaciones
}
territories-tags-category-description = Un territorio tiene una categoría, por ejemplo Comercial o Rural.
territories-tags-label-description = Un territorio puede tener varias etiquetas, por ejemplo Tiene ascensor o Acceso difícil.
territories-tags-assignment-description = Ponlas en una asignación, por ejemplo cuando un territorio se entrega para la campaña de la Conmemoración.
territories-tag-new-category = Nueva categoría
territories-tag-new-label = Nueva etiqueta
territories-tag-change-category = Cambiar la categoría
territories-tag-change-label = Cambiar la etiqueta
territories-tag-placeholder-category = Por ejemplo: Comercial
territories-tag-placeholder-label = Por ejemplo: Tiene ascensor
territories-tag-placeholder-assignment = Por ejemplo: Campaña de la Conmemoración
territories-colour = Color
territories-save = Guardar
territories-add-tag = Añadir
territories-tag-delete-category = ¿Eliminar esta categoría?
territories-tag-delete-label = ¿Eliminar esta etiqueta?
territories-tag-delete-assignment-message = Se quita de todas las asignaciones que la tienen.
territories-tag-delete-territory-message = Se quita de todos los territorios que la tienen.

## Ajustes

territories-settings-only-servant = Solo el siervo de territorios puede cambiar los ajustes
territories-settings-subtitle = Territorios: cuándo un territorio está atrasado, el mapa, categorías y etiquetas
territories-settings-late-card = Territorios atrasados
territories-settings-late-after = Atrasado después de (días)
territories-settings-late-help = Un territorio asignado durante más de { $days } días (unos { $months }) aparece como atrasado. Normalmente { $usual } días ({ $usual_months }).
territories-settings-show-images = Mostrar imágenes del mapa
territories-settings-show-images-off = Desactivado: las áreas se dibujan sobre un fondo liso.
territories-settings-provider = Proveedor de mapas
territories-settings-provider-help = El mapa que mejor funciona donde vives. Puedes cambiarlo cuando quieras.
territories-settings-preview = Vista previa y punto de partida
territories-settings-preview-help = Los territorios nuevos se abren aquí. Mueve el mapa y pulsa el botón de diana para usar esta vista.
territories-settings-home-saved = Punto de partida guardado.
territories-settings-privacy = Privacidad: el proveedor de mapas ve qué zona se consulta y desde qué dirección de internet. Nunca recibe los límites, los nombres ni las direcciones.
territories-settings-categories-text = Una por territorio. { $list }
territories-settings-manage-categories = Gestionar categorías
territories-settings-labels-text = Varias por territorio. { $list }
territories-settings-manage-labels = Gestionar etiquetas
territories-settings-assignment-labels = Etiquetas de asignación
territories-settings-assignment-labels-text = Se ponen en una asignación, por ejemplo para una campaña. { $list }
territories-settings-manage-assignment-labels = Gestionar etiquetas de asignación
territories-settings-maps-title = ¿Activar las imágenes del mapa?
territories-settings-maps-message = Las imágenes vienen del proveedor de mapas que elijas. Ve qué zona se consulta y desde qué dirección de internet, como cualquier sitio web. Nunca recibe los límites, los nombres ni las direcciones: se quedan cifrados en tus dispositivos.
territories-settings-maps-on = Las imágenes del mapa están activadas.

## Widgets de inicio

territories-widget-not-linked = Tus territorios aparecen aquí cuando tu cuenta está vinculada a tu persona en Usuarios.
territories-widget-none = Ahora no tienes ningún territorio.
territories-widget-more = y { $count } más: haz el widget más alto para verlos.
territories-widget-late = { $count ->
    [0] ninguno atrasado
    [one] { $count } atrasado
   *[other] { $count } atrasados
}

## Tareas personalizadas

territories-tasks-title = Tareas personalizadas
territories-tasks-subtitle = { $congregation } · Cualquier otra tarea y quién la hace
territories-tasks-add = Añadir tarea
territories-tasks-search = Buscar por tarea o persona
territories-tasks-count = { $total ->
    [one] { $shown } de { $total } tarea
   *[other] { $shown } de { $total } tareas
}
territories-tasks-empty-title = Todavía no hay tareas personalizadas
territories-tasks-no-match = Ninguna tarea coincide
territories-tasks-empty-description = Por ejemplo, el departamento de publicaciones, las cuentas o el jardín.
territories-tasks-saved = Tarea guardada.
territories-tasks-dialog-title = Tarea personalizada
territories-tasks-dialog-description = Una tarea sin página propia y las personas que la hacen.
territories-tasks-name-placeholder = Por ejemplo: Publicaciones
territories-tasks-who = Quién la hace
territories-tasks-chosen = { $count } elegidas.
territories-tasks-delete-title = ¿Eliminar esta tarea?
territories-tasks-delete-message = Se eliminan la tarea y su lista de personas.
territories-tasks-deleted = Tarea eliminada.
territories-tasks-error-name = Escribe un nombre para la tarea.
territories-tasks-error-taken = Ya hay una tarea con este nombre.
territories-tasks-scheduled = En días fijos
territories-tasks-scheduled-help = Elige sus días y horas, y si se repite. Desactivado: cuando haga falta.
territories-tasks-start-time = Desde
territories-tasks-end-time = Hasta
territories-tasks-hours-help = Opcional: las dos horas o ninguna.
territories-tasks-repeat = Se repite
territories-tasks-repeat-never = No se repite
territories-tasks-repeat-weekly = Cada semana
territories-tasks-repeat-every-two-weeks = Cada 2 semanas
territories-tasks-repeat-monthly = Cada mes
territories-tasks-repeat-yearly = Cada año
territories-tasks-until = Hasta el
territories-tasks-until-help = Vacío: sin fin.
territories-tasks-over = Terminada
territories-tasks-error-first-day = Elige el primer día.
territories-tasks-error-last-day = El último día no puede ser anterior al primero.
territories-tasks-error-hours = Escribe las dos horas (el final después del inicio) o ninguna.
territories-tasks-error-until = El fin de las repeticiones no puede ser anterior al primer día.

territories-export-geojson = Mapa (GeoJSON)
territories-export-geojson-description = Las áreas, líneas y marcadores de los territorios, para QGIS, uMap u otras apps de mapas.
territories-export-kml = Mapa (KML)
territories-export-kml-description = Las áreas, líneas y marcadores de los territorios, para Google Earth, Google My Maps u OsmAnd.

# Departments (duties, cleaning, maintenance)
territories-has-none = Ningún territorio ahora
territories-has-count = { $count ->
    [one] Tiene 1 territorio
   *[other] Tiene { $count } territorios
}
territories-group-without = Sin territorio
territories-group-with = Ya tienen territorios
territories-no-publisher-match = Nadie coincide con la búsqueda o los filtros.
territories-widget-no-permission = Pide a un administrador el permiso Ver sus propios territorios (Permisos).
territories-my-subtitle = Los territorios que tienes ahora. Abre uno para ver su mapa y las direcciones que no se deben visitar.
territories-my-none-help = Cuando el siervo de territorios te asigne un territorio, aparecerá aquí.
