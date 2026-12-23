# meetings: textos en español. Los ids empiezan por "meetings-".

## Secciones y tipos de partes (términos oficiales, ver el glosario)

meetings-section-treasures = Tesoros de la Biblia
meetings-section-ministry = Seamos mejores maestros
meetings-section-living = Nuestra vida cristiana

meetings-kind-treasures-talk = Discurso de Tesoros
meetings-kind-spiritual-gems = Busquemos perlas escondidas
meetings-kind-bible-reading = Lectura de la Biblia
meetings-kind-starting-conversation = Empiece conversaciones
meetings-kind-following-up = Haga revisitas
meetings-kind-making-disciples = Haga discípulos
meetings-kind-explaining-beliefs = Explique sus creencias
meetings-kind-student-talk = Discurso (estudiante)
meetings-kind-discussion = Análisis sobre la predicación
meetings-kind-living = Parte de Nuestra vida cristiana
meetings-kind-bible-study = Estudio bíblico de la congregación
meetings-kind-other = Otra parte

## Funciones

meetings-part = Parte
meetings-role-assistant = Ayudante
meetings-role-reader = Lector
meetings-role-aux-counselor = Consejero de la sala auxiliar
meetings-opening-prayer = Oración inicial
meetings-closing-prayer = Oración final
meetings-role-part-assistant = { $part } · ayudante
meetings-role-part-reader = { $part } · lector
meetings-role-part-aux = { $part } · sala auxiliar
meetings-role-part-aux-assistant = { $part } · ayudante · sala auxiliar
meetings-slot-aux-counselor = Consejero sala aux.
meetings-slot-conductor = Conductor
meetings-slot-student = Estudiante
meetings-slot-speaker = Orador
meetings-slot-aux = Sala aux.
meetings-slot-aux-assistant = Ayudante sala aux.
meetings-aux-classroom = Sala auxiliar

## Reunión de entre semana: errores

meetings-error-minutes = Escribe los minutos, por ejemplo 5.
meetings-error-minutes-range = Una parte dura de 1 a 120 minutos.
meetings-error-no-plan = Esta semana todavía no tiene programa.
meetings-error-part-title = Ponle un título a la parte.
meetings-error-section-gone = Esta sección ya no existe.
meetings-error-section-title = Ponle un título a la sección.

## Reunión de entre semana: página

meetings-midweek-subtitle = { $congregation } · Nuestra Vida y Ministerio Cristianos
meetings-no-access = No tienes acceso a la reunión de entre semana
meetings-no-access-help = Tus propias asignaciones están en Mis asignaciones, en la página de inicio.
meetings-statistics = Estadísticas
meetings-status-sent = Enviado
meetings-status-not-sent = No enviado
meetings-status-changed = Cambiado · no enviado
meetings-plan-updated = { $count ->
    [one] Programa actualizado desde la guía de actividades (1 semana).
   *[other] Programa actualizado desde la guía de actividades ({ $count } semanas).
}
meetings-fill-partial = { $filled ->
    [one] 1 lugar asignado.
   *[other] { $filled } lugares asignados.
} { $left } siguen vacíos: nadie cumple los requisitos.
meetings-fill-nothing = Todos los lugares ya tienen a alguien.
meetings-fill-done = { $filled ->
    [one] 1 lugar asignado.
   *[other] { $filled } lugares asignados.
}
meetings-cleared = Asignaciones borradas.
meetings-getting-plan = Obteniendo el programa…
meetings-autofill = Rellenar
meetings-fill-month = Rellenar el mes
meetings-fill-week = Rellenar esta semana
meetings-fill-help = El mejor candidato para cada lugar vacío
meetings-clear-month = Vaciar el mes
meetings-clear-week = Vaciar esta semana
meetings-clear-help = Deja todos los lugares vacíos
meetings-send = Enviar
meetings-send-count = Enviar ({ $count })
meetings-send-month-title = ¿Enviar { $month }?
meetings-send-week-title = ¿Enviar esta semana?
meetings-send-message = Todos los que pueden ver la reunión de entre semana ven las asignaciones tal como están ahora, y solo reciben un aviso las personas cuyas partes son nuevas, cambiaron o se quitaron.
meetings-weeks-sent = { $count ->
    [one] 1 semana enviada.
   *[other] { $count } semanas enviadas.
}
meetings-settings-title = Ajustes de la reunión de entre semana
meetings-aux-classroom-help = Un segundo salón para la lectura de la Biblia y las partes de los estudiantes, con su propio consejero. Las semanas nuevas la usan; cada semana se puede desactivar.

