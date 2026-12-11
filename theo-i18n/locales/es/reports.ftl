# reports: español neutro (tú; sin "vosotros" ni regionalismos).
# Informes de predicación, metas, Mi predicación, widgets de inicio, Mis asignaciones.

## Report status and kind
reports-status-received = Recibido
reports-status-not-yet = Aún no llega
reports-status-missing = Falta
reports-status-late = Atrasado
reports-filter-status = Estado del informe
reports-kind-auxiliary-month = Precursor auxiliar este mes
reports-kind-pioneer = Precursor

## Validation (report form)
reports-error-enter-hours = Escribe las horas.
reports-error-whole-hours = Escribe horas enteras, por ejemplo { $example }.
reports-error-month-max-hours = Un mes tiene como máximo { $max } horas.
reports-error-choose-took-part = Indica si participó en la predicación.
reports-error-credit-max = Las horas de crédito son como máximo { $max } al mes.
reports-error-enter-studies = Escribe el número de cursos bíblicos (0 si no hay).
reports-error-whole-number = Escribe un número entero.
reports-error-notes-too-long = Las notas pueden tener como máximo { $max } caracteres.
reports-error-unknown-person = Persona desconocida.
reports-error-future-month = Los informes son solo de meses pasados.
reports-error-too-old = Los informes solo se pueden registrar o cambiar de los últimos { $years } años.

## Durations
reports-duration-h-min = { $hours } h { $minutes } min

## Counts and short texts
reports-studies-count = { $count ->
    [one] { $count } curso
   *[other] { $count } cursos
}
reports-bible-studies-count = { $count ->
    [one] { $count } curso bíblico
   *[other] { $count } cursos bíblicos
}
reports-publishers-count = { $count ->
    [one] { $count } publicador
   *[other] { $count } publicadores
}
reports-publishers-shown = { $total ->
    [one] { $shown } de { $total } publicador
   *[other] { $shown } de { $total } publicadores
}
reports-missing-count = Faltan { $count }
reports-late-count = { $count } atrasados
reports-all-in = Todos recibidos
reports-took-part = Participó
reports-did-not-take-part = No participó
reports-took-part-in-ministry = Participó en la predicación
reports-credit = Crédito
reports-credit-hours = Horas de crédito
reports-hours-of-goal = { $hours } de { $goal } h
reports-hours-slash-goal = { $hours } / { $goal } h
reports-service-year-label = Año de servicio { $year }
reports-auxiliary-pioneers = Precursores auxiliares
reports-regular-pioneers = Precursores regulares
reports-special-pioneers = Precursores especiales
reports-missionaries = Misioneros

## Report summaries
reports-summary-hours-credit = { $total } h ({ $hours } + { $credit } de crédito) · { $studies }
reports-summary-hours = { $hours } h · { $studies }
reports-summary-took-part = Participó · { $studies }
reports-summary-did-not-take-part = No participó · { $studies }
reports-report-text-hours = { $hours } h, { $studies }
reports-report-text-hours-credit = { $hours } h + { $credit } de crédito, { $studies }
reports-report-text-took-part = Participó, { $studies }

## Goals
reports-goal-infirm = Enfermo o de edad avanzada: sin meta de horas, se cuenta como cumplida
reports-goal-on-track-expected = Al día · { $expected } h esperadas hasta ahora
reports-goal-behind-expected = { $behind } h por debajo · { $expected } h esperadas hasta ahora
reports-goal-months-met = { $months ->
    [one] Meta cumplida en { $met } de { $months } mes
   *[other] Meta cumplida en { $met } de { $months } meses
}
reports-on-track = Al día
reports-hours-behind = { $hours } h por debajo
reports-goal-reached = Cumplida
reports-hours-to-go = Faltan { $hours } h
reports-goal-to-go-days-left = { $days ->
    [one] Faltan { $hours } h · queda { $days } día
   *[other] Faltan { $hours } h · quedan { $days } días
}
reports-goal-short = Faltaron { $hours } h

