# service: textos en español. Los ids empiezan por "service-".
# Reuniones para la predicación (M-15), predicación pública (M-08) y tareas (M-05).

## Compartidos por las reuniones para la predicación y la predicación pública

# "jueves 3 de diciembre"
service-day-title = { $weekday } { $day } de { $month }
service-status-not-sent = Sin enviar
service-status-changed = Modificado · sin enviar
service-status-removed = Eliminado · sin enviar
service-presets = Plantillas
service-preset = Plantilla
service-add-preset = Añadir plantilla
service-preset-on = Activa
service-preset-saved = Plantilla guardada.
service-preset-deleted = Plantilla eliminada.
service-delete-preset-title = ¿Eliminar esta plantilla?
service-presets-locked = Solo los planificadores pueden cambiar las plantillas
service-no-presets-title = Todavía no hay plantillas
service-no-presets-yet = Todavía no hay plantillas.
service-off-not-filled = Desactivada: no se usa
service-fill-month = Completar el mes
service-fill = Completar
service-fill-and-assign = Completar y asignar
service-clear-month = Vaciar el mes
service-send = Enviar
service-send-count = Enviar ({ $count })
service-send-title = ¿Enviar { $month }?
service-clear-title = ¿Vaciar { $month }?
service-month-cleared = El mes está vacío.
service-changes-sent = { $count ->
    [one] 1 cambio enviado.
   *[other] { $count } cambios enviados.
}
service-days-skipped = { $count ->
    [one] 1 día omitido: la congregación está fuera.
   *[other] { $count } días omitidos: la congregación está fuera.
}
service-view-list = Lista
service-view-calendar = Calendario
service-view-statistics = Estadísticas
service-last-months = Últimos { $count } meses
service-nothing-planned = Nada planificado para { $month }
service-appear-when-sent = Aparecen aquí cuando se envían.
service-not-sent-help = Sin enviar: solo lo ven los planificadores.
service-changed-title = Modificado, sin enviar
service-removed-title = Eliminado, sin enviar
service-keep-it = Conservar
service-delete-sent-message = Ya se envió: todos lo siguen viendo hasta que envíes el mes.
service-delete-unsent-message = No se envió, así que nadie más lo vio.
service-place = Lugar
service-place-default = Salón del Reino
service-place-example-hall = Por ejemplo: Salón del Reino
service-place-example-square = Por ejemplo: plaza del mercado
service-start = Inicio
service-end = Fin
service-other-baptised = Otros publicadores bautizados
service-warning-away = Esta persona está ausente ese día.
service-warning-not-at-this-time = Esta persona no está disponible a esta hora.
service-nobody-has-privilege = Nadie tiene el privilegio todavía.
service-availability-per-preset = Disponibilidad por plantilla
service-fewest-first = Primero las de menos disponibles: son las más difíciles de cubrir.
service-available-of-total = { $count } de { $total } disponibles
service-highlights = Lo más destacado
service-fewest-available = Menos disponibles: { $preset }
service-most-available = Más disponibles: { $preset }
service-stat-with-privilege = con el privilegio
service-stat-on-average = de media

# Quién puede en una reunión o un turno
service-fit-available = Disponible
service-fit-not-at-this-time = No disponible a esta hora
service-fit-already-conducts = Ya dirige ese día
service-fit-already-has-shift = Ya tiene un turno ese día
service-fit-away = Ausente
service-fit-not-supervisor = No es responsable de turno
service-fit-other-gender = Otro sexo
service-fit-no-privilege = Sin el privilegio

# Errores de formulario
service-error-choose-day = Elige un día.
service-error-time = Escribe la hora, por ejemplo 10:00.
service-error-place = Escribe el lugar.
service-error-date = Escribe la fecha.
service-error-preset-exists = Ya hay una plantilla para este día, hora y lugar.
service-error-choose-from-list = Elige a alguien de la lista.
service-error-start = Escribe el inicio, por ejemplo 09:00.
service-error-end = Escribe el fin, por ejemplo 11:00.
service-error-end-after-start = El fin debe ser después del inicio.
service-error-shift-needs-someone = Un turno necesita al menos una persona.
service-error-add-person = Añade al menos una persona.
service-error-person-twice = Alguien está en dos puestos de este turno.

## Reuniones para la predicación