## Guía de actividades

meetings-workbook-week-missing = Esta semana todavía no está en las guías de actividades.
meetings-workbook-not-on-device = La guía de actividades no está en este dispositivo
meetings-workbook-error-invalid = El archivo no es un EPUB válido.
meetings-workbook-error-too-big = El archivo es demasiado grande para una guía de actividades.
meetings-workbook-error-compression = El EPUB usa una compresión que la aplicación no puede leer.
meetings-workbook-error-no-contents = El EPUB no tiene índice.
meetings-workbook-error-no-weeks = No se encontraron semanas de reunión. ¿Es una Guía de actividades para la reunión Vida y Ministerio?
meetings-workbook-error-unreachable = No se pudo conectar con jw.org: { $error }
meetings-workbook-error-not-available = Esta guía de actividades todavía no está disponible en este idioma.
meetings-workbook-error-browser = Los navegadores no pueden descargar la guía de actividades por sí solos.
meetings-workbook-error-download = No se pudo descargar la guía de actividades: { $error }

## Semana

meetings-away-that-day = Ausente ese día
meetings-no-plan = Todavía no hay programa para esta semana
meetings-no-plan-help-planner = Obtén la guía arriba, o planifica la semana a mano.
meetings-no-plan-help = Aparece aquí cuando los encargados lo hayan preparado.
meetings-plan-by-hand = Preparar esta semana a mano
meetings-not-sent-yet = Todavía no enviado
meetings-not-sent-yet-short = Todavía no enviado.
meetings-not-sent-yet-help = Las asignaciones de esta semana aparecen aquí cuando se envían.
meetings-time-minutes = { $time } · { $minutes } min
meetings-time-minutes-counsel = { $time } · { $minutes } min + { $counsel } de consejo
meetings-span-minutes = { $from } – { $to } · { $minutes } min
meetings-places-filled = { $filled } de { $places } lugares
meetings-event-no-meeting = Normalmente no hay reunión de entre semana esta semana. Activa "No hay reunión esta semana".
meetings-event-in-week = Este evento es en la semana de la reunión.
meetings-reading-not-set = Lectura de la Biblia sin indicar
meetings-songs-list = { " · " }Canciones { $songs }
meetings-reading-and-songs = Lectura y canciones
meetings-reading-and-songs-title = Lectura de la Biblia y canciones
meetings-no-meeting = No hay reunión
meetings-no-meeting-week = No hay reunión esta semana
meetings-no-meeting-week-help = Por ejemplo, una semana de asamblea.
meetings-aux-this-week = Sala auxiliar esta semana
meetings-aux-this-week-help = La lectura de la Biblia y las partes de los estudiantes se presentan en los dos salones.
meetings-nothing-to-assign = No hay nada que asignar.
meetings-opening = Inicio
meetings-closing = Conclusión
meetings-chairman-help = Preside toda la reunión.
meetings-opening-comments = Palabras de introducción
meetings-concluding-comments = Palabras de conclusión
meetings-by-the-chairman = A cargo del presidente.
meetings-section-up = Subir la sección
meetings-section-down = Bajar la sección
meetings-no-parts = No hay partes.
meetings-add-part = Añadir parte
meetings-edit-part = Editar parte
meetings-delete-section = Eliminar sección
meetings-add-section = Añadir sección
meetings-add-section-help = Por ejemplo, para la visita del superintendente de circuito.
meetings-section-added = Sección añadida.
meetings-delete-section-title = ¿Eliminar esta sección?
meetings-delete-section-message = Sus partes y sus asignaciones se eliminan de esta semana.
meetings-opening-song = Canción inicial
meetings-middle-song = Canción intermedia
meetings-closing-song = Canción final

## Elegir a una persona

meetings-ago-this-week = esta semana
meetings-ago-weeks = { $count ->
    [one] hace 1 semana
   *[other] hace { $count } semanas
}
meetings-ago-months = { $count ->
    [one] hace 1 mes
   *[other] hace { $count } meses
}
meetings-last-this-part = Esta parte { $when }
meetings-never-this-part = Nunca tuvo esta parte
meetings-last-any-part = alguna parte { $when }
meetings-never-any-part = nunca ninguna parte
meetings-away = Ausente
meetings-also = También: { $role }
meetings-group-available = Disponibles
meetings-group-busy = Ya tienen una parte esta semana
meetings-choose-help = { $day } · Primero quienes llevan más tiempo sin esta parte.
meetings-choose-nobody = Nadie tiene el privilegio para esta parte. Asígnalo en Usuarios › Privilegios.