## Reports page
reports-subtitle = { $congregation } · Informes, estadísticas y metas
reports-tab-statistics = Estadísticas
reports-tab-goals = Metas
reports-month-intro-current = Los publicadores informan ahora { $month }. Los informes deben llegar antes del día { $warn }; después del día { $late } están atrasados.
reports-month-intro-past = Informes de { $month }.
reports-export-csv-description = Todos los campos, para hojas de cálculo
reports-export-title = { $congregation } · Informes de predicación · { $month }
reports-column-kind = Clase
reports-stat-hours-pioneers = Horas (precursores)
reports-no-publishers-match = Ningún publicador coincide

## Statistics
reports-no-reports-in-year = Aún no hay informes en este año de servicio
reports-stat-took-part-average = Participaron (promedio mensual)
reports-stat-received-average = Informes recibidos (promedio)
reports-stat-pioneer-hours-total = Horas de precursores (total)
reports-stat-studies-average = Cursos bíblicos (promedio mensual)
reports-chart-took-part = Publicadores que participaron, por mes
reports-averages-per-publisher = Promedios por publicador
reports-hours-per-pioneer = Horas por precursor al mes
reports-pioneers-count = { $count ->
    [one] { $count } precursor regular o especial o misionero
   *[other] { $count } precursores regulares o especiales y misioneros
}
reports-studies-per-publisher = Cursos bíblicos por publicador al mes
reports-share-took-part = Proporción que participó
reports-average-of-months = Promedio de los meses
reports-group-stats = { $tookpart } de { $members } participan al mes · { $studies } cursos bíblicos al mes · { $hours } h de precursores
reports-received-percent = { $percent } % recibido

## Goals tab and goal settings
reports-continuous-aux-in-month = Precursores auxiliares continuos · { $month }
reports-aux-in-month = Precursores auxiliares · { $month }
reports-goal-settings = Ajustes de metas
reports-no-goals = Nadie tiene una meta en este año de servicio
reports-aux-pioneers-in = Precursores auxiliares en
reports-aux-pioneers-in-help = Los precursores auxiliares tienen una meta cada mes: { $full } horas, o { $short } en los meses elegidos en Ajustes de metas.
reports-no-aux-in-month = No hay precursores auxiliares en este mes.
reports-goal-settings-title = Ajustes de metas · { $year }
reports-goal-settings-description = Cada mes tiene una meta de { $full } horas para los precursores auxiliares. Elige { $short } horas para meses como la campaña de la Conmemoración, la campaña de la asamblea regional o la visita del superintendente de circuito.
reports-goal-pioneers-title = Precursores regulares y especiales, misioneros
reports-per-service-year = Por año de servicio
reports-per-month-as-set = Por mes, según lo elegido arriba
reports-full-or-short-hours = { $full } o { $short } h
reports-credit-hours-note = Solo precursores; cuentan para la meta
reports-credit-max-per-month = máx. { $max } h / mes

## Report form
reports-form-description-pioneer = { $publisher } · meta de { $goal } h por año de servicio
reports-form-description-goal = { $kind } · meta de { $goal } h este mes
reports-report-saved = Informe guardado.
reports-aux-goal-in-month = Meta de { $goal } h en { $month }.
reports-credit-help = Como máximo { $max }. Cuentan para la meta.
reports-total-goal-reached = Total { $total } h · meta de { $goal } h cumplida
reports-total-to-goal = Total { $total } h · faltan { $left } h para la meta de { $goal } h
reports-total = Total: { $total } h
reports-notes-help = Lo que haya que saber de este mes.

## Person page card
reports-no-reports-yet = Aún sin informes
reports-show-last-six = Ver los últimos 6 meses
reports-show-all-months = { $count ->
    [one] Ver { $count } mes
   *[other] Ver los { $count } meses
}
reports-aux-pioneer-short = Prec. auxiliar
reports-status-tap-to-enter = { $status } · toca para registrar
reports-no-aux-planned = No hay precursorado auxiliar previsto.
reports-aux-planned = Precursor auxiliar en { $months }.
reports-auxiliary-pioneering = Precursorado auxiliar
reports-all-reports = Todos los informes
reports-aux-plan-title = Precursorado auxiliar · { $name }
reports-aux-plan-description = Elige los meses, con anticipación o cuando el mes ya empezó. Se muestra la meta de cada mes.
reports-aux-plan-chip = { $month } · { $goal } h