service-meetings-title = Reuniones para la predicación
service-meetings-subtitle = { $congregation } · Dónde y cuándo reunirse para predicar, y quién dirige
service-meetings-intro = Las reuniones para la predicación de { $month }. Los cambios aparecen aquí cuando se envían.
# "Cada lunes a las 10:00"
service-preset-label = Cada { $weekday } a las { $time }
service-conductor = Conductor
service-no-conductor = Sin conductor
service-no-conductor-lower = sin conductor
service-no-conductor-yet = Sin conductor todavía
service-meetings-add = Añadir reunión
service-meetings-add-presets-first = Primero añade las reuniones semanales (Plantillas).
service-meetings-filled-none = El mes ya tiene todas las reuniones de las plantillas.
service-meetings-added = { $count ->
    [one] 1 reunión añadida.
   *[other] { $count } reuniones añadidas.
}
service-meetings-with-conductor = { $count ->
    [one] 1 con conductor.
   *[other] { $count } con conductor.
}
service-meetings-without-conductor = { $count ->
    [one] 1 sin conductor: nadie está disponible.
   *[other] { $count } sin conductor: nadie está disponible.
}
service-conductors-assigned = { $count ->
    [one] 1 conductor asignado.
   *[other] { $count } conductores asignados.
}
service-meetings-left-without = { $count ->
    [one] 1 reunión sin conductor: nadie está disponible.
   *[other] { $count } reuniones sin conductor: nadie está disponible.
}
service-meetings-all-have-conductor = Todas las reuniones ya tienen conductor.
service-meetings-export-empty = No hay reuniones que exportar en este mes.
service-meetings-export-csv = Las reuniones del mes, para hojas de cálculo
service-meetings-fill-help = Cada plantilla en sus días, sin conductores
service-meetings-fill-assign-help = Cada plantilla, y un conductor para cada reunión
service-meetings-assign = Asignar las vacías
service-meetings-assign-help = Un conductor para las reuniones que no tienen
service-meetings-clear-help = Eliminar todas las reuniones del mes
service-meetings-send-new = { $count ->
    [one] 1 nueva
   *[other] { $count } nuevas
}
service-meetings-send-changed = { $count ->
    [one] 1 modificada
   *[other] { $count } modificadas
}
service-meetings-send-removed = { $count ->
    [one] 1 eliminada
   *[other] { $count } eliminadas
}
service-meetings-send-message = { $changes }. Todos los que pueden ver las reuniones para la predicación las verán como están ahora.
service-meetings-clear-message = Se eliminan todas las reuniones del mes. Las que se enviaron siguen visibles para todos hasta que vuelvas a enviar.
service-meetings-nothing-help = Usa Completar el mes para añadir las reuniones semanales, o Añadir reunión para una sola.
service-meetings-nothing-help-no-presets = Añade las reuniones semanales en Plantillas y luego usa Completar el mes.
service-meetings-unsent = { $count ->
    [one] 1 cambio sin enviar: solo lo ven los planificadores. Envía cuando el mes esté listo.
   *[other] { $count } cambios sin enviar: solo los ven los planificadores. Envía cuando el mes esté listo.
}
service-meetings-no-conductor-count = { $count ->
    [one] 1 reunión no tiene conductor.
   *[other] { $count } reuniones no tienen conductor.
}
service-meetings-all-sent = { $count ->
    [one] Todo está enviado: todos ven esta reunión.
   *[other] Todo está enviado: todos ven estas { $count } reuniones.
}
service-meetings-empty-title = No hay reuniones para la predicación este mes
service-meetings-empty-planner = Completa el mes con las plantillas o añade una reunión.
service-meetings-calendar-legend = Azul: enviada. Amarillo: sin enviar. Rojo: sin conductor.
service-meetings-calendar-empty = No hay reuniones para la predicación en este mes.
service-meetings-presets-locked-help = Pide a un administrador permiso de escritura en Reuniones para la predicación.
service-meetings-presets-subtitle = { $congregation } · Reuniones para la predicación: las reuniones semanales y quién puede dirigirlas
service-stat-meetings = Reuniones
service-stat-sent-meetings = reuniones enviadas
service-stat-with-conductor = Con conductor
service-stat-conducted = Dirigieron
service-meetings-per-conductor = Reuniones por conductor
service-meetings-count = { $count ->
    [one] 1 reunión
   *[other] { $count } reuniones
}
service-most-meetings = Más reuniones: { $name }
service-meetings-in-last-months = { $count ->
    [one] 1 reunión en los últimos { $months } meses
   *[other] { $count } reuniones en los últimos { $months } meses
}
service-without-conductor-count = { $count } sin conductor
service-sent-nobody-conducted = Reuniones enviadas que nadie dirigió
service-without-meeting-count = { $count } sin ninguna reunión
service-meetings-presets-intro = Las reuniones habituales de una semana. Completar el mes las añade a cada día que corresponde y asigna solo a quienes pueden dirigir esa reunión.
service-meetings-nobody-can-conduct = Nadie puede dirigir todavía
service-meetings-give-privilege = Da el privilegio “Reunión para la predicación” en Usuarios › Privilegios.
service-meetings-presets-example = Por ejemplo: cada lunes a las 10:00 en el Salón del Reino.
service-can-conduct-count = { $count } de { $total } pueden dirigir
service-meetings-preset-title = Reunión semanal
service-meetings-preset-description = Una reunión para la predicación que se hace cada semana.
service-meetings-preset-off-help = Desactivada: Completar el mes la omite, por ejemplo durante unas semanas. Las reuniones ya creadas se quedan. Actívala cuando vuelva.
service-who-can-conduct = Quién puede dirigirla
service-who-can-conduct-help = { $count } de { $total } con el privilegio. Marca quién está disponible a esta hora: solo a ellos se les asigna.
service-meetings-nobody-has-privilege = Nadie tiene todavía el privilegio “Reunión para la predicación”.
service-meetings-delete-preset-message = Las reuniones ya creadas con ella se quedan. Completar el mes ya no la añade.
service-meetings-preset-none = Ninguna: una reunión puntual
service-meetings-warning-no-privilege = Esta persona no tiene el privilegio “Reunión para la predicación”.
service-meetings-warning-busy = Esta persona ya dirige otra reunión ese día.
service-meetings-saved = Reunión guardada. Envíala cuando el mes esté listo.
service-meetings-added-one = Reunión añadida. Envíala cuando el mes esté listo.
service-meetings-dialog-description = Cuándo y dónde, y quién dirige.
service-meetings-still-sees-sent = Todos siguen viendo la versión enviada: { $version }.
service-meetings-removed-help = Todos siguen viendo esta reunión hasta que envíes el mes.
service-meetings-kept = La reunión se conserva.
service-meetings-delete-title = ¿Eliminar esta reunión?
service-meetings-deleted = Reunión eliminada.

