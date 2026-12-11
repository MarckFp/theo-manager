# people: español neutro (tú; sin "vosotros" ni regionalismos).
# Familias, grupos de predicación, privilegios, ausencias, eventos.

## Compartido en esta área

people-all-users = Todos los usuarios
people-members = Miembros
people-members-count = { $count ->
    [one] { $count } miembro
   *[other] { $count } miembros
}
people-people-shown = { $total ->
    [one] { $shown } de { $total } persona
   *[other] { $shown } de { $total } personas
}
people-whole-congregation = Toda la congregación
people-chosen-people = Personas elegidas
people-first-day = Primer día
people-last-day = Último día
people-choose = Elige…
people-choose-person = Elige una persona…
people-close = Cerrar
people-continue = Continuar
people-please-check = Revisa esto
people-check-fields = Revisa los campos marcados en rojo.
people-delete-named = ¿Eliminar { $name }?
people-deleted-named = Se eliminó { $name }.
people-after-saving = Después de guardar
people-when = Cuándo
people-when-now = Ahora
people-when-away-now = Ausente ahora
people-when-upcoming = Próximas
people-when-past = Pasadas
people-status-current = Actuales

## Errores (se comprueban antes de guardar)

people-error-title = Escribe un título.
people-error-first-day = Indica el primer día.
people-error-last-day = Indica el último día.
people-error-last-before-first = El último día no puede ser anterior al primero.
people-error-person = Elige una persona.
people-error-person-or-congregation = Elige una persona o toda la congregación.
people-error-event-people = Elige al menos una persona, o hazlo para toda la congregación.

## Familias

people-family-of = Familia de { $name }
people-families-subtitle = { $congregation } · Familias, su cabeza y el parentesco de sus miembros
people-families-search = Buscar por nombre de un miembro
people-families-shown = { $total ->
    [one] { $shown } de { $total } familia
   *[other] { $shown } de { $total } familias
}
people-families-none = Todavía no hay familias
people-families-none-help = Agrega una familia, o agrega un familiar en la página de una persona.
people-families-none-match = Ninguna familia coincide
people-size-5-or-more = 5 o más
people-family-add = Agregar familia
people-family-add-help = Elige dos personas que todavía no estén en una familia. Puedes agregar más miembros en la página de la familia.
people-family-add-error = Elige la cabeza de familia, otra persona y su parentesco.
people-family-added = Familia agregada.
people-family-head-help = El contacto principal de la familia.
people-family-head-help-named = El contacto principal de la familia. La familia lleva el nombre de la cabeza de familia.
people-family-another-member = Otro miembro
people-family-relation-to-head = Parentesco con la cabeza de familia
people-family-not-found = Familia no encontrada
people-family-missing = Esta familia no existe
people-family-missing-help = Puede que se haya eliminado.
people-family-member = Miembro de la familia
people-family-head-saved = Cabeza de familia guardada.
people-family-delete = Eliminar familia
people-family-moved-title = Esta familia se mudó
people-family-moved-help = Todos sus miembros se mudaron. Se conservan durante 1 año.
people-family-relationships-hint = El parentesco se muestra desde el punto de vista de la cabeza de familia. Para cambiarlo, abre la persona y usa su tarjeta Familia.
people-family-remove-member = Quitar de la familia
people-family-removed-last = Quitado. Solo quedaba un miembro, así que se eliminó la familia.
people-family-member-removed = Quitado de la familia.
people-family-delete-message = Se elimina la familia. Sus miembros y sus datos se conservan; solo quedan sin familia.
people-family-deleted = Familia eliminada.
people-family-member-added = Miembro agregado.
people-family-add-member = Agregar miembro
people-family-add-member-help = Solo aparecen las personas que no están en una familia.
people-family-relation-to = Parentesco con { $name }

## Grupos de predicación