## Home widget values
reports-widget-reports-for = Informes de { $month }
reports-irregular-or-inactive = { $count } irregulares o inactivos

## My ministry
reports-not-linked-title = Tu cuenta no está vinculada a una persona
reports-not-linked-description = Pide a un administrador que vincule tu cuenta con tu persona en Usuarios.
reports-only-publishers-title = Solo los publicadores informan
reports-only-publishers-description = Los estudiantes de la Biblia y los visitantes no entregan informe de predicación.
reports-day-credit = +{ $time } de crédito
reports-changed-since-sent = Cambió desde que lo enviaste
reports-changed-since-sent-body = Tu registro de { $month } ya no coincide con el informe. Envíalo otra vez para actualizarlo.
reports-month-sent = { $month } está enviado
reports-month-sent-body = { $report }.
reports-month-in-progress = { $month } está en curso
reports-month-in-progress-body = Registra tu predicación cada día. Al final del mes, pulsa Enviar informe: los totales serán tu informe.
reports-month-not-sent = { $month } aún no está enviado
reports-month-not-sent-body = Revisa tus días y pulsa Enviar informe.
reports-logged = Registrado { $time }
reports-nothing-logged = Nada registrado
reports-history-sent = { $logged } · Enviado: { $report }
reports-history-not-sent = { $logged } · Sin enviar
reports-sent = Enviado
reports-not-sent = Sin enviar
reports-my-ministry-subtitle = Registra cada día y luego envía el mes como tu informe de predicación
reports-my-goal = Mi meta
reports-set-goal = Fijar una meta
reports-send-again = Enviar otra vez
reports-send-report = Enviar informe
reports-for-the-report = para el informe
reports-most-in-one-week = máximo en una semana
reports-monthly-average = Promedio mensual
reports-pioneer-goal = Meta de precursor
reports-days = Días
reports-days-help = Toca un día para registrar tu tiempo, horas de crédito y cursos bíblicos.
reports-earlier-months = Meses anteriores
reports-nothing-yet = Nada todavía.
reports-day-saved = Día guardado.
reports-day-cleared = Día borrado.
reports-day-description = Tu predicación de este día. Solo tú ves este registro.
reports-credit-hours-day-help = Por ejemplo, un proyecto teocrático, según indicaron los ancianos.
reports-credit-minutes = Minutos de crédito
reports-studies-conducted = Cursos bíblicos dirigidos
reports-day-note-help = Solo para ti, por ejemplo a quién visitaste.
reports-report-sent = Informe de { $month } enviado.
reports-send-title = Enviar { $month }
reports-send-description = Tu informe se hace a partir de tu registro. El secretario lo ve enseguida; si lo envías otra vez, se reemplaza.
reports-send-early = El mes aún no termina. Puedes enviarlo ahora y otra vez más tarde: cuenta el informe más reciente.
reports-days-logged = Días registrados
reports-leftover = Los informes usan horas enteras: sobran { $minutes } min.
reports-carry-to = Pasar { $minutes } min a { $month }
reports-carried = { $minutes } min añadidos al { $date }.
reports-different-studies = Cursos bíblicos distintos este mes
reports-different-studies-help = El número de personas distintas con las que estudiaste. Empieza con el máximo que tuviste en una semana.
reports-my-goal-description = Horas al mes que te gustaría alcanzar. Solo tú la ves; no cambia tu informe.
reports-goal-removed = Meta quitada.
reports-goal-saved = Meta guardada.
reports-hours-per-month = Horas al mes
reports-hours-per-month-help = Por ejemplo 10. Se muestra en esta página y en el widget Mi meta.

## My ministry log (theo-core)
reports-day-invalid-date = La fecha no es válida.
reports-day-future = Puedes registrar días hasta hoy.
reports-day-too-long = Un día tiene como máximo 24 horas.
reports-send-not-started = Este mes aún no ha empezado.
reports-send-only-publishers = Solo los publicadores envían informe.
reports-carry-nothing = No sobran minutos.
reports-carry-too-early = Pasa los minutos cuando el mes haya terminado.
reports-carried-note = { $minutes } min pasados del mes anterior

