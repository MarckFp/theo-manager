# theo-i18n

Every text of Theo Manager in every UI language: English (source), Spanish, French and German.
Built on [Fluent](https://projectfluent.org), so texts can have variables, plurals and each
language's grammar. Decision D-53 in [`REQUIREMENTS.md`](../REQUIREMENTS.md).

## How the language is chosen

The user's own choice (*Me › Preferences*) wins, then the congregation's default (*Settings*),
then the device's language. A language the app does not offer means English. The app calls
`theo_i18n::set_language` before it draws, and draws every screen again when the language changes.

## Using a text

```rust
use theo_i18n::tr; // the function and the `tr!` macro
tr("common-changes-saved")                      // a plain text
tr!("users-count", shown = 3, total = 10)        // with variables
theo_i18n::month_name(11)                        // "November", "noviembre", "novembre", "November"
theo_i18n::weekday_from_english("Thursday")      // a stored meeting day, shown in the language
```

- `tr` never panics. A text missing in a language falls back to English, then to its id.
- Never build sentences from pieces (`format!("{} of {}", a, b)`): word order differs between
  languages. Put the whole sentence in the `.ftl` file with variables.
- Numbers that choose a plural must be passed as numbers (`count = n`), not as text.
- Do not translate stored values (ids, `value()` codes, meeting days stored as `"Thursday"`),
  log lines, test assertions or invented demo data.

## Files

`locales/<language>/<area>.ftl`. Every id starts with its area:

| File | Ids | What |
|---|---|---|
| `common.ftl` | `common-` | Words used everywhere: yes/no, publisher types, appointments, meetings, counts with plurals. **Look here first** and reuse. |
| `dates.ftl` | `month-`, `weekday-`, `dates-` | Months, weekdays, date and time formats. |
| `ui.ftl` | `ui-`, `action-` | The design system (`theo-ui`): actions, filters, pickers, map. |
| `account.ftl` | `account-` | Landing, sign up, log in, unlock, join, congregation wizard, shell and menu. |
| `settings.ftl` | `settings-` | Congregation settings, *Me*, permissions, export, import, moving. |
| `users.ftl` | `users-` | All users, the person page, labels, emergency contacts. |
| `people.ftl` | `people-` | Families, field service groups, privileges, absences, events. |
| `meetings.ftl` | `meetings-` | Midweek meeting, workbook import, meeting attendance. |
| `reports.ftl` | `reports-` | Field service reports, goals, *My ministry*, home widgets, *My assignments*. |
| `service.ftl` | `service-` | Meetings for field service, public witnessing, duties. |
| `territories.ftl` | `territories-` | Territories, maps, custom tasks. |

Every language has the same ids with the same variables. `cargo test -p theo-i18n` checks that,
that every file is valid Fluent, and that every id written in the code exists.

## Style

- Short, plain sentences, like the English (R-418).
- **Spanish:** neutral for Latin America and Spain. Use *tú*, never *vosotros*; avoid regional
  words (*celular*/*móvil*: say *teléfono celular* only where needed, prefer *teléfono*;
  *computadora*/*ordenador*: say *dispositivo* or *equipo*).
- **French:** *vous*. Typographic apostrophe (’) and a space before `:`, `?`, `!`.
- **German:** *du*, lowercase *dein* only in sentences; nouns capitalised.
- Months and weekdays are lowercase in Spanish and French, capitalised in German (as in `dates.ftl`).

## Glossary

Use the terms of the publications of Jehovah's Witnesses in each language.

| English | Español | Français | Deutsch |
|---|---|---|---|
| Congregation | Congregación | Assemblée | Versammlung |
| Publisher | Publicador | Proclamateur | Verkündiger |
| Baptised / unbaptised publisher | Publicador bautizado / no bautizado | Proclamateur baptisé / non baptisé | Getaufter / ungetaufter Verkündiger |
| Bible student | Estudiante de la Biblia | Étudiant de la Bible | Bibelschüler |
| Auxiliary pioneer | Precursor auxiliar | Pionnier auxiliaire | Hilfspionier |
| Continuous auxiliary pioneer | Precursor auxiliar continuo | Pionnier auxiliaire permanent | Hilfspionier (fortlaufend) |
| Regular pioneer | Precursor regular | Pionnier permanent | Allgemeiner Pionier |
| Special pioneer | Precursor especial | Pionnier spécial | Sonderpionier |
| Missionary | Misionero | Missionnaire | Missionar |
| Elder | Anciano | Ancien | Ältester |
| Ministerial servant | Siervo ministerial | Assistant ministériel | Dienstamtgehilfe |
| Body of elders | Cuerpo de ancianos | Collège d’anciens | Ältestenschaft |
| Circuit overseer | Superintendente de circuito | Responsable de circonscription | Kreisaufseher |
| Field service group | Grupo de predicación | Groupe de prédication | Predigtdienstgruppe |
| Group overseer / assistant | Superintendente / auxiliar del grupo | Responsable / adjoint du groupe | Gruppenaufseher / Gehilfe |
| Field service report | Informe de predicación | Rapport d’activité | Predigtdienstbericht |
| Took part in the ministry | Participó en la predicación | A participé à la prédication | Hat sich am Predigtdienst beteiligt |
| Bible studies | Cursos bíblicos | Cours bibliques | Bibelstudien |
| Credit hours | Horas de crédito | Heures créditées | Gutgeschriebene Stunden |
| Service year | Año de servicio | Année de service | Dienstjahr |
| Field ministry / preaching | Predicación | Prédication | Predigtdienst |
| Meeting for field service | Reunión para la predicación | Réunion pour la prédication | Treffpunkt für den Predigtdienst |
| Public witnessing | Predicación pública | Témoignage public | Öffentliches Zeugnisgeben |
| Territory | Territorio | Territoire | Gebiet |
| Midweek meeting | Reunión de entre semana | Réunion de semaine | Zusammenkunft unter der Woche |
| Weekend meeting | Reunión del fin de semana | Réunion de week-end | Zusammenkunft am Wochenende |
| Our Christian Life and Ministry | Nuestra Vida y Ministerio Cristianos | Vie et ministère chrétiens | Unser Leben und Dienst als Christ |
| Treasures From God’s Word | Tesoros de la Biblia | Joyaux de la Parole de Dieu | Schätze aus Gottes Wort |
| Apply Yourself to the Field Ministry | Seamos mejores maestros | Applique-toi au ministère | Uns im Dienst verbessern |
| Living as Christians | Nuestra vida cristiana | Vie chrétienne | Unser Leben als Christ |
| Spiritual Gems | Busquemos perlas escondidas | Perles spirituelles | Nach geistigen Schätzen graben |
| Bible reading | Lectura de la Biblia | Lecture de la Bible | Bibellesung |
| Congregation Bible study | Estudio bíblico de la congregación | Étude biblique de l’assemblée | Versammlungsbibelstudium |
| Starting a conversation | Empiece conversaciones | Engage la conversation | Gespräche beginnen |
| Following up | Haga revisitas | Entretiens l’intérêt | Interesse fördern |
| Making disciples | Haga discípulos | Fais des disciples | Jünger machen |
| Explaining your beliefs | Explique sus creencias | Explique tes croyances | Unseren Glauben erklären |
| Talk (student) | Discurso | Exposé | Vortrag |
| Chairman | Presidente | Président | Vorsitzender |
| Auxiliary classroom | Sala auxiliar | Salle annexe | Nebenraum |
| Counsel | Consejo | Conseil | Rat |
| Public talk | Discurso público | Discours public | Öffentlicher Vortrag |
| Speaker | Orador | Orateur | Redner |
| Outgoing talks | Discursos fuera | Discours à l’extérieur | Auswärtige Vorträge |
| Watchtower Study / reader | Estudio de La Atalaya / lector | Étude de La Tour de Garde / lecteur | Wachtturm-Studium / Leser |
| Attendant | Acomodador | Préposé à l’accueil | Ordner |
| Audio and video | Audio y video | Audio et vidéo | Audio und Video |
| Microphones | Micrófonos | Micros | Mikrofone |
| Kingdom Hall | Salón del Reino | Salle du Royaume | Königreichssaal |
| Memorial | Conmemoración | Mémorial | Gedächtnismahl |
| Circuit assembly / regional convention | Asamblea de circuito / regional | Assemblée de circonscription / régionale | Kreiskongress / Regionaler Kongress |
| Anointed | Ungido | Oint | Gesalbter |
| Infirm | Enfermo o de edad avanzada | Malade ou âgé | Krank oder betagt |
| Moved away | Se mudó | Parti | Weggezogen |
| Family head | Cabeza de familia | Chef de famille | Familienhaupt |
| Privileges | Privilegios | Privilèges | Aufgaben |
| Absence | Ausencia | Absence | Abwesenheit |
| Workbook | Guía de actividades | Cahier | Arbeitsheft |
| End-to-end encrypted | Cifrado de extremo a extremo | Chiffré de bout en bout | Ende-zu-Ende-verschlüsselt |
| Congregation password | Contraseña de la congregación | Mot de passe de l’assemblée | Versammlungspasswort |
| Passkey | Llave de acceso | Clé d’accès | Passkey |