people-group-role = Función
people-group-assistant-named = Auxiliar: { $name }
people-group-no-leaders = Todavía sin superintendente ni auxiliar
people-groups-export-title = { $congregation } · Grupos de predicación
people-groups-export-subtitle = { $groups ->
    [one] { $groups } grupo
   *[other] { $groups } grupos
} · { $people ->
    [one] { $people } persona
   *[other] { $people } personas
}
people-group-no-overseer = Sin superintendente
people-group-no-assistant = Sin auxiliar
people-group-irregular-count = { $count ->
    [one] { $count } irregular o inactivo
   *[other] { $count } irregulares o inactivos
}
people-groups-nothing-to-export = Todavía no hay grupos para exportar.
people-groups-subtitle = { $congregation } · Grupos, superintendentes y auxiliares
people-groups-csv-description = Todos los grupos, una fila por persona
people-group-add = Agregar grupo
people-groups-unassigned = { $count ->
    [one] { $count } publicador no está en un grupo
   *[other] { $count } publicadores no están en un grupo
}
people-groups-unassigned-help = Todos los publicadores deberían pertenecer a un grupo de predicación.
people-groups-show-unassigned = Mostrarlos
people-groups-none = Todavía no hay grupos de predicación
people-groups-none-help = Crea los grupos de { $congregation } y luego agrega sus publicadores.
people-groups-search = Buscar por grupo o nombre de un miembro
people-groups-shown = { $total ->
    [one] { $shown } de { $total } grupo
   *[other] { $shown } de { $total } grupos
}
people-groups-none-match = Ningún grupo coincide
people-groups-none-match-help = Prueba con otra búsqueda.
people-group-not-found = Grupo no encontrado
people-group-missing = Este grupo no existe
people-group-missing-help = Puede que se haya eliminado.
people-group-new = Nuevo grupo
people-group-new-subtitle = Un grupo de publicadores con un superintendente y un auxiliar.
people-group-delete-consequence = { $count ->
    [one] { $count } persona quedará sin grupo de predicación, salvo que dirija otro grupo.
   *[other] { $count } personas quedarán sin grupo de predicación, salvo que dirijan otro grupo.
}
people-group-added = Grupo agregado. Ahora agrega sus miembros.
people-group-name-help = Por ejemplo, la zona o el lugar donde se reúne el grupo.
people-group-overseer = Superintendente del grupo
people-group-assistant = Auxiliar del grupo
people-group-leaders-help = Solo hermanos bautizados. Primero aparecen los ancianos y los siervos ministeriales. El superintendente y el auxiliar siempre son miembros del grupo.
people-group-no-members = Todavía no hay miembros.
people-group-remove-member = Quitar del grupo
people-group-member-removed = Quitado del grupo.
people-activity-active-help = Un informe cada mes
people-activity-irregular-help = Algunos meses sin informe
people-activity-inactive-help = Ningún informe en 6 meses
people-activity-period = Informes de predicación de los últimos 6 meses completos.
people-age-years = { $age } años
people-group-all-birthdays = Todos los miembros tienen fecha de nacimiento
people-group-birthdays = { $count ->
    [one] { $count } de { $total } miembros tiene fecha de nacimiento
   *[other] { $count } de { $total } miembros tienen fecha de nacimiento
}
people-group-in-numbers = Miembros en cifras
people-appointed = Nombrados
people-group-pioneers-help = Precursores regulares y especiales, misioneros
people-group-continuous-auxiliary = Precursores auxiliares continuos
people-every-month = Cada mes
people-average-age = Edad media
people-group-after-saving-help = Podrás agregar los miembros del grupo.
people-group-delete-message = Se elimina el grupo. Sus miembros y sus datos se conservan.
people-group-now-in = ahora en { $group }
people-group-leads = dirige { $group }
people-group-candidate-no-group = { $kind } · sin grupo
people-group-add-members = Agregar miembros
people-group-add-members-help = Solo aparecen los publicadores sin grupo. Para cambiar a alguien de grupo, primero quítalo de su grupo.
people-group-add-members-count = { $count ->
    [one] Agregar { $count } miembro
   *[other] Agregar { $count } miembros
}
people-group-members-added = { $count ->
    [one] { $count } miembro agregado.
   *[other] { $count } miembros agregados.
}
people-group-everyone-has-group = Todos los publicadores ya están en un grupo.
people-group-no-candidates-match = Nadie sin grupo coincide con esta búsqueda.

## Privilegios