## Diálogo de la parte

meetings-part-saved = Parte guardada.
meetings-part-deleted = Parte eliminada.
meetings-part-help = Los cambios se mantienen cuando se actualiza la guía de actividades.
meetings-part-kind = Tipo
meetings-part-kind-help = Decide quién puede tenerla.

## Mes y estadísticas

meetings-no-plan-yet = Todavía no hay programa.
meetings-open-week = Abrir la semana
meetings-last-months = Últimos { $count } meses
meetings-stat-planned-weeks = semanas programadas
meetings-stat-places-filled = Lugares asignados
meetings-stat-had-part = Tuvieron una parte
meetings-stat-with-privilege = con un privilegio
meetings-stat-parts-per-person = Partes por persona
meetings-stat-on-average = de promedio
meetings-stat-per-person = Asignaciones por persona
meetings-stat-nobody = Nadie tiene todavía un privilegio de la reunión de entre semana.
meetings-parts-count = { $count ->
    [one] 1 parte
   *[other] { $count } partes
}
meetings-stat-longest = Más tiempo sin una parte
meetings-last-part = Última parte { $when }
meetings-never-part = Nunca tuvo una parte
meetings-stat-by-kind = Partes por tipo

## Exportar

meetings-export-song-opening-prayer = Canción { $number } · oración inicial
meetings-export-song-closing-prayer = Canción { $number } · oración final
meetings-export-part = { $number }. { $title } ({ $minutes } min)
meetings-export-assigned = Asignado
meetings-export-second = Ayudante o lector
meetings-export-as-sent = { $range } · como se envió
meetings-export-count = { $count ->
    [one] 1 reunión.
   *[other] { $count } reuniones.
}
meetings-export-empty = No hay reuniones que exportar en estos meses.
meetings-export-title = Exportar la reunión de entre semana
meetings-export-help = Todas las reuniones de los meses elegidos, una línea por parte, con la hora y quién la tiene.
meetings-export-how-many = Cuántos meses

## La reunión de esta semana (inicio)

meetings-day-no-meeting = { $day } · no hay reunión
meetings-line-part-aux = { $number }. { $title } · sala aux.

## Reunión del fin de semana

meetings-weekend-hospitality = Hospitalidad
meetings-weekend-interpreter = Intérprete
meetings-weekend-bilingual = Congregación bilingüe
meetings-weekend-bilingual-help = El discurso público tiene un intérprete (privilegio Intérprete).
meetings-weekend-wt-conductor = Conductor del Estudio de La Atalaya
meetings-weekend-wt-reader = Lector de La Atalaya
meetings-weekend-talk-number = Discurso público { $number }
meetings-weekend-talk-and-prayer = Discurso público y oración final
meetings-weekend-talk-number-and-prayer = Discurso público { $number } y oración final
meetings-weekend-chairman-and-prayer = Presidente y oración inicial
meetings-outgoing-talk = Discurso fuera
meetings-circuit-overseer = Superintendente de circuito
meetings-talk-number = Discurso { $number }
meetings-talk-not-chosen = Discurso sin elegir
meetings-talk-no-speaker = { $talk } · todavía sin orador
meetings-error-not-a-speaker = Este hermano no presenta discursos públicos.
meetings-error-choose-visiting-speaker = Elige un orador visitante de la lista.
meetings-error-not-talk-number = { $number } no es un número de discurso.
meetings-error-add-week-first = Primero añade la semana.
meetings-error-co-gives-talk = El superintendente de circuito presenta el discurso esta semana.

## Discursos públicos

