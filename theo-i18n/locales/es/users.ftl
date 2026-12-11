# users: español neutro (tú; sin "vosotros" ni regionalismos).

## Todos los usuarios: lista, filtros y exportación

users-all-users = Todos los usuarios
users-all-users-subtitle = { $congregation } · Publicadores, estudiantes de la Biblia y visitantes
users-count = { $total ->
    [one] { $shown } de { $total } usuario
   *[other] { $shown } de { $total } usuarios
}
users-people-of-total = { $total ->
    [one] { $shown } de { $total } persona
   *[other] { $shown } de { $total } personas
}
users-you = Tú
users-add-user = Añadir usuario
users-empty-title = Todavía no hay usuarios
users-empty-description = Añade los publicadores, estudiantes de la Biblia y visitantes de { $congregation }.
users-no-match = Ningún usuario coincide
users-card-moved = Se mudó el { $moved } · se elimina el { $removed }
users-facet-current = Actuales
users-facet-not-anointed = No ungido
users-facet-consent = Consentimiento
users-facet-consent-yes = Con consentimiento
users-facet-consent-no = Sin consentimiento
users-facet-emergency = Contacto de emergencia
users-facet-emergency-yes = Con contactos de emergencia
users-facet-emergency-no = Sin contacto de emergencia
users-facet-no-labels = Sin etiquetas
users-describe-search = Búsqueda: "{ $query }"
users-describe-filter = { $filter }: { $values }
users-describe-or = {" "}o{" "}
users-list-and = {" "}y{" "}
users-export-note = Los archivos exportados no están cifrados. Guárdalos en un lugar seguro y bórralos cuando ya no los necesites.
users-export-pdf-help = Para imprimir o compartir
users-export-docx-help = Para editar antes de imprimir
users-export-csv-help = Todos los campos, para hojas de cálculo
users-export-nothing = No hay nada que exportar. Cambia primero los filtros.
users-export-subtitle = { $count ->
    [one] { $filters } · { $count } usuario · { $date }
   *[other] { $filters } · { $count } usuarios · { $date }
}

## Se mudaron

users-moved-away-subtitle = Se guardan 1 año después de mudarse y luego se eliminan definitivamente.
users-moved-away-empty-title = Nadie se ha mudado
users-moved-away-empty-description = Cuando alguien se muda a otra congregación, abre su página y elige Se mudó. Se queda aquí durante 1 año.

## Página de la persona

users-not-found-title = Usuario no encontrado
users-not-found-heading = Este usuario no existe
users-not-found-description = Puede que se haya eliminado.
users-new-title = Nuevo usuario
users-new-subtitle = Añade un publicador, estudiante de la Biblia o visitante.
users-added = Usuario añadido.
users-check-fields = Revisa los campos marcados en rojo.
users-autosave = Los cambios se guardan automáticamente.
users-card-personal = Datos personales
users-card-contact = Contacto
users-card-data-protection = Protección de datos y notas
users-choose = Elige…
users-birthday = Fecha de nacimiento
users-age-years = Edad: { $years } años
users-baptised-years = Bautizado: { $years } años
users-baptism-date = Fecha de bautismo
users-pioneer-number = Número de precursor
users-address-line-1 = Dirección, línea 1
users-address-line-2 = Dirección, línea 2
users-postal-code = Código postal
users-city = Ciudad
users-consent-date = Fecha de consentimiento
users-consent-date-field = Fecha del consentimiento personal
users-consent-date-help = La fecha en que esta persona aceptó que la congregación guarde sus datos.
users-notes-help = Solo lo que la congregación necesita. Como máximo 2.000 caracteres.
users-type-since = Tipo desde
users-type-since-help = Los informes anteriores a este mes siguen el tipo anterior: { $previous }.
users-group-help-leads = También es { $roles }, y por eso miembro de ese grupo.
users-lead-overseer-of = superintendente de { $group }
users-lead-assistant-of = auxiliar de { $group }
users-group-only-publishers = Solo los publicadores pueden estar en un grupo de predicación.
users-infirm-help = No puede salir a predicar como de costumbre, por ejemplo por la edad o una enfermedad. Su meta de horas se considera cumplida.
users-cleanup-title-existing = Aún no se ha guardado: este cambio también
users-cleanup-title-new = Al guardar
users-not-saved-title = No se ha guardado
users-not-saved-text = Corrige los campos marcados en rojo para guardar los cambios.
users-this-is-you = Eres tú
users-this-is-you-text = Tu cuenta está vinculada a esta persona: tus asignaciones e informes son los de esta persona.
users-after-saving = Después de guardar
users-after-saving-cloud = Puedes añadir etiquetas, relaciones familiares y contactos de emergencia, e invitar a esta persona para que use la aplicación.
users-after-saving-local = Puedes añadir etiquetas, relaciones familiares y contactos de emergencia.
users-moved-banner-title = Se mudó el { $date }
users-moved-banner-text = Theo Manager elimina definitivamente a esta persona y su historial el { $date }. Hasta entonces puedes seguir editándola o hacer que vuelva.
users-moved-back = { $name } vuelve a ser un usuario actual. Elige su grupo de predicación.