people-privileges-title = Privilegios
people-privileges-subtitle = { $congregation } · En qué puede participar cada persona
people-privilege = Privilegio
people-no-privileges = Sin privilegios
people-by-person = Por persona
people-by-privilege = Por privilegio
people-privileges-open-person-hint = Para abrir la página de una persona, usa Usuarios › Todos los usuarios.
people-privilege-holders-title = Quién tiene este privilegio
people-privilege-who-may = Quién puede tenerlo: { $rule }. { $holders ->
    [one] { $holders } de { $eligible } lo tiene.
   *[other] { $holders } de { $eligible } lo tienen.
}
people-privilege-nobody-eligible = Aquí nadie puede tener este privilegio
people-privilege-nobody-eligible-help = Cambia los filtros o elige otro privilegio.
people-privilege-hidden = { $count ->
    [one] { $count } persona de la lista no puede tener este privilegio, así que no se muestra.
   *[other] { $count } personas de la lista no pueden tener este privilegio, así que no se muestran.
}
people-privileges-not-shown = { $count ->
    [one] { $count } privilegio no se muestra: el tipo “{ $kind }” no puede tenerlo.
   *[other] { $count } privilegios no se muestran: el tipo “{ $kind }” no puede tenerlos.
}
people-privileges-dialog-title = Privilegios · { $name }
people-privileges-dialog-help = Toca para dar o quitar un privilegio. Los cambios se guardan al instante.
people-privileges-visitors = Los visitantes no tienen privilegios.
people-privileges-none-yet = Todavía sin privilegios.
people-privileges-edit = Editar privilegios

# Quién puede tener un privilegio
people-rule-baptised-male = Hermanos bautizados
people-rule-male = Hermanos, también estudiantes de la Biblia
people-rule-baptised = Publicadores bautizados
people-rule-anyone = Todos menos los visitantes

# Secciones de los privilegios
people-section-both-meetings = Ambas reuniones
people-section-duties = Tareas
people-section-other = Predicación y cuidado

# Los privilegios
people-privilege-mw-chairman-full = Presidente (reunión de entre semana)
people-privilege-we-chairman-full = Presidente (reunión del fin de semana)
people-privilege-aux-chairman = Presidente de la sala auxiliar
people-privilege-treasures = Tesoros de la Biblia
people-privilege-gems = Busquemos perlas escondidas
people-privilege-bible-reading = Lectura de la Biblia
people-privilege-ministry-discussion = Análisis de la predicación
people-privilege-starting = Empiece conversaciones
people-privilege-following-up = Haga revisitas
people-privilege-making-disciples = Haga discípulos
people-privilege-assistant = Ayudante
people-privilege-student-talk = Discurso de estudiante
people-privilege-living = Nuestra vida cristiana
people-privilege-cbs-conductor = Estudio bíblico de la congregación
people-privilege-cbs-reader = Lector del estudio bíblico de la congregación
people-privilege-public-talk-away = Discurso público en otras congregaciones
people-privilege-wt-conductor = Conductor del Estudio de La Atalaya
people-privilege-wt-reader = Lector del Estudio de La Atalaya
people-privilege-interpreter = Intérprete
people-privilege-attendant = Acomodador
people-privilege-zoom = Acomodador de Zoom
people-privilege-entrance = Acomodador de la entrada
people-privilege-stage = Plataforma
people-privilege-audio = Audio
people-privilege-video = Video
people-privilege-microphones = Micrófonos
people-privilege-cleaning = Limpieza
people-privilege-hospitality = Hospitalidad
people-privilege-elderly-care = Cuidado de personas mayores

## Ausencias

people-absences-title = Ausencias
people-absences-subtitle = { $congregation } · Quién está ausente y cuándo. Los programas no asignan a nadie mientras está ausente.
people-absence = Ausencia
people-absence-add = Agregar ausencia
people-absence-who = Quién
people-absence-one-person = Una persona
people-absences-shown = { $total ->
    [one] { $shown } de { $total } ausencia
   *[other] { $shown } de { $total } ausencias
}
people-absences-none = No hay ausencias aquí
people-absences-none-help = Agrega una o cambia los filtros.
people-absence-everyone-tag = Todos
people-absence-event-tag = Evento
people-absence-event-title = Ausencia por un evento
people-absence-event-alert = Cambia con su evento
people-absence-from-event = Viene del evento “{ $title }” ({ $period }). Cambia con el evento: abre Eventos para cambiarlo o eliminarlo.
people-absence-from-hidden-event = Viene de un evento que no puedes ver. Cambia con el evento.
people-open-events = Abrir eventos
people-absence-saved = { $count ->
    [one] Ausencia guardada.
   *[other] Ausencia guardada para { $count } personas.
}
people-absences-deleted = { $count ->
    [one] Ausencia eliminada.
   *[other] { $count } ausencias eliminadas.
}
people-absence-family-title = ¿La familia también estará ausente?
people-absence-family-help = { $name } estará ausente { $period }. Elige los miembros de la familia que también estarán ausentes.
people-absence-only = Solo { $name }
people-absence-save-for = Guardar para { $count } personas
people-absence-dialog-help = Del primer al último día (ambos incluidos), para una persona o toda la congregación.
people-absence-notes-help = Opcional. Solo se muestra aquí, no en la lista.
people-absence-delete-title = ¿Eliminar esta ausencia?
people-absence-delete-family-help = Estos miembros de la familia tienen la misma ausencia. Elige de quién eliminarla también.
people-absence-delete-message = Los programas podrán volver a asignarles esos días.