## Predicación pública

service-witnessing-subtitle = { $congregation } · Turnos en los exhibidores y puestos, y quién participa
service-witnessing-intro = Los turnos de predicación pública de { $month }. Los cambios aparecen aquí cuando se envían.
# "Cada lunes 09:00–11:00"
service-shift-preset-label = Cada { $weekday } { $start }–{ $end }
service-role-supervisor = Responsable del turno
service-role-supervisor-short = Responsable
service-role-supervisors = Responsables de turno
service-role-supervisors-short = Responsables
service-role-brothers = Hermanos
service-role-sisters = Hermanas
service-role-anyone = Hermanos o hermanas
service-role-anyone-short = Cualquiera
service-needs-supervisors = { $count ->
    [one] 1 responsable
   *[other] { $count } responsables
}
service-needs-brothers = { $count ->
    [one] 1 hermano
   *[other] { $count } hermanos
}
service-needs-sisters = { $count ->
    [one] 1 hermana
   *[other] { $count } hermanas
}
service-needs-anyone = { $count ->
    [one] 1 hermano o hermana
   *[other] { $count } hermanos o hermanas
}
service-choose-supervisor = Elige un responsable del turno
service-choose-brother = Elige un hermano
service-choose-sister = Elige una hermana
service-choose-publisher = Elige un publicador
service-nobody-yet = Nadie todavía
service-people-filled = { $count } de { $total } personas
service-no-supervisor = Sin responsable
service-shifts-add = Añadir turno
service-shifts-add-presets-first = Primero añade los turnos semanales (Horarios) o activa alguno.
service-shifts-filled-none = El mes ya tiene todos los turnos de los horarios.
service-shifts-added = { $count ->
    [one] 1 turno añadido.
   *[other] { $count } turnos añadidos.
}
service-places-filled = { $count ->
    [one] 1 puesto cubierto.
   *[other] { $count } puestos cubiertos.
}
service-places-empty = { $count ->
    [one] 1 puesto vacío: nadie encaja.
   *[other] { $count } puestos vacíos: nadie encaja.
}
service-places-still-empty = { $count ->
    [one] 1 sigue vacío: nadie encaja.
   *[other] { $count } siguen vacíos: nadie encaja.
}
service-every-place-filled = Todos los puestos ya tienen a alguien.
service-shifts-export-empty = No hay turnos que exportar en este mes.
service-shifts-export-csv = Los turnos del mes, para hojas de cálculo
service-shifts-fill-help = Cada horario en sus días, sin personas
service-shifts-fill-assign-help = Cada horario, y personas para cada puesto
service-shifts-assign = Asignar los puestos vacíos
service-shifts-assign-help = Personas para los puestos que no tienen a nadie
service-shifts-clear-help = Eliminar todos los turnos del mes
service-shifts-send-new = { $count ->
    [one] 1 nuevo
   *[other] { $count } nuevos
}
service-shifts-send-changed = { $count ->
    [one] 1 modificado
   *[other] { $count } modificados
}
service-shifts-send-removed = { $count ->
    [one] 1 eliminado
   *[other] { $count } eliminados
}
service-shifts-send-message = { $changes }. Todos los que pueden ver la predicación pública verán los turnos como están ahora, y las personas afectadas recibirán un aviso.
service-shifts-clear-message = Se eliminan todos los turnos del mes. Los que se enviaron siguen visibles para todos hasta que vuelvas a enviar.
service-shifts-nothing-help = Usa Completar el mes para añadir los turnos semanales de los horarios, o Añadir turno para uno solo.
service-shifts-unsent = { $count ->
    [one] 1 cambio sin enviar: solo lo ven los planificadores.
   *[other] { $count } cambios sin enviar: solo los ven los planificadores.
}
service-places-without-anyone = { $count ->
    [one] 1 puesto está sin nadie.
   *[other] { $count } puestos están sin nadie.
}
service-shifts-without-supervisor = { $count ->
    [one] 1 turno no tiene responsable.
   *[other] { $count } turnos no tienen responsable.
}
service-shifts-all-done = Todo está enviado y todos los puestos están cubiertos.
service-shifts-empty-title = No hay turnos este mes
service-shifts-empty-planner = Completa el mes con los horarios o añade un turno.
service-shifts-calendar-legend = Azul: enviado y completo. Amarillo: sin enviar o con puestos vacíos. Rojo: nadie todavía.
service-shifts-calendar-empty = No hay turnos en este mes.
service-people-per-shift = Personas por turno
service-shifts-presets-locked-help = Pide a un administrador permiso de escritura en Predicación pública.
service-shifts-presets-subtitle = { $congregation } · Predicación pública: los turnos semanales y los responsables de turno
service-shifts-presets-intro = Los turnos habituales de una semana. Completar el mes los añade a cada día que corresponde y asigna solo a quienes están marcados como disponibles.
service-shifts-nobody-can-take-part = Nadie puede participar todavía
service-shifts-give-privilege = Da el privilegio “Predicación pública” en Usuarios › Privilegios.
service-supervisors-switch = Los turnos tienen un responsable
service-supervisors-switch-help = Un hermano o hermana que se encarga de las personas del turno. Cada horario dice cuántos.
service-supervisors-count = { $count } de { $total } pueden ser responsables de turno.
service-choose-who = Elegir quiénes
service-shifts-presets-example = Por ejemplo: cada martes 09:00–11:00 en la plaza del mercado, con 1 responsable y 2 publicadores.
service-supervisors-dialog-description = Quién puede ser responsable de turno. Solo personas con el privilegio “Predicación pública”.
service-supervisors-saved = Responsables de turno guardados.
service-chosen-count = { $count ->
    [one] 1 elegido.
   *[other] { $count } elegidos.
}
service-shifts-preset-title = Turno semanal
service-shifts-preset-description = Un turno de predicación pública que se hace cada semana.
service-shifts-preset-off-help = Desactivado: Completar el mes lo omite, por ejemplo durante unas semanas. Los turnos ya creados se quedan.
service-who-is-available = Quién está disponible
service-who-is-available-help = { $count } de { $total } con el privilegio. Marca quién puede participar a esta hora: solo a ellos se les asigna.
service-shifts-nobody-has-privilege = Nadie tiene todavía el privilegio “Predicación pública”.
service-shifts-delete-preset-message = Los turnos ya creados con él se quedan. Completar el mes ya no lo añade.
service-shifts-preset-none = Ninguno: un turno puntual
service-place-empty = Vacío
service-shifts-saved = Turno guardado. Envíalo cuando el mes esté listo.
service-shifts-added-one = Turno añadido. Envíalo cuando el mes esté listo.
service-shifts-dialog-title = Turno de predicación pública
service-shifts-dialog-description = Cuándo y dónde, y quién participa.
service-shifts-still-sees-sent = Todos siguen viendo la versión que enviaste hasta que envíes el mes.
service-shifts-removed-help = Todos siguen viendo este turno hasta que envíes el mes.
service-shifts-kept = El turno se conserva.
service-who-takes-part = Quién participa
service-who-takes-part-help = Toca a alguien para cambiarlo. × lo quita (un puesto vacío desaparece). Cuántas personas de cada tipo necesita un turno se indica en su horario.
service-add-person = Añadir persona
service-add-supervisor = Añadir responsable
service-no-shift-supervisor = Sin responsable del turno
service-no-shift-supervisor-help = Los responsables de turno están activados, pero nadie de este turno lo es. Añade un responsable o guárdalo así.
service-shifts-delete-title = ¿Eliminar este turno?
service-shifts-deleted = Turno eliminado.
service-nobody-leave-empty = Nadie (dejar vacío)
service-stat-shifts = Turnos
service-stat-sent-shifts = turnos enviados
service-stat-places-filled = Puestos cubiertos
service-stat-took-part = Participaron
service-shifts-per-person = Turnos por persona
service-as-supervisor-count = { $count } como responsable del turno
service-shifts-count = { $count ->
    [one] 1 turno
   *[other] { $count } turnos
}
service-not-enough-for-shift = { $place } · no alcanza para un turno
service-most-shifts = Más turnos: { $name }
service-shifts-in-last-months = { $count ->
    [one] 1 turno en los últimos { $months } meses
   *[other] { $count } turnos en los últimos { $months } meses
}
service-without-shift-count = { $count } sin ningún turno