## Mudarse

users-move-title = { $name } se mudó
users-move-description = Sale de los usuarios actuales y se guarda 1 año; luego se elimina definitivamente con su historial.
users-move-date = Fecha de la mudanza
users-move-date-error = Escribe una fecha que no esté en el futuro.
users-move-invite-error = No se pudo cancelar la invitación, así que no cambió nada: { $error }
users-moved-away-done = Marcado como mudado.
users-move-family = La familia también se mudó
users-move-family-help = { $names } también se mudan y siguen siendo una familia.
users-move-consequences-title = Esto también cambia

## Eliminar

users-delete-self-title = No puedes eliminarte
users-delete-self-local = Esta es una congregación Local: eres su único usuario, así que no puedes eliminarte de ella.
users-delete-self-only-admin = Eres el único administrador. Haz primero administrador a otra persona (Usuarios › Permisos) y luego podrás irte.
users-delete-self-confirm-title = ¿Eliminarte de { $congregation }?
users-delete-self-message = Pierdes el acceso a { $congregation }: se quita de tus congregaciones. Un administrador puede volver a invitarte.
users-left-congregation = Has salido de la congregación.
users-remove-account-first = Quita primero la cuenta
users-delete-title = ¿Eliminar a { $name }?
users-delete-message = Desaparece de las listas, los filtros y las exportaciones. Las asignaciones e informes pasados conservan su nombre. Una invitación abierta deja de funcionar.
users-delete-invite-error = No se pudo cancelar la invitación, así que no se eliminó nada: { $error }
users-deleted = Se eliminó a { $name }.

## Cuenta e invitación

users-account = Cuenta
users-account-none = Sin cuenta. Invítalo para que vea sus asignaciones, añada ausencias y envíe sus informes.
users-remove-account = Quitar la cuenta
users-remove-account-title = ¿Quitar la cuenta de { $name }?
users-remove-account-description = Ya no podrá abrir esta congregación. Su persona sigue en Todos los usuarios.
users-account-removed-full = Cuenta quitada. Di en persona la nueva contraseña de la congregación a los demás miembros con acceso completo.
users-account-removed = Cuenta quitada. Sus claves se reemplazaron.
users-remove-account-keys = El servidor lo rechaza de inmediato. Las claves que tenía se reemplazan: los datos nuevos usan claves nuevas que solo reciben los miembros que quedan. Lo que ya está en sus dispositivos no se puede recuperar.
users-checking-access = Comprobando su acceso…
users-full-access-title = Tiene acceso completo
users-full-access-text = Conoce la contraseña de la congregación, así que también se reemplaza. Anota ahora la nueva y dila en persona a los demás miembros con acceso completo; ellos siguen abriendo la congregación con la contraseña de su cuenta.
users-new-congregation-password = Nueva contraseña de la congregación
users-invite-title = Invitar a { $name }
users-invite-description = Recibe su propia cuenta, vinculada a esta persona.
users-link-copied = Enlace copiado.
users-link-copy-failed = No se pudo copiar el enlace. Selecciónalo y cópialo.
users-create-invitation = Crear invitación
users-invitation-created = Invitación creada. Envía el enlace en privado.
users-invite-send-title = Envía este enlace a { $name } en privado
users-invite-send-text = En persona o en un mensaje privado. Solo se muestra ahora: cópialo antes de cerrar esta ventana. Funciona una vez y caduca a los 48 horas.
users-invite-preset = Lo que puede hacer
users-invite-preset-help = Un punto de partida: puedes cambiar sus permisos cuando se una, en Usuarios › Permisos.
users-invite-admin-option = Administrador: acceso completo
users-invite-admin-warning = Acceso completo: después de unirse, también escribe la contraseña de la congregación. Dísela en persona, nunca en el enlace ni en un mensaje.
users-invite-member-note = Abre la congregación con la contraseña de su propia cuenta; nunca necesita la contraseña de la congregación. El enlace solo le da las claves de lo que puede leer.
users-invite-link-note = El enlace funciona una vez y caduca a los 48 horas. Nunca contiene la contraseña de la congregación.
users-invite-cancelled = Se canceló la invitación. Su enlace ya no funciona.
users-invite-expired = Invitación caducada
users-invite-expired-text = El enlace caducó el { $date } sin usarse. Cancélalo y crea uno nuevo.
users-cancel-invite = Cancelar la invitación
users-invited = Invitado
users-invite-waiting-until = Esperando a que se una; el enlace funciona hasta el { $date }. Se mostró una vez, al crearlo. ¿Se perdió? Cancela la invitación y crea una nueva.
users-invite-waiting = Esperando a que se una. El enlace se mostró una vez, al crearlo; funciona una vez y caduca a los 48 horas. ¿Se perdió? Cancela la invitación y crea una nueva.
users-invite-send-sample = Envía este enlace en privado, por ejemplo en persona o en un mensaje privado. Funciona una vez y caduca a los 48 horas.
users-linked = Vinculada
users-linked-text = Inicia sesión como @{ $username }. Permisos: { $permissions }.
users-edit-permissions = Editar permisos