## Assignments and notices
reports-assignment-duty = Tarea
reports-assignment-outgoing-talk = Discurso fuera
reports-notice-new = Nuevo
reports-notice-changed = Cambiado
reports-notice-cancelled = Cancelado
reports-my-assignments-subtitle = { $congregation } · Todo lo que tienes asignado
reports-coming-up-count = Próximas ({ $count })
reports-past-count = Pasadas ({ $count })
reports-changes-for-you-title = Cambios para ti
reports-changes-marked = Las asignaciones nuevas y cambiadas están marcadas abajo.
reports-got-it = Entendido
reports-no-past-assignments = No hay asignaciones pasadas
reports-nothing-coming-up = Nada próximo
reports-assignments-appear = Las asignaciones aparecen aquí cuando te las envían.

## Home page
reports-welcome = Hola de nuevo, { $name }
reports-home-subtitle = { $congregation } · Algunos widgets aún muestran datos de ejemplo
reports-add-widget = Añadir widget
reports-for-you = Para ti
reports-customize-help = Arrastra un widget por su asa para moverlo, arrastra sus bordes o la esquina para cambiar su tamaño (más grande muestra más) y quítalo con ×. Añadir widget lo trae de vuelta.
reports-no-congregation-widgets = No hay widgets de la congregación. Añádelos con Añadir widget.
reports-not-linked-assignments = Tus asignaciones aparecen aquí cuando tu cuenta está vinculada a tu persona en Usuarios.
reports-not-linked-reports = Tus informes aparecen aquí cuando tu cuenta está vinculada a tu persona en Usuarios.
reports-not-linked-goal = Tu meta aparece aquí cuando tu cuenta está vinculada a tu persona en Usuarios.
reports-changes-for-you = { $count ->
    [one] { $count } cambio para ti
   *[other] { $count } cambios para ti
}
reports-nothing-coming-up-for-you = No tienes nada próximamente.
reports-so-far = { $month } hasta ahora: { $time }
reports-so-far-studies = { $month } hasta ahora: { $time } · { $studies }
reports-nothing-logged-in = Aún no hay nada registrado en { $month }.
reports-month-sent-short = { $month } enviado
reports-month-not-sent-short = { $month } sin enviar
reports-log-today = Registrar hoy
reports-send = Enviar
reports-log = Registrar
reports-continuous-auxiliary-short = Auxiliar continuo
reports-month-my-goal = { $month } · mi meta
reports-not-pioneering = Este mes no eres precursor.
reports-set-personal-goal = Fijar una meta personal
reports-month-goal = { $month } · meta
reports-month-monthly-average = { $month } · promedio mensual
reports-no-service-meetings = No hay reuniones para la predicación en los próximos 7 días.
reports-now = Ahora
reports-weeks-short = { $count } sem.
reports-no-upcoming-events = No hay eventos próximos.
reports-special-pioneers-and-missionaries = Precursores especiales y misioneros
reports-continuous-aux-pioneers = Precursores auxiliares continuos
reports-aux-pioneers-in-month = Precursores auxiliares en { $month }
reports-unbaptised-publishers = Publicadores no bautizados
reports-everyone-reported = Todos informaron { $month }.
reports-missing-for = Faltan de { $month }:
reports-open = Abrir
reports-territories-assigned = Asignados
reports-territory-person = Territorio { $title } · { $person }
reports-territories-available-late = { $count } disponibles. Atrasados:
reports-nobody-away = Nadie está ausente esta semana.
reports-whole-congregation = Toda la congregación
reports-midweek-not-sent = El programa de la reunión de esta semana aún no se ha enviado.
reports-show-all = Ver todo
reports-you-roles = Tú: { $roles }
reports-no-meeting-this-week = No hay reunión esta semana.
reports-open-meeting = Abrir la reunión
reports-no-attendance = No hay asistencia registrada en los últimos 6 meses.
reports-attendance-caption = { $month }: entre semana { $midweek } · fin de semana { $weekend }