meetings-error-not-talk-numbers = Estos no son números de discurso: { $list }.
meetings-error-congregation-name = Escribe el nombre de la congregación.
meetings-error-congregation-exists = Ya hay una congregación con este nombre.
meetings-error-not-email = "{ $email }" no es un correo electrónico.
meetings-error-congregation-has-speakers = Primero mueve o elimina a los oradores de esta congregación.
meetings-error-congregation-has-talks = Esta congregación tiene discursos fuera. Elimínalos primero.
meetings-error-speaker-name = Escribe el nombre y el apellido del orador.
meetings-error-speaker-congregation = Elige la congregación del orador.
meetings-error-speaker-privilege = Solo los hermanos con el privilegio de discurso público presentan discursos públicos.
meetings-unknown-person = Persona desconocida
meetings-unknown-speaker = Orador desconocido
meetings-warning-talk-not-in-use = El discurso { $number } está marcado como fuera de uso.
meetings-warning-talk-not-in-list = El discurso { $number } no está en la lista del orador.
meetings-warning-talk-repeated = El discurso { $number } también se presenta en la semana del { $week }.
meetings-error-talk-date = Escribe la fecha del discurso.
meetings-error-choose-speaker = Elige al orador.
meetings-error-not-outgoing-speaker = Este hermano no presenta discursos públicos en otras congregaciones.
meetings-error-choose-congregation = Elige la congregación.
meetings-error-time = Escribe la hora como HH:MM.
meetings-warning-speaker-away = El orador tiene una ausencia ese día.
meetings-warning-speaker-weekend-part = El orador tiene una parte en la reunión del fin de semana aquí esa semana.
meetings-warning-outgoing-per-month = El orador tiene { $count } discursos fuera este mes.
meetings-outgoing-title = Discurso público en { $congregation }
meetings-outgoing-title-time = Discurso público en { $congregation } a las { $time }
meetings-outgoing-title-talk = Discurso público en { $congregation }, discurso { $number }
meetings-outgoing-title-time-talk = Discurso público en { $congregation } a las { $time }, discurso { $number }

## Asistencia a las reuniones

meetings-attendance-title = Asistencia a las reuniones
meetings-attendance-subtitle = { $congregation } · Cuántos asisten a cada reunión, mes a mes
meetings-attendance-csv-help = El registro anual, para hojas de cálculo
meetings-attendance-months = Meses
meetings-attendance-service-year = Año de servicio { $year }
meetings-attendance-delta = { $diff } frente a { $against }
meetings-attendance-col-midweek-meetings = Reuniones entre semana
meetings-attendance-col-midweek-total = Total entre semana
meetings-attendance-col-midweek-average = Promedio entre semana
meetings-attendance-col-weekend-meetings = Reuniones fin de semana
meetings-attendance-col-weekend-total = Total fin de semana
meetings-attendance-col-weekend-average = Promedio fin de semana
meetings-attendance-nothing-entered = Todavía no se anotó nada
meetings-attendance-month-average = Promedio: entre semana { $midweek } · fin de semana { $weekend }
meetings-attendance-not-entered = Sin anotar
meetings-meetings-count = { $count ->
    [one] 1 reunión
   *[other] { $count } reuniones
}
meetings-attendance-empty-year = No hay asistencia en este año de servicio
meetings-attendance-empty-year-help = Anota la asistencia de un mes en la pestaña Meses.
meetings-attendance-peak-week = { $meeting } · { $month }, semana { $week }
meetings-attendance-both-averages = Entre semana { $midweek } · fin de semana { $weekend }
meetings-attendance-midweek-average = Reunión de entre semana (promedio)
meetings-attendance-weekend-average = Reunión del fin de semana (promedio)
meetings-attendance-highest = Asistencia más alta
meetings-attendance-vs-publishers = Promedio del fin de semana frente a publicadores
meetings-publishers-count = { $count ->
    [one] 1 publicador
   *[other] { $count } publicadores
}
meetings-attendance-per-month = Asistencia promedio por mes
meetings-attendance-ranked = Meses por asistencia promedio
meetings-attendance-ranked-help = Las dos reuniones juntas, de mayor a menor.
meetings-attendance-highlights = Lo más destacado
meetings-attendance-best-month = Mejor mes: { $month }
meetings-attendance-lowest-month = Mes más bajo: { $month }
meetings-attendance-average-detail = Promedio { $average } · { $detail }
meetings-attendance-more-weekend = { $count ->
    [one] 1 persona más en la reunión del fin de semana
   *[other] { $count } personas más en la reunión del fin de semana
}
meetings-attendance-fewer-weekend = { $count ->
    [one] 1 persona menos en la reunión del fin de semana
   *[other] { $count } personas menos en la reunión del fin de semana
}
meetings-attendance-gap-percent = { $percent } comparado con la reunión de entre semana, de promedio
meetings-attendance-recorded = { $count ->
    [one] 1 reunión anotada
   *[other] { $count } reuniones anotadas
}
meetings-attendance-recorded-detail = { $midweek } entre semana, { $weekend } fin de semana · { $people } personas en total
meetings-attendance-yearly-record = Registro anual
meetings-attendance-caption = Asistencia a las reuniones, año de servicio { $year }
meetings-attendance-month-not-found = Mes no encontrado
meetings-attendance-no-record = No hay registro para este mes
meetings-attendance-no-record-help = Elige un mes de la lista.
meetings-attendance-week-n = Semana { $number }
meetings-attendance-card = Asistencia
meetings-attendance-help = Cuenta a todos los presentes en cada reunión, en persona y por videoconferencia juntos. Deja una semana vacía cuando no hubo reunión (por ejemplo, durante una asamblea).
meetings-attendance-autosave = Los cambios se guardan automáticamente.