## Familia

users-family-member = Miembro de la familia
users-choose-person = Elige una persona…
users-relative-error = Elige una persona y un parentesco.
users-relative-added = Familiar añadido.
users-family-is-head = Cabeza de familia.
users-family-of = Familia de { $head }.
users-family-head-changed = Cabeza de familia cambiado.
users-leave-family = Salir de la familia
users-left-family-new-head = Salió de la familia. { $name } es ahora el cabeza de familia.
users-left-family = Salió de la familia.
users-no-family = No está en una familia. Añade un familiar para crear una.
users-relative = Familiar
users-relative-kind = Este familiar es su
users-add-relative = Añadir familiar
users-relation-father = Padre
users-relation-mother = Madre
users-relation-spouse = Cónyuge
users-relation-son = Hijo
users-relation-daughter = Hija
users-relation-brother = Hermano
users-relation-sister = Hermana
users-relation-other = Otro familiar
users-relation-error-same-person = Elige otra persona.
users-relation-error-gender = { $kind ->
    [father] { $name } no puede ser el padre (revisa el sexo).
    [mother] { $name } no puede ser la madre (revisa el sexo).
    [son] { $name } no puede ser el hijo (revisa el sexo).
    [daughter] { $name } no puede ser la hija (revisa el sexo).
    [brother] { $name } no puede ser el hermano (revisa el sexo).
    [sister] { $name } no puede ser la hermana (revisa el sexo).
   *[other] { $name } no puede tener este parentesco (revisa el sexo).
}
users-relation-error-exists = Estas dos personas ya tienen un parentesco.
users-relation-error-one-spouse = Una persona solo puede tener un cónyuge.
users-relation-error-other-family = { $name } ya está en la familia de { $head }. Sácalo primero de esa familia.

## Contactos de emergencia

users-emergency-contacts = Contactos de emergencia
users-emergency-contact = Contacto de emergencia
users-no-emergency-contact = Todavía no hay contactos de emergencia.
users-add-emergency-contact = Añadir contacto de emergencia
users-emergency-contact-saved = Contacto de emergencia guardado.
users-emergency-contact-deleted = Contacto de emergencia eliminado.
users-emergency-contact-description = Alguien a quien llamar cuando no se puede localizar a esta persona o necesita ayuda.
users-contact-someone-else = Otra persona (escríbela abajo)
users-contact-from-family = De la familia
users-contact-from-family-help = Rellena sus datos. La mayoría de los contactos de emergencia no son de la congregación: en ese caso, escríbelos abajo.
users-contact-notes-help = Por ejemplo, qué parentesco tienen.
users-contact-delete-title = ¿Eliminar este contacto de emergencia?
users-contact-delete-message = El contacto se quita de esta persona.
users-contact-error-name = Escribe el nombre y los apellidos.

## Etiquetas