## Eventos

people-events-title = Eventos
people-events-subtitle = { $congregation } · Asambleas, la Conmemoración, la visita del superintendente de circuito y más
people-event = Evento
people-event-add = Agregar evento
people-view-list = Lista
people-view-calendar = Calendario
people-event-for = Para
people-events-search = Buscar eventos
people-events-shown = { $total ->
    [one] { $shown } de { $total } evento
   *[other] { $shown } de { $total } eventos
}
people-events-none = Todavía no hay eventos
people-events-none-match = Ningún evento coincide
people-events-none-help = Agrega un evento o cambia los filtros.
people-event-away-tag = Ausentes de las reuniones
people-events-none-in-month = No hay eventos en este mes.
people-event-absence-help-everyone = Toda la congregación está ausente de sus propias reuniones esos días (por ejemplo, en una asamblea). Se muestra en Usuarios › Ausencias.
people-event-absence-help-people = Las personas elegidas están ausentes de las reuniones esos días. Se muestra en Usuarios › Ausencias.
people-event-private-help = Solo estas personas y los administradores ven este evento. { $count ->
    [one] { $count } elegida.
   *[other] { $count } elegidas.
}
people-event-saved = Evento guardado.
people-event-added = Evento agregado.
people-event-dialog-help = Elige un tipo para rellenar el título y los días habituales, y luego cambia lo que necesites.
people-event-title-placeholder = Por ejemplo: Día de limpieza del Salón del Reino
people-event-absence-everyone = Crear una ausencia para toda la congregación
people-event-absence-people = Crear una ausencia para las personas elegidas
people-event-delete-title = ¿Eliminar este evento?
people-event-delete-with-absences = Se eliminan el evento y las ausencias que creó.
people-event-delete-message = Se elimina el evento.
people-event-deleted = Evento eliminado.

# Tipos de evento; también el título con el que empieza un evento nuevo.
people-event-kind-regional-convention = Asamblea regional
people-event-kind-circuit-assembly = Asamblea de circuito
people-event-kind-memorial = Conmemoración
people-event-kind-co-visit = Visita del superintendente de circuito
people-event-kind-custom = Otro evento
people-privilege-maintenance = Mantenimiento
people-limit-reached = Una congregación guarda como máximo { $max } personas, también las que se mudaron. Borra primero a alguien que se mudó.
people-error-absence-not-yours = Solo puedes cambiar las ausencias que añadiste tú.
people-my-absences = Mis ausencias
people-my-absences-subtitle = Cuándo estás fuera, para que nadie te asigne nada esos días
people-my-absences-none = Sin ausencias
people-my-absences-none-help = Añade los días que estarás fuera (vacaciones, un viaje, una estancia en el hospital). Así no te asignarán nada esos días.
people-my-absences-others-help = Las ausencias que la congregación añadió por ti solo se cambian en la página Ausencias.
people-my-absence-dialog-help = Los días que estás fuera, ambos incluidos. Los ven quienes organizan; las notas solo ellos.
people-absence-by-congregation = Añadida por la congregación
people-absence-own-tag = Añadida por la persona
people-absence-own-title = { $name } añadió esta ausencia
people-absence-own-help = La añadió en Mis ausencias, y solo esa persona puede cambiarla allí.
people-absence-witnessing-only = Solo predicación pública y reuniones para la predicación
people-absence-witnessing-only-help = Sigue recibiendo asignaciones en las reuniones y otras tareas. Solo los turnos de predicación pública y las reuniones para la predicación lo dejan fuera.
people-absence-witnessing-tag = Solo predicación