## Tareas (Departamentos)

service-department-audio-video = Audio, video y plataforma
service-department-attendants = Acomodadores
service-department-microphones = Micrófonos
service-department-cleaning = Limpieza
service-department-maintenance = Mantenimiento
service-duty-audio = Audio
service-duty-video = Video
service-duty-stage = Plataforma
service-duty-zoom-host = Anfitrión de Zoom
service-duty-zoom-attendant = Acomodador de Zoom
service-duty-entrance = Entrada
service-duty-hall = Auditorio
service-duty-roving-microphones = Micrófonos de mano
service-duty-numbered = { $name } { $number }
service-duty-removed = Tarea eliminada
service-duties-notice-title = Tareas · { $meeting }
service-error-duty-name = Escribe un nombre para la tarea.
service-error-duty-not-scheduled = La limpieza y el mantenimiento no se programan por reunión.
service-error-duty-name-taken = Este departamento ya tiene una tarea con este nombre.
service-error-duty-slots = Una tarea tiene de 1 a { $max } personas por reunión.
service-error-duty-meeting = Elige al menos una reunión.
service-error-duty-gone = Esta tarea ya no existe.
service-error-duty-fewer-places = Esta tarea tiene menos puestos.
service-error-may-not-do-duty = { $name } no puede hacer esta tarea.
service-error-cleaning-weeks = Cada grupo limpia al menos una semana.
service-error-cleaning-start = Escribe la primera semana del turno de limpieza.
service-error-maintenance-title = Escribe lo que hay que hacer.
service-error-maintenance-due = Escribe la fecha límite como una fecha.
service-error-maintenance-every = Una tarea que se repite lo hace después de al menos un día.
service-duty-busy-other = { $meeting }: { $what }
service-duties-notice-title-department = { $meeting } · { $department }