users-labels-none-congregation = La congregación todavía no tiene etiquetas.
users-labels-description = Etiquetas de la congregación. Ponlas a las personas y filtra por ellas en Todos los usuarios.
users-labels-none = Todavía no hay etiquetas.
users-labels-count = { $count ->
    [one] { $count } etiqueta.
   *[other] { $count } etiquetas.
}
users-label-saved = Etiqueta guardada.
users-label-added = Etiqueta añadida.
users-label-deleted = Etiqueta eliminada.
users-label-preview = Vista previa
users-label-change = Cambiar etiqueta
users-label-new = Nueva etiqueta
users-label-placeholder = Por ejemplo: Necesita transporte
users-colour = Color
users-label-save = Guardar etiqueta
users-label-add = Añadir etiqueta
users-label-delete-title = ¿Eliminar esta etiqueta?
users-label-delete-message = La etiqueta se quita de todos los que la tienen.
users-label-error-name-missing = Escribe un nombre para la etiqueta.
users-label-error-name-taken = Ya hay una etiqueta con este nombre.
users-color-gray = Gris
users-color-blue = Azul
users-color-green = Verde
users-color-yellow = Amarillo
users-color-red = Rojo

## Comprobaciones y lo que un cambio también hace

users-unknown-person = Persona desconocida
users-error-unknown-person = Persona desconocida.
users-error-type-since-missing = Elige el mes en que empezó el tipo.
users-error-type-since-future = El tipo no puede empezar en un mes futuro.
users-error-first-name = Escribe el nombre.
users-error-last-name = Escribe los apellidos.
users-error-gender = Elige el sexo.
users-error-email = Escribe un correo electrónico como nombre@example.org.
users-error-birthday-invalid = Escribe la fecha de nacimiento como fecha.
users-error-birthday-future = La fecha de nacimiento no puede estar en el futuro.
users-error-baptism-date-invalid = Escribe la fecha de bautismo como fecha.
users-error-baptism-date-future = La fecha de bautismo no puede estar en el futuro.
users-error-consent-date-invalid = Escribe la fecha de consentimiento como fecha.
users-error-consent-date-future = La fecha de consentimiento no puede estar en el futuro.
users-error-baptism-before-birthday = La fecha de bautismo debe ser posterior a la de nacimiento.
users-error-notes-too-long = Las notas pueden tener como máximo { $max } caracteres.
users-cleanup-pioneer-number = Se quitará el número de precursor.
users-cleanup-baptism-date = Se quitará la fecha de bautismo.
users-cleanup-appointment = Se quitará el nombramiento (solo para hermanos bautizados).
users-cleanup-infirm = Se desactivará "Enfermo o de edad avanzada" (solo para precursores regulares y especiales y misioneros).
users-cleanup-anointed = Se desactivará "Ungido" (solo para personas bautizadas).
users-cleanup-group = Saldrá de su grupo de predicación (solo para publicadores).
users-cleanup-stop-leading = Dejará de ser { $role } (solo para hermanos bautizados).
users-cleanup-privileges = { $count ->
    [one] Se quitará { $count } privilegio: { $names }.
   *[other] Se quitarán { $count } privilegios: { $names }.
}
users-consequence-new-head = { $name } pasa a ser el cabeza de familia.
users-consequence-family-removed = Su familia solo tiene otro miembro, así que la familia se elimina.
users-consequence-no-overseer = { $group } ya no tiene superintendente de grupo.
users-consequence-no-assistant = { $group } ya no tiene auxiliar de grupo.
users-consequence-leaves-group = { $name } sale del grupo { $group }.
users-consequence-access-ends = Su acceso a esta congregación en la aplicación termina y se cancelan las invitaciones abiertas.

## Grupos de predicación (comprobaciones)

users-group-error-name-missing = Escribe un nombre para el grupo.
users-group-error-name-taken = Otro grupo ya tiene este nombre.
users-group-error-same-leader = El auxiliar debe ser otra persona que el superintendente.
users-group-error-overseer-not-brother = Solo un hermano bautizado puede ser el superintendente.
users-group-error-assistant-not-brother = Solo un hermano bautizado puede ser el auxiliar.
users-group-warning-no-overseer = Este grupo aún no tiene superintendente.
users-group-warning-no-assistant = Este grupo aún no tiene auxiliar.
users-group-warning-not-appointed = { $name } no es anciano ni siervo ministerial. Se recomiendan primero.
users-group-warning-stays-member = { $name } es miembro de { $group } y sigue siéndolo.
users-group-warning-also-leads = { $name } también dirige { $group }.
users-leaders-other-brothers = Otros hermanos bautizados

# An administrator views the app as someone else (to check permissions).
users-viewing-as-title = Viendo como { $name }
users-viewing-as = Ves la aplicación con sus permisos y asignaciones. Los cambios que hagas se guardan como siempre.