## Widget titles
reports-widget-my-reports = Mis informes de predicación
reports-widget-my-territories = Mis territorios
reports-widget-service-meetings = Reuniones para la predicación
reports-widget-events = Próximos eventos
reports-widget-away = Ausentes esta semana
reports-widget-attendance = Asistencia a las reuniones
reports-widget-duties = Tareas de esta semana

# Cronómetro de la predicación
reports-timer = Cronómetro de la predicación
reports-timer-today = Predicación de hoy
reports-timer-help = Inícialo al salir a predicar; sigue contando con la app cerrada.
reports-timer-running = Contando
reports-timer-paused = En pausa
reports-timer-start = Iniciar
reports-timer-resume = Reanudar
reports-timer-pause = Pausar
reports-timer-add = Agregar a hoy
reports-timer-added = { $time } agregado a hoy.
reports-timer-reset = Reiniciar
reports-timer-reset-title = ¿Reiniciar el cronómetro?
reports-timer-reset-message = El tiempo contado ({ $time }) no se agrega a tu registro.
reports-timer-auto-stopped = Se detuvo solo tras 24 horas: revisa el tiempo antes de añadirlo.
reports-timer-log = Registrar
reports-timer-delete = Eliminar
reports-timer-notification-running = Contando · { $time } hasta ahora
reports-timer-notification-paused = En pausa en { $time }
reports-timer-notification-auto = Se detuvo solo tras 24 horas en { $time }

reports-assignment-task = Tarea
reports-assignment-until = hasta el { $date }

# Departments (duties, cleaning, maintenance)
reports-assignment-cleaning = Limpieza
reports-assignment-maintenance = Mantenimiento
reports-assignment-overdue = { $title } · atrasada desde el { $date }
reports-maintenance-tasks = Tareas de mantenimiento
reports-maintenance-tasks-help = Cuenta cómo te fue: la tarea sigue abierta hasta que alguien informe que está hecha.
reports-maintenance-report = Informar
reports-maintenance-report-help = ¿Pudiste hacerla? Si no, di qué falta; la tarea sigue abierta.
reports-maintenance-could = La hice
reports-maintenance-could-not = No pude terminarla
reports-maintenance-note-help-done = Opcional.
reports-maintenance-note-help-open = Obligatorio: qué falta o qué pasó.
reports-maintenance-reported-done = Gracias: la tarea está hecha.
reports-maintenance-reported-open = Gracias: la tarea sigue abierta con tu nota.
reports-no-duties-week = No hay asignaciones esta semana.
reports-maintenance-date = Cuándo
reports-maintenance-date-help = El día en que la hiciste o lo intentaste.

reports-assignment-elderly-care = Ayuda a mayores
reports-first-steps-title = Primeros pasos
reports-first-steps-help = Algunas cosas que preparar para que la aplicación planifique por ti ({ $done } de { $total } hechas). Cada paso abre su página.
reports-first-steps-people = Añade a las personas de la congregación
reports-first-steps-privileges = Asigna los privilegios: quién puede tener qué partes
reports-first-steps-groups = Crea los grupos de servicio del campo
reports-first-steps-meetings = Programa una reunión de entre semana o del fin de semana
reports-first-steps-invite = Invita a quienes te ayudan a programar
reports-first-steps-backup = Exporta una copia de seguridad
reports-first-steps-done = Hecho
reports-first-steps-todo = Pendiente
reports-first-steps-hide = Ocultar esta lista
reports-backup-title = Es hora de una copia de seguridad
reports-backup-due = Esta congregación solo se guarda en este dispositivo. Expórtala de vez en cuando (Ajustes › Exportar) y guarda el archivo en un lugar seguro, para no perderla si el dispositivo se pierde o se estropea.
reports-backup-export = Exportar ahora
reports-backup-later = Recordármelo en una semana
reports-assignment-with = Con { $names }
reports-assignment-assistant = Ayudante: { $name }
reports-assignment-student = Con { $name }
reports-assignment-reader = Lector: { $name }
reports-assignment-conductor = Conductor: { $name }
reports-assignment-main-hall = Sala principal