# Weekend meeting page
meetings-weekend-subtitle = { $congregation } · Discurso público y Estudio de La Atalaya
meetings-weekend-settings-title = Ajustes de la reunión del fin de semana
meetings-weekend-chairman-prays = El presidente hace la oración de apertura
meetings-weekend-chairman-prays-help = Sin una asignación aparte para la oración de apertura.
meetings-weekend-chairman-prays-short = También hace la oración de apertura
meetings-weekend-speaker-prays = Un orador local hace la oración final
meetings-weekend-speaker-prays-help = Con un orador de la congregación, sin una asignación aparte para la oración final. Un orador visitante o el superintendente de circuito siempre la dejan.
meetings-weekend-speaker-prays-short = El orador también hace la oración final
meetings-weekend-by-the-speaker = Por el orador
meetings-weekend-fill-help = El mejor candidato para cada asignación vacía (no el orador: los discursos se acuerdan con los oradores)
meetings-weekend-clear-help = Vaciar todas las asignaciones; los discursos públicos se quedan
meetings-weekend-send-message = Todos los que pueden ver la reunión del fin de semana ven las asignaciones como están ahora, y solo las personas cuyas asignaciones son nuevas, cambian o se quitan reciben un aviso.
meetings-weekend-no-plan-help-planner = Planifica la semana para elegir al orador y llenar las asignaciones, o llena un mes entero a la vez.
meetings-weekend-plan-week = Planificar esta semana
meetings-weekend-event-no-meeting = Normalmente no hay reunión del fin de semana esta semana. Activa "No hay reunión esta semana".
meetings-weekend-event-co-visit = El superintendente de circuito visita esta semana: activa su visita; él presenta el discurso público.
meetings-weekend-co-visit = Visita del superintendente de circuito
meetings-weekend-co-visit-help = Presenta el discurso público y un discurso de servicio después de un Estudio de La Atalaya más corto.
meetings-weekend-co-talk = Discurso público del superintendente de circuito
meetings-weekend-co-service-talk = Discurso de servicio del superintendente de circuito
meetings-weekend-songs-and-study = Canciones y artículo de estudio
meetings-weekend-wt-not-set = Artículo de estudio sin elegir
meetings-weekend-wt-article = La Atalaya { $issue } · artículo de estudio { $article }
meetings-weekend-wt-study = Estudio de La Atalaya
meetings-weekend-wt-issue = Número de La Atalaya
meetings-weekend-wt-issue-help = El mes de la edición de estudio, como AAAA-MM.
meetings-weekend-wt-article-number = Artículo de estudio
meetings-weekend-note = Nota para los planificadores
meetings-weekend-note-help = Solo la ven los planificadores.
meetings-weekend-conductor = Conductor
meetings-weekend-reader = Lector
meetings-weekend-edit-talk = Discurso y orador
meetings-weekend-talk-help = Quién presenta el discurso y su número. No se guardan los títulos.
meetings-weekend-speaker = Orador
meetings-weekend-speaker-none = Todavía no
meetings-weekend-speaker-local = De la congregación
meetings-weekend-speaker-visiting = Orador visitante
meetings-weekend-choose-speaker = Elige al orador
meetings-weekend-no-visiting-speakers = Aún no hay oradores visitantes. Se añaden en Discursos públicos.
meetings-weekend-talk-number-label = Número del discurso
meetings-weekend-talk-number-help = El número del bosquejo (1–999).
meetings-weekend-gives-talks = Presenta los discursos { $talks }.
meetings-weekend-hospitality-help = Quién atiende al orador visitante (privilegio Hospitalidad).
meetings-weekend-talk-saved = Discurso público guardado.
meetings-weekend-stat-had-place = Tuvieron asignación
meetings-weekend-stat-talks = Discursos públicos
meetings-weekend-stat-talks-split = { $local } locales · { $visiting } visitantes
meetings-weekend-stat-nobody = Aún nadie tiene un privilegio de la reunión del fin de semana.
meetings-weekend-places-count = { $count ->
    [one] 1 asignación
   *[other] { $count } asignaciones
}
meetings-weekend-prayers = Oraciones
meetings-weekend-export-title = Exportar la reunión del fin de semana
meetings-weekend-export-help = Cada reunión de los meses elegidos, una línea por reunión, con el discurso y quién tiene cada asignación.
meetings-weekend-study-not-found = No se encontraron artículos de estudio en este archivo.
meetings-talk-number-title = N.º { $number } · { $title }
meetings-weekend-study-getting = Obteniendo los artículos de estudio…
meetings-weekend-study-updated = { $count ->
    [one] 1 semana con su estudio.
   *[other] { $count } semanas con su estudio.
}
meetings-weekend-study-not-available = La edición de estudio aún no está disponible para esta semana.
meetings-weekend-main-conductor = Conductor principal de La Atalaya
meetings-weekend-main-conductor-help = Conduce cada semana; los demás con el privilegio son auxiliares (cuando está ausente u ocupado).
meetings-weekend-no-main-conductor = Ninguno (por turnos)
meetings-weekend-speaker-prays-week = El orador hace la oración final
meetings-weekend-speaker-prays-week-help = Solo cuando dice que se queda; si no, se asigna a otro hermano.
meetings-talks-subtitle = { $congregation } · los bosquejos de discursos públicos y sus títulos
meetings-talks-add = Añadir un discurso
meetings-talks-search = Buscar por número o título
meetings-talks-last-given = Presentado aquí por última vez { $when }
meetings-talks-never-given = Aún no presentado aquí
meetings-talks-not-in-use = No se usa
meetings-talks-not-in-use-help = La reunión del fin de semana avisa cuando se elige.
meetings-talks-own-title = título propio
meetings-talks-no-match = Ningún discurso coincide
meetings-talks-no-match-help = Busca por el número o por palabras del título.
meetings-talks-list-help = Los títulos vienen con la aplicación; una congregación puede cambiar uno o añadir un discurso. Los planificadores los cambian eligiendo un discurso.
meetings-talks-dialog-help = El título que se muestra con este número en la reunión del fin de semana y sus exportaciones.
meetings-talks-title-help = Vacío: el título que viene con la aplicación.
meetings-talks-back-to-built-in = Volver al título de la aplicación: { $title }
meetings-talks-saved = Discurso guardado.
meetings-weekend-study-error-browser = los navegadores no pueden descargar la edición de estudio por sí solos
## Outgoing talks
meetings-outgoing-subtitle = { $congregation } · oradores locales que dan discursos en otras congregaciones
meetings-outgoing-add = Programar un discurso
meetings-outgoing-empty-title = No hay discursos fuera este mes
meetings-outgoing-empty-help = Programa cuándo un orador local da un discurso en otra congregación. Cuando se envía, lo ve en Mis asignaciones.
meetings-outgoing-empty-reader = No se ha enviado nada para este mes.
meetings-outgoing-send-title = ¿Enviar los discursos fuera de { $month }?
meetings-outgoing-send-message = Cada orador recibe un aviso y ve su discurso en Mis asignaciones. Si un discurso cambió, el orador anterior recibe que se canceló.
meetings-outgoing-sent = { $count ->
    [one] 1 discurso enviado.
   *[other] { $count } discursos enviados.
}
meetings-outgoing-choose-congregation = Elige una congregación
meetings-outgoing-no-speakers = Ningún hermano tiene aún el privilegio «{ $privilege }». Dáselo en Usuarios › Privilegios.
meetings-outgoing-no-congregations = Aún no hay otras congregaciones. Añádelas en Discursos públicos › Congregaciones.
meetings-outgoing-their-meeting = Su reunión: { $time }
meetings-outgoing-speaker-help = Hermanos con el privilegio «{ $privilege }».
meetings-outgoing-congregation = Congregación
meetings-outgoing-dialog-help = El discurso público de un orador local en otra congregación.
meetings-outgoing-saved = Discurso fuera guardado.
meetings-outgoing-delete-title = ¿Eliminar este discurso fuera?
meetings-outgoing-delete-message = Se quita del programa.
meetings-outgoing-delete-sent-message = Se quita del programa, y el orador recibe un aviso de que se canceló.
meetings-outgoing-deleted = Discurso fuera eliminado.
## Public talks: tabs, settings, speakers, congregations
meetings-talks-tab-talks = Discursos
meetings-talks-tab-speakers = Oradores
meetings-talks-tab-congregations = Congregaciones
meetings-talks-settings-title = Ajustes de los discursos públicos
meetings-talks-repeat-months = Meses antes de repetir un discurso
meetings-talks-repeat-months-help = Un discurso dado aquí hace menos tiempo recibe un aviso (0: nunca).
meetings-talks-max-outgoing = Discursos fuera por orador y mes
meetings-talks-max-outgoing-help = Si hay más, se avisa.
meetings-talks-settings-error = Escribe números enteros: hasta 60 meses, y al menos 1 discurso al mes.
meetings-talks-settings-saved = Ajustes guardados.
meetings-speakers-no-talks = Sin discursos
meetings-speakers-gives = Discursos { $talks }
meetings-speakers-local = Oradores locales
meetings-speakers-no-local = Ningún hermano tiene aún el privilegio de discurso público. Dáselo en Usuarios › Privilegios.
meetings-speakers-local-help = Hermanos con el privilegio de discurso público. Elige uno para indicar los discursos que da.
meetings-speakers-local-dialog-help = Los discursos que da este hermano. La reunión del fin de semana y los discursos fuera avisan si se elige otro.
meetings-speakers-talks = Discursos que da
meetings-speakers-talks-help = Elige de la lista; cada discurso aparece como etiqueta. × quita uno.
meetings-speakers-visiting = Oradores visitantes
meetings-speakers-visiting-one = Orador visitante
meetings-speakers-visiting-help = Un orador de otra congregación que viene a dar discursos aquí.
meetings-speakers-add = Añadir un orador
meetings-speakers-no-visiting = Aún no hay oradores visitantes
meetings-speakers-no-visiting-help = Añade a los oradores de otras congregaciones que vienen a dar discursos. Añade primero su congregación.
meetings-speakers-needs-congregation = Añade primero la congregación del orador, en la pestaña Congregaciones.
meetings-speakers-saved = Orador guardado.
meetings-speakers-delete-title = ¿Eliminar a { $name }?
meetings-speakers-delete-message = Los fines de semana aún no enviados lo pierden como orador; los enviados se quedan como se enviaron.
meetings-speakers-deleted = Orador eliminado.
meetings-congregations-add = Añadir una congregación
meetings-congregations-empty = Aún no hay otras congregaciones
meetings-congregations-empty-help = Añade las congregaciones que visitan tus oradores y de donde vienen los oradores visitantes.
meetings-congregations-dialog-help = De donde vienen los oradores visitantes y adonde van los oradores locales. Nada de esto se comparte con esa congregación.
meetings-congregations-number = Número de congregación
meetings-congregations-meeting-time = Reunión del fin de semana
meetings-congregations-meeting-time-help = Día y hora: un discurso fuera hacia ellos los toma.
meetings-congregations-coordinator = Coordinador de discursos públicos
meetings-congregations-coordinator-is = Coordinador: { $name }
meetings-congregations-speakers = { $count ->
    [one] 1 orador
   *[other] { $count } oradores
}
meetings-congregations-outgoing = { $count ->
    [one] 1 discurso fuera
   *[other] { $count } discursos fuera
}
meetings-congregations-saved = Congregación guardada.
meetings-congregations-delete-title = ¿Eliminar { $name }?
meetings-congregations-delete-message = Solo es posible si ningún orador visitante ni discurso fuera pertenece a ella.
meetings-congregations-deleted = Congregación eliminada.
meetings-speakers-add-talk = Añadir un discurso…
meetings-congregations-meeting-day = Reunión del fin de semana
meetings-outgoing-talk-label = Discurso
meetings-outgoing-choose-talk = Elige un discurso
meetings-outgoing-other-talk = Otro discurso (escribe su título)…
meetings-outgoing-talk-help = Los discursos que da (Discursos públicos › Oradores).
meetings-outgoing-talk-no-list = Aún no tiene lista de discursos (Discursos públicos › Oradores): se muestran todos.
meetings-outgoing-talk-title = Título del discurso
meetings-outgoing-talk-title-help = Un discurso sin número, por ejemplo de funeral o de boda.
meetings-outgoing-enter-title = Escribe el título del discurso.
meetings-refresh-workbook = Actualizar guía
meetings-source-title = Obtener la guía de esta semana
meetings-source-refresh-title = Actualizar esta semana desde la guía
meetings-source-help = Descarga el archivo oficial de jw.org y súbelo aquí. Se lee solo en este dispositivo.
meetings-source-missing-help = Esta semana está planificada, pero el texto de la guía no está en este dispositivo. Descarga el archivo de jw.org y súbelo.
meetings-source-refresh-help = Solo cambia esta semana: sus partes siguen la guía y las asignaciones se mantienen. Descarga el archivo de jw.org y súbelo.
meetings-source-obtain = Obtener de la web
meetings-source-download = Descargar de jw.org
meetings-source-upload = Subir archivo
meetings-workbook-on-device = La guía ya está en este dispositivo.
meetings-workbook-file-other-weeks = Este archivo no tiene la semana mostrada. Elige la guía de esta semana.
meetings-weekend-study-refresh = Actualizar estudio
meetings-weekend-source-title = Obtener la edición de estudio de esta semana
meetings-weekend-source-refresh-title = Actualizar esta semana desde la edición de estudio
meetings-weekend-source-help = La edición de estudio de La Atalaya da el artículo de estudio y sus canciones. Descarga el archivo oficial de jw.org y súbelo aquí. Se lee solo en este dispositivo.
meetings-weekend-source-missing-help = Esta semana tiene su artículo de estudio, pero su título no está en este dispositivo. Descarga la edición de estudio de jw.org y súbela.
meetings-weekend-source-refresh-help = Solo cambia esta semana: su artículo y sus canciones siguen la edición; la canción inicial y las asignaciones se mantienen. Descarga el archivo de jw.org y súbelo.
meetings-weekend-study-on-device = La edición de estudio ya está en este dispositivo.
meetings-weekend-study-file-other-weeks = Este archivo no tiene la semana mostrada. Elige la edición de estudio de esta semana.
meetings-announcements = Anuncios
meetings-announcements-subtitle = Noticias y avisos de { $congregation }.
meetings-announcements-count = { $count } de { $max } anuncios
meetings-announcements-none = No hay anuncios
meetings-announcements-none-help = Los anuncios para la congregación aparecen aquí y en la página de inicio.
meetings-announcements-see-all = Ver todos
meetings-announcements-see-all-count = Ver los { $count }
meetings-announcement = Anuncio
meetings-announcement-add = Añadir anuncio
meetings-announcement-since = Desde el { $date }
meetings-announcement-not-public = Aún no es público
meetings-announcement-title = Título
meetings-announcement-description = Descripción
meetings-announcement-from = Público desde
meetings-announcement-from-help = Todos lo ven a partir de este día. Antes, solo quienes pueden cambiar los anuncios.
meetings-announcement-to = Último día
meetings-announcement-to-help = Opcional. Al día siguiente se borra junto con su archivo.
meetings-announcement-file = Archivo
meetings-announcement-file-help = Una foto o un PDF, de hasta { $size }. Las fotos grandes se reducen. El archivo se cifra como el resto de los datos.
meetings-announcement-attach = Adjuntar una foto o un PDF
meetings-announcement-replace = Cambiar el archivo
meetings-announcement-remove-file = Quitar el archivo
meetings-announcement-file-too-big = El archivo es demasiado grande. Elige uno más pequeño (hasta 1,5 MB).
meetings-announcement-file-kind = Solo se pueden adjuntar fotos (JPEG, PNG, WebP, GIF) y archivos PDF.
meetings-announcement-file-unreadable = No se pudo leer esta foto. Prueba con otra.
meetings-announcement-file-gone = Este archivo ya no está disponible.
meetings-announcement-limit-reached = Una congregación guarda hasta { $count } anuncios. Borra uno antiguo primero.
meetings-announcement-saved = Anuncio guardado
meetings-announcement-saving = Guardando…
meetings-announcement-deleted = Anuncio borrado
meetings-announcement-delete-title = ¿Borrar este anuncio?
meetings-announcement-delete-message = Se borra para todos, junto con su archivo.
meetings-announcement-download = Descargar
meetings-announcement-share = Compartir
meetings-announcement-no-pdf-viewer = Este PDF no se puede mostrar aquí (puede estar dañado o protegido con contraseña). Descárgalo para abrirlo.
meetings-congregations-search = Buscar por nombre, número, coordinador o dirección
meetings-congregations-none-found = Ninguna congregación coincide con la búsqueda.
meetings-weekend-hospitality-setting = Hospitalidad para los oradores visitantes
meetings-weekend-hospitality-setting-help = Elige quién acoge a cada orador visitante. Desactivado: no se pide a nadie y el programa no muestra anfitrión.
meetings-weekend-talk-all-help = Se muestran todos los discursos si no se ha elegido orador o si el orador no tiene una lista de discursos (Discursos públicos › Oradores).
meetings-announcement-pages = { $count ->
    [one] 1 página
   *[other] { $count } páginas
}