# Users › Elderly care (M-14).
users-care-kind-transport = Transporte
users-care-kind-visit = Visita de ánimo
users-care-kind-error-name = Ponle un nombre al tipo de ayuda.
users-care-kind-error-taken = Ya hay un tipo de ayuda con este nombre.
users-care-kind-error-used = Hay tareas con este tipo de ayuda: cámbialas o elimínalas primero.
users-care-error-kind = Elige un tipo de ayuda.
users-care-error-person = Elige a quién se ayuda.
users-care-error-taken = Esta persona ya tiene una tarea de este tipo: ábrela.
users-care-error-date = Elige el día.
users-care-error-future = Registra visitas y viajes que ya se hicieron, no futuros.
users-care-error-task = Esta tarea ya no existe.
users-care-subtitle = Transporte a las reuniones, visitas de ánimo y otra ayuda para personas mayores o enfermas.
users-care-kind = Tipo de ayuda
users-care-kinds = Tipos de ayuda
users-care-kinds-description = Transporte y Visita de ánimo vienen con la aplicación; añade la otra ayuda que organiza tu congregación.
users-care-add = Añadir ayuda
users-care-search = Buscar por persona, ayudante o nota
users-care-count = { $shown } de { $total } tareas
users-care-empty-title = Aún no hay ayuda planificada
users-care-no-match = Ninguna tarea coincide
users-care-empty-description = Planifica quién lleva a una persona mayor a las reuniones o quién visita a alguien enfermo.
users-care-no-helper = Sin ayudante
users-care-last = Última: { $date }
users-care-helpers-list = Ayuda: { $names }
users-care-dialog-title = Ayuda
users-care-dialog-description = Un tipo de ayuda para una persona: qué días y quién puede ayudar.
users-care-person = A quién se ayuda
users-care-person-help = Alguien de la congregación.
users-care-notes = Notas
users-care-notes-help = Solo detalles prácticos (dirección, qué llevar). No anotes datos de salud.
users-care-helpers = Solo estas personas ayudan a esta persona
users-care-history = Visitas y viajes
users-care-history-empty = Aún no hay ninguno registrado.
users-care-visit-date = Día
users-care-visit-by = Por
users-care-visit-by-nobody = Sin indicar
users-care-visit-note = Nota
users-care-visit-add = Registrar
users-care-visit-saved = Registrado.
users-care-saved = Guardado.
users-care-deleted = Eliminado.
users-care-delete-title = ¿Eliminar esta ayuda?
users-care-delete-message = También se eliminan sus visitas y viajes.
users-care-kind-built-in = Viene con la aplicación
users-care-tasks-count = { $count } tareas
users-care-kind-new = Nuevo tipo de ayuda
users-care-kind-edit = Añadir o cambiar
users-care-kind-name-help = Vacío: su propio nombre, en el idioma en uso.
users-care-kind-placeholder = Por ejemplo: Compras
users-care-kind-saved = Guardado.
users-care-kind-delete-title = ¿Eliminar «{ $name }»?
users-care-kind-delete-message = Solo es posible si ninguna tarea lo usa.
users-care-helpers-none-for-kind = Nadie da aún este tipo de ayuda: elige las personas aquí o en Tipos de ayuda.
users-care-helpers-from-kind = Ninguna elegida: los turnos se llenan con todos los que dan esta ayuda ({ $names }).
users-care-days = Días
users-care-days-help = Los días de cada semana en que se necesita la ayuda. Completar el mes crea un turno para cada uno.
users-care-time-help = Por ejemplo, cuando sale el coche. Opcional.
users-care-per-turn = Ayudantes cada vez
users-care-kind-helpers = Quién puede dar esta ayuda
users-care-kind-helpers-help = { $count ->
    [one] 1 persona elegida. Los turnos se llenan con ellas, por turnos.
   *[other] { $count } personas elegidas. Los turnos se llenan con ellas, por turnos.
}
users-care-kind-helpers-count = { $count ->
    [one] 1 ayudante
   *[other] { $count } ayudantes
}
users-care-tab-help = Ayuda
users-care-tab-turns = Turnos
users-care-turn-add = Añadir turno
users-care-turns-no-days = Ninguna ayuda tiene días aún. Abre una ayuda y elige sus días primero.
users-care-turns-filled-none = Ningún turno nuevo: cada día ya tiene uno.
users-care-turns-added = { $count ->
    [one] 1 turno añadido.
   *[other] { $count } turnos añadidos.
}
users-care-turns-helpers-given = { $count ->
    [one] 1 ayudante asignado.
   *[other] { $count } ayudantes asignados.
}
users-care-turns-left = { $count ->
    [one] 1 puesto sin nadie: todos están ausentes o ya ayudan ese día.
   *[other] { $count } puestos sin nadie: todos están ausentes o ya ayudan ese día.
}
users-care-turns-unassigned = Se quitaron los ayudantes del mes.
users-care-turns-fill-assign-help = Un turno para cada día de cada ayuda, luego ayudantes por turnos.
users-care-turns-fill-help = Un turno para cada día de cada ayuda, sin ayudantes.
users-care-turns-assign = Asignar ayudantes
users-care-turns-assign-help = Los turnos sin suficientes ayudantes los reciben. Los elegidos se mantienen.
users-care-turns-unassign = Quitar ayudantes
users-care-turns-unassign-help = Todos los turnos del mes pierden sus ayudantes. Los turnos se mantienen.
users-care-turns-clear-help = Borra todos los turnos del mes.
users-care-turns-send-message = Los ayudantes ven sus turnos en Mis asignaciones y reciben un aviso de lo que cambió.
users-care-turns-clear-message = Se borran todos los turnos del mes. Los ya enviados siguen visibles hasta que envíes otra vez.
users-care-turns-empty-planner = Elige los días de cada ayuda y usa Completar el mes.
users-care-turns-without = { $count ->
    [one] 1 turno aún necesita un ayudante.
   *[other] { $count } turnos aún necesitan un ayudante.
}
users-care-turns-calendar-empty = No hay turnos este mes.
users-care-turn-no-helper = Sin ayudante
users-care-turn-title = Turno
users-care-turn-description = { $count ->
    [one] Una persona ayuda cada vez.
   *[other] { $count } personas ayudan cada vez.
}
users-care-turn-task = Ayuda
users-care-turn-helpers = Quién ayuda
users-care-turn-helpers-help = { $chosen } de { $wanted } elegidos. Primero las personas que pueden dar esta ayuda.
users-care-turn-no-tasks = Añade una ayuda primero.
users-care-turn-saved = Turno guardado.
users-care-turn-deleted = Turno borrado.
users-care-turn-delete-title = ¿Borrar este turno?
users-care-turn-delete-message = Si se envió, los ayudantes lo siguen viendo hasta que envíes otra vez.
users-care-turn-removed-help = Borrado, pero los ayudantes lo siguen viendo hasta que envíes otra vez.
users-care-turn-changed-help = Cambiado: los ayudantes ven la última versión enviada hasta que envíes otra vez.
users-care-fit-busy = Ya ayuda ese día
users-care-fit-not-listed = No está entre quienes dan esta ayuda
users-reset-password-link = Enviar enlace para cambiar la contraseña
users-reset-password-help = ¿Olvidó su contraseña? Un enlace le permite elegir una nueva y conservar su nombre de usuario. Funciona una vez, durante 24 horas.
users-reset-link-ready = Enlace de contraseña listo
users-reset-link-text = Envíaselo solo a esa persona (quien lo tenga puede poner la contraseña). Su acceso vuelve solo cuando haya entrado con la nueva contraseña mientras tu app esté abierta.
users-care-export-title = Exportar los turnos
users-care-export-turns-help = Cada turno de los meses elegidos, con quién ayuda.
users-care-export-csv = Una línea por ayuda, para hojas de cálculo
users-care-export-empty = No hay ayuda que exportar.
users-care-export-helpers = Ayudantes
users-care-export-last = Última visita o viaje
users-care-stat-turns = Turnos
users-care-stat-sent = turnos enviados
users-care-stat-short = Sin ayudantes suficientes
users-care-stat-short-help = de los turnos enviados
users-care-stat-helped = Ayudaron
users-care-stat-visits = Visitas y viajes
users-care-stat-recorded = anotados en la ayuda
users-care-stat-per-helper = Turnos por ayudante
users-care-stat-per-kind = Turnos por tipo de ayuda
users-care-stat-per-person = Turnos por persona ayudada
users-care-stat-nobody = Nadie da ayuda todavía: elige los ayudantes en Tipos de ayuda.
users-care-stat-none = No se enviaron turnos en este periodo.
users-care-turns-count = { $count ->
    [one] 1 turno
   *[other] { $count } turnos
}
users-alias = Alias
users-alias-help = Se muestra en la aplicación en lugar del nombre, por ejemplo «Mike Brown». Los informes también lo usan salvo que la congregación lo desactive (Formato predeterminado).