# Departments (duties, cleaning, maintenance)
service-duties-subtitle = { $congregation } · las dos reuniones de cada semana
service-duties-fill-help = El mejor candidato libre para cada lugar vacío (primero quien no tiene nada más esa semana)
service-duties-send-message = Todos los que pueden ver { $department } ven las asignaciones como están ahora, y solo las personas cuyas asignaciones son nuevas, cambian o se quitan reciben un aviso. Los demás departamentos se envían en sus páginas.
service-duties-sent = { $count ->
    [one] 1 reunión enviada.
   *[other] { $count } reuniones enviadas.
}
service-duties-count = { $count ->
    [one] 1 asignación
   *[other] { $count } asignaciones
}
service-week-of = Semana del { $date }
service-no-duty-types = Aún no hay asignaciones
service-no-duty-types-help = Añade las asignaciones de este departamento en Tipos de asignación (Ajustes).
service-no-duties-at-meeting = No hay asignaciones de este departamento en esta reunión.
service-place-number = Lugar { $number }
service-duty-optional = Opcional
service-duty-optional-help = Un lugar vacío está bien (por ejemplo, un acomodador de Zoom cuando nadie sigue en línea): no cuenta como faltante.
service-choose-duty-help = { $meeting } · { $day } · Primero quien no tiene nada más esa semana y lleva más tiempo sin esta asignación.
service-choose-nobody = Nadie puede hacer esta asignación. Da el privilegio en Usuarios › Privilegios o cambia quién puede hacerla en Tipos de asignación.
service-group-busy-week = Ya tiene algo esa semana
service-last-this-duty = Esta asignación { $when }
service-never-this-duty = Nunca ha tenido esta asignación
service-last-duty = Última asignación { $when }
service-never-duty = Nunca ha tenido una asignación aquí
service-duty-types = Tipos de asignación
service-duty-types-help = Qué se hace en las reuniones, cuántas personas y quién puede hacerlo. El orden aquí es el de la página.
service-duty-add = Añadir una asignación
service-duty-edit = Cambiar la asignación
service-duty-people = Personas por reunión
service-duty-people-help = De 1 a 10.
service-duty-who = Quién puede hacerla
service-duty-who-people = Personas elegidas
service-duty-who-privilege = Privilegio { $privilege }
service-duty-who-nobody = Nadie elegido
service-duty-both-meetings = Las dos reuniones
service-duty-saved = Asignación guardada.
service-duty-deleted = Asignación eliminada.
service-duty-delete-title = ¿Eliminar esta asignación?
service-duty-delete-message = Sus lugares se quitan de las reuniones no enviadas. Las reuniones enviadas conservan lo enviado.
service-stat-with-duty = Tuvieron asignación
service-stat-who-may = de quienes pueden
service-stat-per-person = Asignaciones por persona
service-stat-never = Nunca tuvieron una
service-stat-never-help = en este periodo
service-stat-nobody = Aún nadie puede hacer estas asignaciones.
service-stat-per-duty = Lugares llenos por asignación
service-stat-longest = Más tiempo sin asignación
service-cleaning-subtitle = { $congregation } · quién limpia y cuándo
service-cleaning-add = Añadir un programa
service-cleaning-edit = Cambiar el programa
service-cleaning-times = Fechas
service-cleaning-schedules = Programas
service-cleaning-none = Aún no hay programas de limpieza
service-cleaning-none-help = Aparecen aquí cuando se planifica la limpieza.
service-cleaning-none-help-planner = Añade un programa: después de las reuniones, cada pocas semanas o una vez al mes, por los grupos de predicación por turnos, por personas elegidas o por cualquiera.
service-cleaning-no-times = No hay limpieza este mes.
service-cleaning-cancelled = Sin limpieza
service-cleaning-changed = Cambiada
service-cleaning-past = Pasada
service-cleaning-away = { $count ->
    [one] 1 ausente
   *[other] { $count } ausentes
}
service-cleaning-group-people = { $group } ({ $count })
service-cleaning-change-help = { $schedule } · Otro grupo u otras personas solo esta vez, o sin limpieza.
service-cleaning-change-saved = Esta fecha se ha cambiado.
service-cleaning-group = Grupo
service-cleaning-cancel-time = Sin limpieza esta vez
service-cleaning-undo-change = Volver al programa
service-cleaning-when = Cuándo
service-cleaning-who = Quién
service-cleaning-when-after = Después de las reuniones
service-cleaning-when-weeks = Cada pocas semanas
service-cleaning-when-monthly = Una vez al mes
service-cleaning-after-both = Después de la reunión de entre semana y la del fin de semana
service-cleaning-after-midweek = Después de la reunión de entre semana
service-cleaning-after-weekend = Después de la reunión del fin de semana
service-cleaning-every-week = Cada { $weekday }
service-cleaning-every-weeks = Cada { $count } semanas, el { $weekday }
service-cleaning-monthly = El { $nth } { $weekday } de cada mes
service-cleaning-nth-1 = primer
service-cleaning-nth-2 = segundo
service-cleaning-nth-3 = tercer
service-cleaning-nth-4 = cuarto
service-cleaning-nth-last = último
service-cleaning-every-how-many = Cada cuántas semanas
service-cleaning-weekday = Día
service-cleaning-which = Cuál
service-cleaning-time-help = Opcional.
service-cleaning-who-groups-short = Grupos por turnos
service-cleaning-who-people-short = Personas elegidas
service-cleaning-who-everyone-short = Cualquiera
service-cleaning-who-groups = { $count ->
    [one] El grupo { $names }
   *[other] { $count } grupos por turnos: { $names }
}
service-cleaning-who-people = { $count } personas por turnos, { $per } cada vez
service-cleaning-who-everyone = Cualquier publicador por turnos, { $per } cada vez
service-cleaning-times-each = Veces seguidas por grupo
service-cleaning-per-time = Personas cada vez
service-cleaning-groups-help = Los grupos se turnan en el orden en que los eliges.
service-cleaning-everyone-help = Cada publicador tiene su turno, por orden alfabético; quienes están ausentes ese día se saltan.
service-cleaning-dialog-help = Cuándo es la limpieza y quién la hace. Quienes están ausentes se saltan.
service-cleaning-name-placeholder = Por ejemplo: Después de las reuniones
service-cleaning-saved = Programa guardado.
service-cleaning-deleted = Programa eliminado.
service-cleaning-delete-title = ¿Eliminar este programa?
service-cleaning-delete-message = Se quitan sus fechas y sus cambios.
service-cleaning-error-name = Escribe un nombre para el programa.
service-cleaning-error-name-taken = Ya hay un programa con este nombre.
service-cleaning-error-start = Elige el primer día.
service-cleaning-error-until = El final no puede ser antes del primer día.
service-cleaning-error-time = Escribe la hora como HH:MM.
service-cleaning-error-meeting = Elige al menos una reunión.
service-cleaning-error-every = Elige con qué frecuencia.
service-cleaning-error-groups = Elige al menos un grupo.
service-cleaning-error-people = Elige al menos una persona.
service-cleaning-stat-times = Limpiezas
service-cleaning-stat-cancelled = { $count ->
    [one] 1 sin limpieza
   *[other] { $count } sin limpieza
}
service-cleaning-stat-people = Personas que limpiaron
service-cleaning-stat-people-help = al menos una vez
service-cleaning-stat-next = Próximos 30 días
service-cleaning-stat-next-help = limpiezas previstas
service-cleaning-stat-per-group = Limpiezas por grupo
service-cleaning-stat-no-groups = No hay programas por grupos.
service-cleaning-stat-nobody = Nadie limpió en este periodo.
service-maintenance-subtitle = { $congregation } · { $open } abiertas, { $overdue } atrasadas
service-maintenance-add = Añadir una tarea
service-maintenance-tags = Categorías y etiquetas
service-maintenance-categories = Categorías
service-maintenance-categories-help = Agrupa las tareas (por ejemplo electricidad, edificio, seguridad).
service-maintenance-labels-help = Marca tareas de distintas categorías (por ejemplo urgente, exterior).
service-maintenance-tab-open = Abiertas
service-maintenance-tab-done = Hechas
service-maintenance-search = Buscar tareas
service-maintenance-none-open = No hay tareas abiertas
service-maintenance-none-done = Aún no hay tareas hechas
service-maintenance-none-help = Las tareas tienen una fecha, las personas que se encargan y una categoría. Informan desde Mis asignaciones.
service-maintenance-no-category = Sin categoría
service-maintenance-done = Hecha
service-maintenance-open = Abierta
service-maintenance-overdue-since = Atrasada desde el { $date }
service-maintenance-due-on = Para el { $date }
service-maintenance-nobody = Aún nadie se encarga
service-maintenance-reported-done = Hecha
service-maintenance-reported-not-done = Sin terminar
service-maintenance-dialog-help = Qué hacer, para cuándo y quién se encarga. Sigue abierta hasta que alguien informe que está hecha.
service-maintenance-title-placeholder = Por ejemplo: Revisar los extintores
service-maintenance-date = Fecha
service-maintenance-every = Repetir cada (días)
service-maintenance-every-help = Vacío: una vez.
service-maintenance-category = Categoría
service-maintenance-who = Quién se encarga
service-maintenance-who-help = Personas con el privilegio Mantenimiento. Se marca quién está ausente en la fecha.
service-maintenance-no-people = Aún nadie tiene el privilegio Mantenimiento. Dalo en Usuarios › Privilegios.
service-maintenance-reports = Informes
service-maintenance-mark-done = Marcar como hecha
service-maintenance-marked-done = Tarea marcada como hecha.
service-maintenance-saved = Tarea guardada.
service-maintenance-deleted = Tarea eliminada.
service-maintenance-delete-title = ¿Eliminar esta tarea?
service-maintenance-delete-message = Sus informes se conservan.
service-maintenance-tag-saved = Guardado.
service-maintenance-tasks-count = { $count ->
    [one] 1 tarea
   *[other] { $count } tareas
}
service-maintenance-error-gone = Esta tarea ya no existe.
service-maintenance-error-not-yours = Solo quienes se encargan de una tarea pueden informar sobre ella.
service-maintenance-error-date = Elige una fecha válida.
service-maintenance-error-note = Di qué falta, para que los demás sepan por qué sigue abierta.
service-maintenance-error-tag-name = Escribe un nombre.
service-maintenance-error-tag-taken = Este nombre ya se usa.
service-maintenance-stat-overdue = Atrasadas
service-maintenance-stat-reports = Informadas como hechas
service-maintenance-stat-by-category = Tareas por categoría
service-maintenance-stat-category-detail = { $open } abiertas · { $overdue } atrasadas · { $done } hechas
service-maintenance-stat-done-per-month = Informadas como hechas por mes
service-maintenance-stat-person-detail = { $done } hechas · { $not_done } sin terminar
service-export-title = Exportar { $what }
service-export-empty = No hay nada que exportar en estos meses.
service-export-lines = { $count ->
    [one] 1 línea
   *[other] { $count } líneas
}
service-export-meeting = Reunión
service-export-duties-help = Cada reunión de los meses elegidos, una línea por reunión, con quién tiene cada asignación.
service-export-cleaning-help = Cada limpieza de los meses elegidos, con quién limpia.
service-export-maintenance-help = Cada tarea con su categoría, estado, personas y último informe.
service-export-state = Estado
service-export-last-report = Último informe
service-cleaning-schedule = Programa
service-maintenance-error-future = El día en que se hizo no puede ser en el futuro.
service-maintenance-done-on = Hecha el
service-maintenance-done-on-help = El día en que se hizo; la próxima fecha cuenta desde ese día.

service-maintenance-tag-delete-title = ¿Eliminar «{ $name }»?
service-maintenance-tag-delete-message = Las tareas que la usan conservan sus demás datos.
service-together-title = Asignar juntos
service-together-switch = Las parejas se asignan juntas
service-together-switch-help = Al rellenar un mes, las parejas (por ejemplo un matrimonio) van al mismo turno cuando ambos pueden. Si no comparten ningún turno disponible, se asignan por separado.
service-together-count = { $count ->
    [one] 1 pareja
   *[other] { $count } parejas
}
service-together-families = Emparejar familias
service-together-families-done = { $count ->
    [one] 1 pareja nueva de las familias.
   *[other] { $count } parejas nuevas de las familias.
}
service-together-nobody = Sin pareja
service-together-with = Con { $names }
service-together-dialog-help = Elige a alguien para indicar con quién se le puede asignar.
service-together-family = Familia
service-together-partners-of = Parejas de { $name }
service-together-partners-help = Se asignan juntos cuando ambos pueden. Los familiares aparecen primero.
service-together-saved = Parejas guardadas.
service-apart-title = No asignar juntos
service-apart-help = Al rellenar un mes, estas personas nunca van al mismo turno. Si las eliges a mano, aparece un aviso.
service-apart-count = { $count ->
    [one] 1 pareja
   *[other] { $count } parejas
}
service-apart-dialog-help = Elige a alguien para indicar con quién no se le asigna nunca.
service-apart-from = No con { $names }
service-apart-of = Separar a { $name }
service-apart-people-help = Nunca van al mismo turno. Quien elijas aquí deja de ser su pareja.
service-apart-tag = No juntos
service-apart-warning = Personas que no deben ir juntas
service-apart-warning-help = Estas personas no se asignan juntas: { $names }.
service-together-always-title = Siempre juntos
service-together-always-help = Activado: si ambos pueden, al rellenar un mes van los dos al turno o ninguno. Desactivado: juntos cuando sea posible.
service-together-always-with = Siempre con { $name }
service-together-suggested = Parejas de alguien de este turno
service-together-with-always = Con { $names } · { $count } siempre
service-shifts-schedules = Horarios
service-shifts-schedule = Horario
service-shifts-add-schedule = Añadir horario
service-shifts-schedule-on = Activo
service-shifts-schedule-saved = Horario guardado.
service-shifts-schedule-deleted = Horario eliminado.
service-shifts-delete-schedule-title = ¿Eliminar este horario?
service-shifts-schedules-locked = Solo los planificadores pueden cambiar los horarios
service-shifts-no-schedules-title = Todavía no hay horarios
service-shifts-no-schedules-yet = Todavía no hay horarios.
service-shifts-availability-per-schedule = Disponibilidad por horario
service-filter-kept-apart = Separado de alguien
service-filter-not-kept-apart = No separado de nadie
service-filter-has-partners = Con pareja
service-filter-no-partner = Sin pareja
service-filter-chosen = Elegidos
service-filter-chosen-yes = Elegido
service-filter-chosen-no = No elegido
service-filter-supervisor = Responsable de turno
service-filter-supervisor-yes = Responsable
service-filter-supervisor-no = No es responsable
service-filter-nobody = Nadie coincide con la búsqueda y los filtros.
