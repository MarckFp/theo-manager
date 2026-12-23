# Theo Manager: Requirements and Architecture Decisions

> **Status:** Draft v0.4 (2026-11-16). This is the source of truth for every architecture decision.
> Change it through a reviewed commit, and add a line to the [Decision log](#14-decision-log).
>
> **In one paragraph:** Theo Manager manages a Jehovah's Witnesses congregation: people, roles,
> meeting assignments, duties, territories (with maps), public talks, field service groups and
> reports. It is a free Rust app with **no backend**. One Dioxus codebase targets Web, Windows,
> macOS, Linux, iOS and Android. All data is encrypted on the device before it is stored
> (zero-knowledge, end-to-end). A congregation runs either **Local** (one user, one device,
> unlocked with the congregation password) or **Cloud** (many users with their own accounts). In
> Cloud mode, full-access members unlock with the congregation password. Publishers get only the
> **key domains** their role allows, through a post-quantum key grant (section 6.2). People who do
> not use a device are managed by others. One database wrapper, `theo-db`, hides the engine:
> SQLite on native, IndexedDB in the browser, or a stock SurrealDB server for Cloud. The code is
> **source-available on GitHub** in one repository (a Cargo workspace of crates). There are no
> services and no secrets in the repository.

Keywords: **MUST** = required, **SHOULD** = expected unless there is a written reason, **MAY** =
optional. Requirement IDs (`R-xxx`) are stable. Never renumber them; mark them `(removed)` instead.

---

## Contents

1. [Product scope](#1-product-scope)
2. [Non-negotiable principles](#2-non-negotiable-principles)
3. [Technology decisions](#3-technology-decisions)
4. [System architecture](#4-system-architecture)
5. [Storage, access control and joining](#5-storage-access-control-and-joining)
6. [Cryptography specification](#6-cryptography-specification)
7. [Security requirements and threat model](#7-security-requirements-and-threat-model)
8. [UI and design system](#8-ui-and-design-system)
9. [Platforms, performance and size budgets](#9-platforms-performance-and-size-budgets)
10. [Repository and dependency management](#10-repository-and-dependency-management)
11. [Engineering practices and public-repo hygiene](#11-engineering-practices-and-public-repo-hygiene)
12. [Roadmap and de-risking spikes](#12-roadmap-and-de-risking-spikes)
13. [Questions](#13-questions)
14. [Decision log](#14-decision-log)
15. [Glossary](#15-glossary)
16. [Ideas from similar apps (to review)](#16-ideas-from-similar-apps-to-review)

---

## 1. Product scope

### 1.1 Platform requirements

| ID | Requirement |
|---|---|
| R-001 | The app MUST be lightweight: small downloads, fast start, low memory use. |
| R-002 | The app MUST have **no custom backend**. No server code is written, deployed or run by us. The only server-side component allowed is a **stock SurrealDB server** in Cloud mode. Its configuration is declarative only (schema, access rules, permissions). The app applies it itself (R-228). |
| R-003 | The app MUST run on **Web, Windows, macOS, Linux, iOS and Android** from one codebase. |
| R-004 | The app MUST be a single-page application (SPA) on every platform. |
| R-005 | The app manages one or more **congregations**. The modules are listed in 1.3. Each module gets its own data-modeling session before it is built (phase 3). |

### 1.2 Usage modes

| Mode | Who uses it | How the user gets in | Where the data lives |
|---|---|---|---|
| **Local** | One user manages the whole congregation on one device | Congregation password only | SQLite (native) or IndexedDB (web) on that device |
| **Cloud** | Several users share one congregation, on any device | **Account** (username + account password) to sign in. Then either the **congregation password** (full-access members) or a **key grant** (members with limited roles, for example publishers) decrypts the data | One SurrealDB database per congregation, encrypted |

- A user creates a congregation in Local or Cloud mode at setup.
- A Local congregation can move to Cloud later (R-205).
- Other users join a Cloud congregation through an **invite link** (section 5.6):
  - **Full-access members** (for example the coordinator or secretary) sign up, then type the
    congregation password. They get it through another channel.
  - **Members with limited roles** (for example publishers) only sign up. Their keys come from the
    invite, so they never need the congregation password.
- People who do not use a device have no account. Users with the right permissions manage their
  data for them (R-018).
- One install MAY hold several congregations and switch between them (R-016).

### 1.3 Domain modules (first draft, refined during data modeling)

| Module | Covers |
|---|---|
| **M-01 People** | Publishers and other members: names, contact and emergency contacts, household, baptism, appointments and privileges (elder, ministerial servant, pioneer types), field service group, active/inactive status, unavailability periods |
| **M-02 Users and access** | Accounts, invites, memberships, roles, permissions (section 5.5) |
| **M-03 Midweek meeting** | Life and Ministry meeting schedule per week: chairman, prayers, all parts, student assignments with assistants, auxiliary classrooms, Congregation Bible Study conductor and reader. Reads the events of each week (M-12, decision E1): no meeting in an assembly or convention week, the circuit overseer's visit, the Memorial |
| **M-04 Weekend meeting** | Chairman, public talk (link to M-06), Watchtower Study conductor and reader, prayers. Reads the events of each week (M-12, decision E1) |
| **M-05 Duties** | Audio, video and stage (with Zoom attendants and hosts), attendants, roving microphones, cleaning (groups and rota), Kingdom Hall maintenance. Each has its own page under *Departments* (D-28) |
| **M-06 Public talks** | Talks by number only (D-45), the talks of local and visiting speakers, incoming schedule, outgoing talks (local speakers to other congregations), directory of other congregations and their coordinators |
| **M-07 Territories** | Territory cards, boundaries, check-out and return, coverage history, campaigns |
| **M-08 Public witnessing** | Locations, carts, time slots, shift sign-ups and assignments |
| **M-09 Field service groups** | Groups, overseers and assistants, members |
| **M-10 Field service reports** | Monthly report per publisher, pioneer hours, late or missing reports, congregation totals for the monthly report |
| **M-11 Meeting attendance** | Attendance count per meeting (in person and by video conference) |
| **M-12 Events** | Circuit overseer visit, assemblies and conventions, Memorial, and special weeks that change the normal schedule |
| **M-13 Schedule output** | Printable and exportable schedules (PDF or image) for the information board and messaging apps |
| **M-14 Elderly care** | Help for older ones: transport to meetings, visits, shopping; helpers with the *Elderly care* privilege (built, D-85: `docs/model/m14-elderly-care.md`) |

### 1.4 Cross-cutting domain requirements

| ID | Requirement |
|---|---|
| R-010 | **Eligibility rules** decide who can take which part or duty, based on privileges, gender, baptism, availability and enrolment. They live in `theo-core`. The UI only offers eligible people. |
| R-011 | An **assignment helper** SHOULD suggest people based on eligibility and history (last time assigned, part type), to spread assignments fairly. It never assigns without confirmation. |
| R-012 | The app MUST warn about conflicts: two assignments for one person at the same meeting, or an assignment during the person's unavailability. |
| R-013 | Assignments, reports and territory coverage keep their **history**. Deletes are soft (tombstone) until purged (R-021). |
| R-014 | Sharing with people who have no account works through **export** (PDF, image, print). Public links would need a backend, so there are none. |
| R-015 | **Notifications:** with no backend, there is no push and no e-mail. v1 has a "My assignments" view. Mobile and desktop builds MAY add local reminders, computed on the device (Q13). |
| R-016 | One install MAY hold several congregations (vaults), each with its own mode and password. |
| R-060 | **No account on this device** (D-83, replaces device profiles): a Local congregation needs no username or password of its own. *Create a congregation* goes straight to the wizard, which asks who you are in the congregation (name and gender) and the congregation password; opening the app lists every congregation stored on the device, each opened with its own password or the fingerprint. Device profiles made by older versions keep working. |
| R-061 | The dashboard layout (place and size of widgets; empty cells are allowed on wide screens, D-60) is saved per user and per congregation, encrypted. Cloud accounts keep it with the account, so it follows the user to every device unless *Same home layout on all my devices* is off on that device (D-54). |
| R-062 | **Display preferences:** date format (YYYY-MM-DD, MM-DD-YYYY, DD-MM-YYYY), time format (24-hour, 12-hour), first day of the week (Monday, Sunday), UI language (detected from the device locale; a list of supported translations) and name format (First Last, or Last, First). Each congregation has **defaults**; each user MAY **override** any of them in their profile. Effective value = user override, else congregation default. All dates, times and names in the app MUST go through these formatters. |
| R-063 | The **landing page exists only in the browser build**. Installed apps (Windows, macOS, Linux, iOS, Android) open on the log-in screen and show no "Home" links. |
| R-064 | **Sub-menus.** Each of the 5 main sections has pages. Desktop: the sidebar expands sections in place (accordion). Tablet: tapping or clicking a section in the icon rail opens its **hub**; hovering it shows a flyout with its pages (2026-12-03). Phone: the dock opens the section's **hub** (large tiles); to change page, tap the active dock item again (it returns to the hub) and choose another page. There are no page chips, so pages keep their space for content (2026-11-17). The model is one list (`theo-app/src/nav.rs`). |
| R-065 | **All users** (*Users › All users*): a list of cards with search and 8 filters (status, type, appointment, group, activity, gender, anointed, consent). The list starts with status "Current". Values inside one filter combine with OR, filters combine with AND, and each value shows its result count. A card opens the person page (edit, delete, family, activity, and an invite in Cloud mode). Export of the filtered list as PDF, DOCX or CSV. Data model and rules: [`docs/model/m01-people.md`](docs/model/m01-people.md) and [`docs/model/m09-field-service-groups.md`](docs/model/m09-field-service-groups.md). |
| R-067 | **Moved away:** a person who moves away is marked with a date and listed on *Users › Moved away* (which replaces the Invitations page; invites are sent from the person page). They are kept for 1 year, then purged with their history (R-021). A family can move away together. Details: `docs/model/m01-people.md`. |
| R-068 | **Group rosters:** a member with an account sees only the names of the people in their own field service group, through a roster record encrypted with a per-group key. All other people data needs a permission. Details: `docs/model/m09-field-service-groups.md`. |
| R-069 | **Field service groups** (*Ministry › Field service groups*): card list with search, export and an alert for publishers without a group; a group page with name, overseer and assistant (baptised brothers only, listed as elders, ministerial servants, then others; a warning when not appointed), members added and removed at once (only publishers without a group can be added), and the group's activity. Export covers all groups only. Leading a group gives no access in the app; only role permissions do. Details: `docs/model/m09-field-service-groups.md`. |
| R-070 | **Field service reports** (*Ministry › Field service reports*): every current publisher reports the previous month. Publishers say whether they took part; pioneers and auxiliary pioneers give hours (pioneers also credit hours, at most 50); everyone gives Bible studies and may add notes. Goals: 600 h per service year (regular and special pioneers, missionaries), 30 h or 15 h per month for auxiliary pioneers, with the 15-hour months set per service year. Missing reports get a warning from the 5th and are late from the 15th. Monthly auxiliary pioneering is planned per person, ahead of time or once the month has started. A month view with a month picker, statistics per service year (congregation, groups, pioneers' goals and pace), reports on the person page and on the dashboard. The activity status (M-01) is derived from the reports. Details: `docs/model/m10-field-service-reports.md`. |
| R-071 | **Families** (*Users › All users*, tab *Families*; it was a sub-menu until 2026-11-18): cards of all families with search and filters (status, number of members, group). The family page changes the head, lists the members with their relationship to the head, adds people who have no family, removes members, and deletes the family (members stay). Details: `docs/model/m01-people.md`. |
| R-072 | **Privileges** (*Users › Privileges*): 33 privileges in five sections (both meetings, midweek, weekend, duties, ministry and care), each with a rule (baptised brothers; brothers including Bible students; baptised publishers; everyone except visitors). Visitors have none. Two views: by person (dialog per person) and by privilege (tick who has it), with the people filters plus a privilege filter. Privileges a person no longer qualifies for are removed on save, with a warning first. Details: `docs/model/m01-people.md`, "Privileges". |
| R-073 | **Permissions** (*Users › Permissions*) belong to the link between an account and a person (the membership), so only people who **joined the app** can have them; e-mail or contact details never count. Per sub-menu: no access, read or write (write includes read). Plus: write the reports of their own group, read their own group, read all groups, and administrator (all permissions; always the creator of the congregation; only administrators change permissions). Local congregations: one user with every permission. Details: `docs/model/m02-users-and-access.md`. This replaces the role model of 5.5 for v1; saved permission sets may come later. |
| R-074 | **Backup and restore** (the congregation *Settings* (cog in the congregation switcher)): one encrypted file with all the data of a congregation (Argon2id + XChaCha20-Poly1305 with the congregation password, `theo-crypto`); restoring replaces all data on the device, keeping the storage mode and current password. Both are logged. Details: `docs/design/local-sharing.md`, "Backup". | **Replaced by D-51** (2026-11-27): *Export* and *Import*, encrypted with a password chosen at export (not the congregation password), plus moving between Local and Cloud. |
| R-075 | **Congregation settings** are not a menu section: a cog next to the open congregation in the congregation switcher (sidebar and phone top bar) opens them (`/app/settings`). They have their own permission level (no access, read, write). |
| R-076 | **Emergency contacts**: a person has zero, one or more (first and last name, telephone, mobile phone, address, address line 2, postal code, city, notes), on the person page. All users filters people with and without emergency contacts. Details: `docs/model/m01-people.md`, "Emergency contacts". |
| R-077 | **Labels**: the congregation defines labels (name and colour); a person has any number of them. They show on the person cards and filter All users, Privileges and Moved away. Details: `docs/model/m01-people.md`, "Labels". |
| R-078 | **Absences** (*Users › Absences*): who (a person or the whole congregation) is away from which day to which day, with notes shown only in the absence; adding and deleting offers the same for family members; the same filters as All users plus now, coming up, past. Schedules will not assign people while they are away. Details: `docs/model/m01-people.md`, "Absences". |
| R-081 | **The person page saves automatically** (existing people), like its cards. Changes that remove privileges, roles or values wait for *Apply*. |
| R-082 | **Meeting attendance** (*Meetings › Meeting attendance*): per month, the number of people at each meeting, week 1 to week 5, for the midweek and the weekend meeting (in person and by video conference together), with meetings, total and average per row (average = total ÷ meetings held). A list of the months of a service year; statistics (averages compared with the year before, highest attendance, weekend average against publishers, a line chart per month, months ranked, highlights, the yearly record) and export. Details: `docs/model/m11-meeting-attendance.md`. |
| R-083 | **Events** (*Meetings › Events*): regional convention, circuit assembly, Memorial, circuit overseer's visit or custom, with a title, a description and first and last day; presets fill in the usual title, length and absence. For the whole congregation or for chosen people (then only they and the administrators see it). Optionally the event creates absences on its days (whole congregation, or each chosen person), which change and go with the event. A list with search and filters, and a month calendar. **Later (with M-03 and M-04): the meeting schedules read the events** (no midweek meeting in an assembly week, the circuit overseer's visit, the Memorial). Details: `docs/model/m12-events.md`. |
| R-084 | **Meetings for field service** (*Ministry › Meetings for field service*): date, time, place and conductor, as a list or a calendar per month. Weekly presets (day, time, place) with who can conduct each one (people with the privilege "Meeting for field service"). *Fill month*: fill from the presets, fill and assign, assign the empty ones, clear the month. The automatic assignment uses only people with the privilege, without an absence, available for the preset and without another meeting that day, spreads the meetings over the week and the month, and leaves a meeting empty with a warning when nobody is available. The conductor list shows each person's availability (available, not at this time, already conducts that day, away), then the other baptised publishers. Planners **send** a month: until then (and for changes after a send) everyone else sees only the last sent version. Sending notifies only the conductors concerned (new, changed, cancelled). In a preset nobody is available until ticked. Details: `docs/model/m15-field-service-meetings.md`. |
| R-085 | **My assignments** (home page widget, first by default): the signed-in person's upcoming assignments (only what was sent) and, on top, their notices of new, changed and cancelled assignments with *Got it*. *All my assignments* opens a full-page timeline (coming up and past, grouped by month). Field service meetings now; meeting parts and duties join with their modules. |
| R-089 | **Public witnessing** (*Ministry › Public witnessing*): shifts with date, start, end, place and people, as a list or a calendar. Optional **shift supervisors** (on or off, and who can be one). Weekly presets say how many supervisors, brothers, sisters and anyone a shift needs, and who is available (nobody until ticked); presets can be switched off. Fill, fill and assign, assign the empty places, clear; the assignment respects the privilege, gender, supervisors, absences, availability and one shift a day, and spreads shifts over the week and month. Send a month: only the people concerned get a notice; their shifts appear in *My assignments*. Statistics for the last 6 or 12 months. Details: `docs/model/m16-public-witnessing.md`. |
| R-090 | **Installable web app (PWA)**: the web build on GitHub Pages has a manifest, icons (made from the one icon source) and a service worker that keeps the app's files, so browsers offer "Install" and the installed app opens offline. Installed, it opens on the log-in screen like the native apps. Done when publishing (`scripts/web-postbuild.py`); `dx serve` is unchanged. |
| R-092 | **Stay unlocked** (per device, *Me › Security*): lock when the app is closed or reloaded (default), or stay unlocked for 5 or 15 minutes, 1 or 8 hours after the last use. **Done** (2026-11-26): the device keeps which congregation is open and until when, and what reopens it, sealed with a **device key** (6.5): a Local congregation's root key, or a Cloud account's keys (the app signs in again with them; the session token is never kept). Web: the device key is a non-extractable WebCrypto key in IndexedDB. Apps: a key file in the app's data folder (⚠️ an OS key store is stronger, to do). Lock, sign-out, the time running out or turning the setting off delete it. Notices marked *Got it* are remembered per device. |
| R-093 | **Remembered sign-in** (2026-11-26, D-50): after you sign in once, the device remembers who you are until you sign out; the app then opens on the congregation choice, without the log-in screen. It keeps no keys: a device account only its username; a Cloud account its username, display name and congregation list, sealed with the device key. Opening a congregation still asks for its secret (or nothing within *Stay unlocked*): a Local congregation its congregation password or the fingerprint; a Cloud congregation the account password or the fingerprint, because the account's keys open its grants. Locking also drops the Cloud account's keys. |
| R-091 | **Biometric unlock (UI level)**: replaced by R-312 (2026-11-26) for stored congregations. Only the demo still uses a check without keys. |
| R-086 | **Home widgets** can be removed while customizing (×) and added back (*Add widget*); *Reset layout* restores the default. |
| R-087 | Every month and year picker has a **Today** button (shown when another month or year is open) that goes back to the current one. |
| R-088 | **The creator is a person**: the congregation wizard asks for your name and gender and adds you to All users, linked to your account, as administrator. Your card is tagged *You*. Deleting yourself removes your access, except on a Local congregation or when you are the only administrator. Details: `docs/model/m02-users-and-access.md`, "You are a person too". |
| R-079 | **Custom tasks** (*Departments › Custom tasks*): any other task (name, description) and the people who do it. Details: `docs/model/m01-people.md`, "Custom tasks". |
| R-080 | **Sticky list controls**: on list pages, the tabs, the search and the filters stay at the top while the list scrolls (All users and its Families tab, Privileges, Permissions, Moved away, Absences, Field service groups and reports, Custom tasks). The *Meetings › Attendance* sub-menu is called *Meeting attendance*, so it is not confused with *Departments › Attendants*. |
| R-066 | **Exports run on the device and are not encrypted.** The export menu says so before the user picks a format. CSV cells that start with `=`, `+`, `-` or `@` are prefixed with `'` (formula injection). Where the file goes (2026-12-03): the browser downloads it; desktop apps save it in *Downloads*; the Android app in the shared *Download* folder (else the app's own folder on the shared storage); the iOS app in its *Documents* folder, shown in the Files app under *On My iPhone › Theo Manager*. |
| R-017 | **Self-service** for members with an account (all optional, controlled by permissions): see their own assignments and schedules; add and edit their own **absences** (away or on holiday), which block new assignments in that period (R-012); submit their own field service report; ask for a change of their own contact details (an admin applies it). |
| R-018 | **Managed people:** every self-service action MUST also be possible for a user with the right permission, on behalf of a person who has no account. The UI shows who entered the data ("entered by the secretary"). |
| R-019 | An account is linked to exactly one person per congregation. A person has at most one account. Linking happens through the invite (5.6). |

### 1.5 Personal data protection

| ID | Requirement |
|---|---|
| R-020 | The data is **sensitive personal data**. In the EU, religious affiliation is a special category under GDPR Art. 9. The app MUST store only the fields the congregation needs (data minimisation). |
| R-021 | The app MUST support, per person: **export** of all their data, and **erasure** (a real purge of envelopes and history, not only a tombstone). It MUST support configurable **retention** rules, for example deleting field service reports older than N years. Congregations align these settings with the data protection guidance they follow (to confirm per congregation). |
| R-022 | Development, tests, demos, screenshots, issues and AI-assisted work MUST use **synthetic data only**. Real congregation data never goes into a repo, an issue, a log or a prompt. |

### 1.6 Importing meeting content from jw.org

The [jw.org terms of use](https://www.jw.org/en/terms-of-use/) set three limits:
- They forbid tools that "scrape data, HTML, images, or text" from the site.
- They allow "free, non-commercial applications designed to download electronic files such as
  EPUB, PDF, MP3, and MP4 files from public areas of this site".
- They forbid distributing publication content "with or as part of any software application
  (including uploading such materials to a server for use by a software application)".

So the app downloads the **official EPUB files** and reads them **on each device**. A shared cloud
copy for each language would break the third rule, so there is none.

| ID | Requirement |
|---|---|
| R-030 | The app MUST import the meeting workbook and the Watchtower study articles from the **official EPUB files** that jw.org offers for download. It parses them on the device in Rust (`zip` + `quick-xml`). |
| R-031 | The app MUST NOT scrape HTML from jw.org or wol.jw.org. |
| R-032 | The app MUST NOT upload publication content to any server, and there is no cache shared between congregations. |
| R-033 | In Cloud mode, the congregation database stores only the **schedule structure**: week, part type, duration, assignees and a **reference** to the source (for example `mwb/2027-01/week-3/part-4`). Each device shows titles and texts from **its own cached EPUB**. This is about 6 workbook issues and 12 Watchtower study issues per language per year, per device. (Q17) |
| R-034 | Downloads start only when a user imports, or when a week is shown that has no plan and no workbook on the device (decided 2026-11-24: seamless, once per week and session), or when the user turns on a monthly check. EPUBs are cached on the device (files on native, IndexedDB on web). Requests identify the app with its User-Agent and respect HTTP caching. There are no repeated or parallel bulk requests. |
| R-035 | **Import from file** MUST always work: the user downloads the EPUB from jw.org and selects it in the app. This is the fallback when the web build cannot download directly because of browser CORS rules (spike S8). |
| R-036 | A congregation chooses one or more publication languages (jw.org language codes). |
| R-037 | Users can always edit parts by hand: special weeks, the circuit overseer visit, assemblies, or when no EPUB is available. |
| R-038 | The app MUST stay **free and non-commercial**, because the jw.org exception only covers such apps. |

### 1.7 Maps (territories)

| ID | Requirement |
|---|---|
| R-040 | The map engine MUST be pluggable. A `TileProvider` has a name, URL template, attribution, maximum zoom and an optional API key. API keys are runtime input, stored encrypted in the congregation settings, never in a repo (R-701). |
| R-041 | The default provider is **OpenStreetMap** standard tiles, used under the [OSMF Tile Usage Policy](https://operations.osmfoundation.org/policies/tiles/): visible attribution "© OpenStreetMap contributors", an app-specific User-Agent on native (`TheoManager/<version> (+<repo URL>)`), a valid Referer on web, HTTP caching honoured (at least 7 days), at most 2 parallel connections. |
| R-042 | The app MUST NOT offer "download this area for offline use" with OpenStreetMap tiles, because the policy forbids bulk downloads. Offline maps are possible only with a provider that allows them, for example a self-hosted **PMTiles** file. |
| R-043 | Other providers (for example a self-hosted tile server, PMTiles, or commercial providers with the user's own API key) MUST be selectable per congregation. |
| R-044 | Territory boundaries are polygons inside encrypted records. They are never sent to the tile provider. The app MUST import and export **GeoJSON** and **KML**. |
| R-045 | **Privacy notice:** viewing a map tells the tile provider which area is viewed, and from which IP address. The app shows this once, when an admin turns on maps. Maps can be turned off. |
| R-046 | The map is a Rust `MapView` component in `theo-ui`: a raster tile grid, an SVG layer for boundaries, pan and zoom with mouse and touch, and polygon drawing and editing. No JS map library (P1). Spike S9. **Built** (2026-11-20, `theo-ui/src/map.rs`): areas, lines and markers, pinch and wheel zoom. Exception to P1: the territory card PDF reads the tiles through a short canvas script (`platform::render_tiles`), the only way to read tile pixels inside the webview. |

---

## 2. Non-negotiable principles

| # | Principle | What it means in practice |
|---|---|---|
| P1 | **100% Rust** | All hand-written code is Rust. Generated glue (wasm-bindgen output, the Dioxus JS interpreter) is accepted. Styles are CSS (Tailwind CSS v4 + daisyUI 5). Hand-written JS needs an approved exception here. |
| P2 | **Private by design** | No telemetry, no analytics, no CDN fonts or scripts. Only **two** kinds of outside requests are allowed, and both are visible to the user: **map tiles** (1.7) and **jw.org EPUB downloads** (1.6). Neither ever carries congregation data. |
| P3 | **Zero-knowledge E2E encryption** | Plaintext and keys never leave the device. A server, a stolen disk or a database dump shows only ciphertext and the metadata listed in 7.3. |
| P4 | **Lose the password, lose the data** | There is no server-side recovery. Optional, user-held recovery is covered in R-311. |
| P5 | **Post-quantum ready** | All primitives are quantum-resistant, or hybrid classical + post-quantum (section 6.1). |
| P6 | **One look everywhere** | Every button, form, menu and dialog comes from one component library (`theo-ui`). |
| P7 | **One repository, no services** | One repository with a Cargo workspace of crates (D-25). Only `theo-app` produces a deployable artifact. |
| P8 | **Public code, zero secrets** | All code is public on GitHub. No repo ever holds a credential, key or `.env` file (section 11.2). |
| P9 | **Source-available, not redistributable** | Anyone may read, clone, fork and contribute. Nobody else may publish copies (10.4). The app is free. |

---

## 3. Technology decisions

### 3.1 UI framework: **Dioxus 0.7** (decision D-01)

| Criterion | **Dioxus 0.7** ✅ | Tauri 2 + Leptos | Tauri 2 + Yew | GPUI |
|---|---|---|---|---|
| Web | ✅ WASM | ✅ WASM | ✅ WASM | ❌ no production web target |
| Windows / macOS / Linux | ✅ (system webview) | ✅ (system webview) | ✅ | ✅ (native GPU) |
| iOS / Android | ✅ via `dx` CLI (tier 2) | ✅ Tauri mobile | ✅ Tauri mobile | ❌ |
| Where app logic runs on native | **Native Rust**, in the same process as the UI | WASM in the webview; native code only through IPC commands | Same as Leptos | Native |
| Build targets for one feature | 1 crate, platform chosen by feature flag | 2 (frontend WASM + Tauri core) + an IPC contract | 2 | 1 |
| Embedded DB on native | Direct native calls (SQLite) | Behind IPC (acts like a local "backend") | Behind IPC | Direct |
| CSS / daisyUI support | ✅ built-in Tailwind support in `dx` | ✅ | ✅ | ❌ (no CSS) |

**Why Dioxus:**
1. It is the only option where one Rust crate covers all six platforms with one toolchain (`dx`).
2. On native platforms, the app logic, crypto and database run as **native code**, not WASM. Argon2
   and SQLite run at full speed, and there is no IPC layer.
3. The web build uses WASM + IndexedDB, behind the same `theo-db` API.

**Rejected:**
- **GPUI:** see "Dioxus vs GPUI" below.
- **Yew:** heavier and less active than Leptos, with no advantage here.
- **Tauri + Leptos:** a strong second choice, with slightly smaller WASM. It needs two compile
  targets and an IPC contract, and it pushes native DB access behind IPC.

**Accepted risks:**
- Dioxus mobile is **tier 2**. Spike S1 builds the app shell on iOS and Android first.
- Dioxus is before 1.0 (0.8 is in alpha). We pin the minor version and upgrade all repos together.

#### Dioxus vs GPUI (re-checked 2026-11-16)

**What runs where.** Dioxus does **not** run the app in WebAssembly on native platforms:

| Platform | Dioxus: app logic (Rust) | Dioxus: drawing | GPUI: drawing |
|---|---|---|---|
| Windows, macOS, Linux | Native machine code | System webview (WebView2, WKWebView, WebKitGTK). The webview composites on the GPU. | Own GPU renderer (Metal, DirectX, Vulkan) |
| iOS, Android | Native machine code | System webview | ❌ Not supported upstream. Only a third-party `gpui-mobile` crate (0.1, early development) |
| Web | WASM | Browser DOM | ❌ Not supported upstream. Only a fork that needs WebGPU (Chrome or Edge only) |

**Where GPUI is really faster:** drawing very large, fast-changing screens, such as a code editor
with 100,000 lines at 120 fps. It also has a faster start and lower memory use than a webview.

**Why that does not matter much here:**
- A congregation has a few hundred people and a few thousand records per year.
- Our screens are forms, lists, schedule grids and one map. A webview draws these easily at 60 fps.
- The heavy work (Argon2, encryption, SQLite, search) already runs as native code in Dioxus.

**What GPUI would cost us:**
- No production web or mobile target. Three of our six platforms would rest on forks or pre-alpha
  crates.
- No CSS, so no Tailwind or daisyUI. We would build the whole design system ourselves.
- Accessibility (screen readers), text input methods and mobile keyboards are much less mature in
  custom renderers than in webviews (to confirm per platform).
- A hybrid (GPUI on desktop, Dioxus on web and mobile) means **two UI codebases**. That breaks R-003
  and the consistency rules in 8.4.

**Conclusion: stay with Dioxus.** The real costs of the webview are memory use (about 80–150 MB),
start time, and weaker WebKitGTK performance on Linux. R-104 and R-105 control them.

**Exit path, if performance ever becomes a problem:** **Dioxus Native**. It is the same Dioxus
components and CSS, drawn on the GPU (Blitz layout + Vello on wgpu), with no webview. It is
experimental today: the Blitz README calls it pre-alpha, and CSS support is incomplete. Because
`theo-ui` owns every component (8.4), switching the renderer later would affect `theo-ui` only, not
the screens.

| ID | Requirement |
|---|---|
| R-101 | The app MUST use Dioxus, pinned to one minor version (currently 0.7.x) across all repos. |
| R-102 | Platform-specific code MUST stay behind `cfg(target_arch = "wasm32")`, `cfg(target_os = ...)` or Cargo features, in adapter modules only. Domain code MUST be platform-agnostic. |
| R-103 | The app MUST NOT use Dioxus "fullstack" or server functions, because that would be a backend (R-002). |
| R-104 | **UI performance budget**, measured in spike S1 and then in CI on the gallery: scrolling a `DataTable` with 2,000 rows and switching weeks in a `ScheduleGrid` stay at **60 fps** on a mid-range Android phone and on Linux (WebKitGTK); input delay ≤ 50 ms. `DataTable`, `DataList` and `ScheduleGrid` MUST virtualize long lists (draw only the visible rows). |
| R-105 | **Renderer review:** if R-104 or the memory and start-time budgets (9.2) cannot be met in the webview, we evaluate Dioxus Native for the failing platform before anything else. The renderer is re-checked at every Dioxus minor upgrade. |

### 3.2 Styling: **Tailwind CSS v4 + daisyUI 5 (standalone, no Node.js)**, wrapped by `theo-ui` (D-02)

- daisyUI 5 runs with the **Tailwind standalone CLI**, without Node.js or npm. You download
  `daisyui.mjs` and load it with `@plugin`.
- daisyUI has the layout parts we need: `drawer` + `menu` for the desktop **sidebar** and `dock` for
  the mobile **dock**. It also has `btn`, `input`, `fieldset`, `modal` (native `<dialog>`),
  `dropdown`, `tabs`, `toast`, `table` and `calendar` styles.
- It is CSS only, with no JS runtime.
- A **custom daisyUI theme** (`theo-light`, `theo-dark`) gives the neutral, slick **shadcn-style**
  look.
- Tailwind v4 scans our `.rs` sources (`@source`) and keeps only the classes we use.

**Rejected:**
- **Dioxus Components / shadcn ports:** they mean copy-pasting component sources, and the ecosystem
  is younger.
- **Plain hand-written CSS:** too slow to build a consistent design system.
- **SASS/LESS:** no gain over Tailwind v4, which has native CSS variables, nesting and layers.

### 3.3 One database wrapper: **`theo-db`** (D-03, D-04, D-07)

The app talks to **one API**. How you open the database decides the engine:

```rust
// Same `Db` type and the same methods in every case.
let db = Db::open(DbConfig::LocalFile    { path }).await?;                       // native → SQLite
let db = Db::open(DbConfig::LocalBrowser { name }).await?;                       // web    → IndexedDB
let db = Db::open(DbConfig::Cloud        { url, namespace, database }).await?;   // all    → SurrealDB server
let db = Db::open(DbConfig::Memory).await?;                                      // tests
```

Every record is encrypted before it reaches `theo-db`, so **the database never queries plaintext**.
All search, filter and sort runs on the device after decryption. A congregation has a few hundred
people and a few thousand records per year, so in-memory search is fast. The database only needs
to store versioned, encrypted records reliably.

| Config | Platform | Engine | Implementation |
|---|---|---|---|
| `LocalFile` | Windows, macOS, Linux, iOS, Android | **SQLite** (WAL mode) | `rusqlite` with `bundled` |
| `LocalBrowser` | Web | **IndexedDB** | **Default:** direct adapter on `web-sys`/`rexie` (adds almost 0 KB). **Alternative:** SurrealDB embedded with the `kv-indxdb` engine. Spike S3 compares size and reliability, then we pick one. The `Db` API does not change. |
| `Cloud` | All | **SurrealDB server** over `wss://` | `surrealdb` SDK with **only** the remote WS protocol (no embedded engine), or a thin JSON-RPC client if the SDK breaks the size budget (S3) |
| `Memory` | All | In memory | For tests and the UI gallery |

**Why direct IndexedDB is the default for the web:** the SurrealDB embedded engine adds several MB
of WASM, and its IndexedDB engine has had stability problems. Its query language brings no value on
ciphertext. If S3 shows it is small and stable enough, we can switch, because the API hides the
engine.

**Why SurrealDB for Cloud:**
- Record-level auth (`DEFINE ACCESS ... TYPE RECORD`) and row permissions let the app connect
  directly and safely, with no API layer to write.
- Live queries push changes to other devices.
- It is open source and self-hostable. The server uses BSL 1.1, which allows self-hosting. We do
  not redistribute it.

**`theo-db` also owns the SurrealDB setup.** There is no separate cloud repo:
- `theo-db/surreal/schema.surql`: schema, access rules, permissions, events. The server owner
  imports it (D-46, R-226); `docs/self-hosting.md` explains the setup, CORS and the proxy.
- `theo-db/deploy/`: example `docker-compose.yml` and `Caddyfile` with placeholders only (to do).

| ID | Requirement |
|---|---|
| R-201 | The mode MUST be chosen **at runtime per congregation** (Local or Cloud), at setup. |
| R-202 | Each engine MUST sit behind a **Cargo feature** (`sqlite`, `indexeddb`, `surreal-remote`, `memory`). A build only includes what it needs. Opening a config whose feature is off returns a clear error. |
| R-203 | All engines MUST pass the same **conformance test suite**. |
| R-204 | `theo-db` MUST only receive **encrypted envelopes** and the metadata in 5.1. This is enforced by types: `theo-db` does not depend on `theo-crypto` and cannot see plaintext types. |
| R-205 | Moving a congregation from Local to Cloud (or back) MUST work by exporting and importing envelopes. No re-encryption is needed. |
| R-206 | A future **Sync** mode (Local + Cloud, offline-first) SHOULD be possible without changing the envelope format. The `version` and tombstone fields exist for this. |

### 3.4 Cryptography stack (D-05)

Only well-known, pure-Rust, WASM-compatible crates. **No custom primitives.**

| Purpose | Algorithm | Crate (preferred → fallback) |
|---|---|---|
| Password → key | **Argon2id** (RFC 9106) | `argon2` (RustCrypto) |
| Key derivation | **HKDF-SHA-256** | `hkdf` + `sha2` |
| Data encryption (AEAD) | **XChaCha20-Poly1305**, 256-bit keys | `chacha20poly1305` |
| Hybrid post-quantum KEM | **X-Wing** (X25519 + **ML-KEM-768**, FIPS 203) | `libcrux-ml-kem` (formally verified) → RustCrypto `ml-kem` / `x-wing` |
| Hybrid post-quantum signatures | **ML-DSA-65** (FIPS 204) + **Ed25519** | `libcrux-ml-dsa` → RustCrypto `ml-dsa`; `ed25519-dalek` |
| Hashing / MAC | SHA-256, HMAC-SHA-256 | `sha2`, `hmac` |
| Randomness | OS CSPRNG / `crypto.getRandomValues` | `getrandom` (`wasm_js` backend on web) |
| Passphrase generation | EFF large wordlist (7,776 words) | wordlist compiled into `theo-crypto` |
| Password strength | zxcvbn | `zxcvbn` |
| Secret hygiene | zeroize on drop, constant-time compare | `zeroize`, `secrecy`, `subtle` |

The final choice between libcrux and RustCrypto for ML-KEM and ML-DSA depends on spike S4.

---

## 4. System architecture

```text
 ┌──────────────────────────────── theo-app (Dioxus, 1 crate, 6 platforms) ─────────────────────────┐
 │  Routes / screens / state (signals) / module UIs (M-01 … M-13)                                   │
 │        │ uses                         │ uses                                                     │
 │        ▼                              ▼                                                          │
 │  ┌──────────────┐            ┌─────────────────────────────────┐                                 │
 │  │   theo-ui    │            │            theo-core            │  domain models, eligibility,    │
 │  │ components + │            │  congregation/session lifecycle,│  permissions model, search,     │
 │  │ theme (CSS)  │            │  encrypt-before-store           │  conflict handling              │
 │  └──────────────┘            └──────┬────────────────┬─────────┘                                 │
 │                                     │ uses           │ uses (Db API, envelopes only)             │
 │                                     ▼                ▼                                           │
 │                              ┌──────────────┐  ┌──────────────────────────────────────────┐      │
 │                              │ theo-crypto  │  │ theo-db  (one API, engine by DbConfig)   │      │
 │                              │ KDF, AEAD,   │  │  sqlite │ indexeddb │ surreal-remote │ mem│      │
 │                              │ PQ KEM/sig   │  └────┬─────────┬───────────┬───────────────┘      │
 │                              └──────────────┘       │         │           │                      │
 └─────────────────────────────────────────────────────┼─────────┼───────────┼──────────────────────┘
                                                        ▼         ▼           ▼  wss:// (TLS 1.3, hybrid PQ key exchange)
                                                  SQLite file  IndexedDB   ┌──────────────────────────────┐
                                                  (native)     (browser)   │ Caddy (TLS, rate limits)     │
                                                                           │ SurrealDB (stock server)     │
                                                                           │ 1 database per congregation  │
                                                                           │ schema applied by the app    │
                                                                           └──────────────────────────────┘
```

**Write path:**
1. A UI event calls a `theo-core` use case.
2. The use case checks permissions and eligibility, and validates the object.
3. It serializes the object (CBOR) and pads it.
4. It encrypts it with the congregation key (AEAD, bound to the record identity).
5. It calls `Db::put(envelope)`. The engine stores the envelope.

**Read path:** `Db` returns envelopes. `theo-core` decrypts them, deserializes them and updates the
in-memory index. The UI signals then update.

| ID | Requirement |
|---|---|
| R-121 | `theo-core` and `theo-crypto` MUST NOT depend on Dioxus, `web-sys` or any async runtime. They MUST compile for `wasm32-unknown-unknown` and all native targets. (`theo-core` reaches IndexedDB only through `theo-db`, which uses `web-sys` in the browser; its own code uses no platform API.) |
| R-122 | Async APIs MUST NOT require `Send` futures on `wasm32`. |
| R-123 | Blocking work MUST NOT freeze the UI. On native, SQLite and Argon2 run on a blocking thread pool. On web, the UI shows a progress state during Argon2. A Web Worker MAY be used later. |
| R-124 | Decrypted data MUST stay in memory only. It is never written to disk, logs, caches or browser storage. |

---

## 5. Storage, access control and joining

### 5.1 What every engine stores (logical schema)

```text
vault_header                       (one per congregation; Cloud: readable only by full-access members)
  congregation_id   : 128-bit random
  format_version    : u16
  kdf               : { alg: "argon2id", m_kib, t, p, salt (16 B random) }
  wrapped_root      : envelope (root key under the congregation KEK)
  wrapped_recovery  : optional envelope (root key under the recovery key, R-311)

keyring                            (one row per key domain and version, 6.2)
  domain            : "schedule" | "people" | "reports" | "territories" | ... (plaintext)
  key_version       : u32
  public_keys       : X-Wing public key of the domain (for sealed submissions)
  wrapped_secret    : envelope (domain secret under the root key)

grant                              (Cloud only; readable only by its member)
  member            : account ID
  domain, key_version
  sealed_secret     : domain secret, encapsulated to the member's X-Wing public key

member_keys                        (Cloud only; public part readable by members, private part only by the owner)
  member            : account ID
  public_keys       : X-Wing + ML-DSA-65 + Ed25519 public keys
  wrapped_private   : envelope (private keys under the member's account KEK)

record
  congregation_id   : 128-bit
  collection        : module name in plaintext, e.g. "people", "midweek", "fs_report" (needed for server permissions, R-242)
  scope_id          : optional 128-bit random ID of a group or person (needed for "own"/"own group" rules, R-242)
  record_id         : 128-bit random (not UUIDv7: it leaks the creation time)
  version           : u64 (increments on every write; optimistic concurrency)
  updated_at        : i64, rounded to the minute (set by the server in Cloud mode)
  author            : account ID (Cloud only, set by the server)
  deleted           : bool (tombstone; the envelope is removed on delete)
  envelope          : bytes (section 6.4; says which domain and key version encrypted it)
```

Each collection belongs to exactly one key domain. The mapping is fixed in `theo-core` (for example
`fs_report` → `reports`).

### 5.2 `Db` API (in `theo-db`)

```rust
impl Db {
    pub async fn open(config: DbConfig) -> Result<Db, DbError>;
    pub async fn sign_up(&self, invite: InviteToken, username: &str, auth_key: AuthKey) -> Result<Session, DbError>; // Cloud only
    pub async fn sign_in(&self, username: &str, auth_key: AuthKey) -> Result<Session, DbError>;                      // Cloud only
    pub async fn provision(url: Url, owner: OwnerCredentials, congregation: NewCongregation) -> Result<(), DbError>; // Cloud only, R-228

    pub async fn read_header(&self) -> Result<Option<VaultHeader>, DbError>;
    pub async fn write_header(&self, header: &VaultHeader, expected_version: Option<u64>) -> Result<(), DbError>;
    pub async fn put(&self, rec: &EncryptedRecord, expected_version: Option<u64>) -> Result<u64, DbError>; // Err(Conflict) on mismatch
    pub async fn get(&self, collection: &Collection, id: RecordId) -> Result<Option<EncryptedRecord>, DbError>;
    pub async fn list(&self, collection: &Collection, since_version: u64) -> Result<Vec<EncryptedRecord>, DbError>;
    pub async fn delete(&self, collection: &Collection, id: RecordId, expected_version: u64) -> Result<(), DbError>; // tombstone
    pub async fn purge(&self, collection: &Collection, id: RecordId) -> Result<(), DbError>;                      // erasure, R-021
    pub fn subscribe(&self) -> Option<ChangeStream>; // Cloud: live query. Local: None.
}
```

The `Db` API speaks in envelopes and opaque keys only. `theo-core` builds the domain API on top.

### 5.3 Cloud mode on SurrealDB

| ID | Requirement |
|---|---|
| R-221 | **One SurrealDB database for all congregations of a server** (D-46, replaces "one database per congregation", which needed owner credentials in the app). Congregations are kept apart by table `PERMISSIONS` on membership: a signed-in account reads and writes only the congregations it is a member of. The schema is `SCHEMAFULL`, with the tables `meta`, `account`, `congregation`, `membership`, `vault_header`, `keyring`, `counter` and `item` (the records); `grant`, `member_keys`, `invite` and `audit` come with joining (5.6). Schema: `theo-db/surreal/schema.surql`. |
| R-222 | Sign-in MUST use `DEFINE ACCESS account ON DATABASE TYPE RECORD` with `SIGNUP` / `SIGNIN`. The value sent as "password" is the derived **auth key** (6.2), never the account password. The server stores `crypto::argon2::generate(auth_key)`. |
| R-223 | Every table MUST have `PERMISSIONS` based on the caller's active membership and role (section 5.5). Without a membership, a session can read nothing. |
| R-224 | Writes MUST use optimistic concurrency (`version` check). On a conflict, the client re-fetches, re-applies the change and retries. If a merge is not possible, the user decides. | A save sends its changes in **batches** (`Db::write_many`, up to 100 records): on SurrealDB one request and one transaction per batch, all or nothing, with one change-number update (2026-11-27). |
| R-225 | The server MUST sit behind a reverse proxy (Caddy). The proxy gives TLS 1.3 with hybrid post-quantum key exchange (`X25519MLKEM768`), rate limits on sign-in and sign-up, and request size limits. |
| R-226 | Schema changes MUST be versioned `.surql` files in `theo-db/surreal/`, written with `OVERWRITE` so a newer file upgrades in place. The **server owner** applies them with their own tools, through the server's `/sql` endpoint (D-46, `docs/self-hosting.md`); the app reads `meta:schema` and refuses a server whose version it does not know. |
| R-227 | Server-side `DEFINE EVENT`s write an **audit log** with metadata only: who changed which record, and when. **Done** (schema v2): table `audit`, written by events on `item`, `membership`, `invite`, `vault_header`, `keyring` and `grant`. Events run without permission checks, so no client can write, change or delete a line. The owner and full-access members read it in *Settings › Server log*. |
| R-228 | **No owner credentials in the app** (D-46, replaces "provisioning from the app"). The server owner sets the server up once (applies `schema.surql`, `docs/self-hosting.md`). The app only signs up and signs in ordinary accounts with record access, and keeps the session token in memory only. A Cloud congregation is created on the signed-in Cloud account's server; the wizard asks for no address. |

### 5.4 Search and querying

| ID | Requirement |
|---|---|
| R-231 | Search, filter and sort MUST run on the device, over decrypted data in memory. |
| R-232 | **Blind indexes** (HMAC-SHA-256 of normalized terms, with a key derived from the congregation key) MAY be added per field, on opt-in only. They leak equality between values, so each use MUST be documented. |

### 5.5 Roles and permissions

Access control has **two layers**, with different jobs:

| Layer | Protects against | Enforced by |
|---|---|---|
| **E2E encryption with key domains** | Server operator, database leaks, network attackers. Also members reading **domains** they hold no key for | Crypto in `theo-core` (6.2) |
| **Access control** (roles and permissions) | Members reading or changing **records** beyond their role *inside* a domain they hold, for example another group's reports | SurrealDB permissions (Cloud) + the UI (all modes) |

**Model** (first proposal; for v1 it is replaced by permissions per account, R-073 and `docs/model/m02-users-and-access.md`):
- A **permission** is `<module>.<action>` with a **scope**. Actions: `read`, `write`, `manage`.
  Scopes: `all`, `own_group`, `own`. Example: `fs_report.read@own_group` lets a field service
  group overseer read the reports of their group.
- A **role** is a named set of permissions. Admins can edit roles. The app ships **role templates**
  as a starting point: Admin, Coordinator, Secretary, Service overseer, Life and Ministry overseer,
  Public talk coordinator, Duties coordinator, Territory servant, Field service group overseer,
  Publisher.
- An **account** is a login. A **person** (M-01) is a member of the congregation. A membership
  links an account to a person and gives it roles. People without accounts are normal.
- **Privileges** (elder, ministerial servant, pioneer) are domain data on the person. They drive
  eligibility (R-010). They do not grant app permissions. Roles do.
- Each role also lists the **key domains** it can read. The app grants exactly those keys (6.2).
  The **Publisher** template, for example, reads `schedule` only. It can *submit* to `reports` and
  `people` with sealed records (R-327) without being able to read those domains.

| ID | Requirement |
|---|---|
| R-241 | In Cloud mode, the **server MUST enforce read and write permissions** per collection and scope. A member who knows the congregation password still cannot download collections that their role does not allow. | **Done for writes, per collection** (schema v3): each membership lists the collections it may write (`writes`), set only by managers from the member's permissions (`theo_core::invites::writes_for`); `item` create and update check it (`fn::can_write`). Reads are separated by keys (R-247). Still to do: rules per record (`own`, `own_group`) with `scope_id`. |
| R-242 | To make R-241 possible, records carry `collection` in plaintext and an optional opaque `scope_id` (5.1). This is a deliberate metadata trade-off (7.3). Names and content stay encrypted. |
| R-243 | The server sets `author` and `updated_at` itself (`VALUE $auth.id`, `time::now()`), so clients cannot fake them. |
| R-244 | In Local mode, the single user has full rights. Roles still exist in the data, ready for a move to Cloud, but are not enforced. |
| R-245 | The UI hides or disables actions that the user's permissions do not allow. It uses the same permission model from `theo-core` (one source of truth). |
| R-246 | **Removing a member, or taking away a role:** the admin revokes the membership or role, and the server denies access at once. The admin's app then **rotates the key domains** that member held. New data uses the new key version, which is granted only to the remaining holders. If the member had full access, the app also asks for a **new congregation password**. The UI explains that data already on the removed person's device cannot be called back. | **Done** (`AppState::remove_member`): the server drops the membership and the grants in one transaction; the app makes new versions of the domains the member held and grants them to the remaining members; for a full-access member it also replaces the root key and the congregation password (`Store::rotate_root`), and grants the new root key to the remaining full-access members. | **Also** (2026-11-27): deleting a person, or marking them moved away, is refused while they still have an account in a Cloud congregation (the server knows nothing of the people list, so they would keep access); the admin removes the account first. An open invite of that person is cancelled on the server. |
| R-247 | **Cryptographic read separation is part of v1** (D-12). Each key domain has its own key. A member receives only the domain keys of their roles. A member without the `reports` key cannot decrypt reports, even if the server leaks them. |
| R-248 | Changes to keys (grants, rotation) happen on the device of a full-access member, because only such a device holds the keys. The app MUST do them automatically when an admin changes roles. If the admin is offline, the change waits until their app is online. | **Done when permissions are saved** (`AppState::sync_member`): new domains are granted, lost domains get new versions. Taking full access away is refused there: it needs a new congregation password, so it is done by removing the account and inviting again. |

### 5.6 Joining a Cloud congregation

There are two kinds of invite. Both start the same way.

```text
Admin (in app)                          New user                                   SurrealDB
──────────────                          ────────                                   ─────────
1. Create invite: pick the person (M-01),
   the roles, expiry (7 days), single use.
   App makes a random 256-bit token T.
   Member invite only: app wraps the role's
   domain keys under HKDF(T) = "invite bundle". ─────────────────────────────────► stores SHA-256(T) + bundle
2. Send the link privately:
   https://<app-host>/join#s=<server>&ns=<ns>&db=<db>&t=<T>
                                        3. Opens the link (web, or the native app
                                           through universal/app links).
                                        4. Picks username + account password.
                                           App derives auth_key and creates
                                           the member's PQ keypairs.     ─────────► SIGNUP checks T: exists, not expired,
                                                                                     not used. Creates account + membership
                                                                                     linked to the person. Marks T used.
MEMBER INVITE (for example publishers)
                                        5. App unwraps the bundle with T, turns it
                                           into grants for the member's own keys. ──► stores grants, deletes the bundle
                                           Done: no congregation password needed.

FULL-ACCESS INVITE (for example the coordinator or secretary)
3b. Tell the congregation password
    in person (never in the link).
                                        5. Types the congregation password.
                                           App unwraps the root key and grants
                                           itself all domain keys.         ─────────► stores grants
```

| ID | Requirement |
|---|---|
| R-251 | Invite data MUST be in the URL **fragment** (`#...`), so web hosts never see it in their logs. | **Done:** `/join#s=<server>&t=<token>` (`ns`/`db` only when not `theo`); the web app removes the fragment from the address bar once read. |
| R-252 | The invite link MUST NOT contain the congregation password or the root key. A member-invite link unlocks only the domain keys of that invite's roles, so it MUST be sent privately (in person, or in a private message to that person). |
| R-253 | Invites MUST be single-use and expire (default 7 days). The server stores only the token hash. An admin can revoke an open invite, and the bundle is then deleted. | **Done:** the server stores `SHA-256(proof)` as the invite id, where `proof = HKDF(T)`. The person record keeps only that id, never the link: every member who reads people would otherwise see it. |
| R-254 | An admin MAY require approval. The invite then has no bundle, and the grants are made when an admin approves (R-248). |
| R-255 | If a member sees "invite already used", the app tells them to contact an admin. The admin revokes that membership and rotates the affected domains (R-246). |
| R-256 | The congregation password works only for memberships with **full access**. The server lets only those memberships read `vault_header` (R-223). | **Done:** `vault_header` is readable only by the `owner` and `full` roles. |
| R-257 | A member who forgets their **account password** loses only their account, not data. An admin sends a new invite for the same person. |

---

## 6. Cryptography specification

### 6.1 Where "post-quantum" applies

- **Symmetric crypto is already quantum-resistant.** Grover's algorithm only halves the security
  of a key. A 256-bit XChaCha20 key still gives about 128-bit security against a quantum attacker.
  Argon2id, HKDF and SHA-256 are in the same position.
- **Public-key crypto is what quantum computers break** (X25519, Ed25519, RSA). Wherever we use
  public-key crypto, we use **hybrid** constructions: classical + NIST PQC (ML-KEM-768,
  ML-DSA-65). Security then holds as long as *either* part is unbroken.
- Post-quantum public-key crypto is used **from v1 (phase 2)**:
  - **X-Wing** (X25519 + ML-KEM-768) gives key domains to members (grants).
  - It also lets members submit sealed records to domains they cannot read (R-327).
  - Phase 4 adds hybrid **signatures** (ML-DSA-65 + Ed25519).

### 6.2 Secrets and key hierarchy

| Secret | Who knows it | Used for | What the server sees |
|---|---|---|---|
| **Congregation password** | The Local user; in Cloud, only **full-access** members (shared in person) | Unlocks the **root key**, which unlocks every key domain | Only the salt and the wrapped root key |
| **Account password** | One user (Cloud only) | Sign-in; unlocks the member's personal keys, and through their grants, their domain keys | Only `argon2(auth_key)` and the wrapped personal keys |

```text
CONGREGATION ROOT  (Local and Cloud)
congregation password ──Argon2id(salt_c: 16 B random)──► congregation_kek   (never stored)
   └── unwraps ──► root_key  (32 B random)
                     └── unwraps the KEYRING: one entry per key domain and key version
                           domain "schedule"    meetings, duties, public talks, public witnessing, calendar
                           domain "people"      contact details, addresses, privileges, notes
                           domain "reports"     field service reports, attendance
                           domain "territories" territory cards, boundaries, assignments
                           (final list in the M-02 modeling session)
                         each domain = 32 B secret ──HKDF──► record_key, blind_index_key, X-Wing keypair

ACCOUNT  (Cloud only, one per user)
account password ──Argon2id(salt_a)──► account_master   (never stored)
   ├──HKDF "theo/v1/auth"────────► auth_key     → SurrealDB SIGNIN (server stores argon2(auth_key))
   └──HKDF "theo/v1/account-kek"─► account_kek  → unwraps the member's personal keys
                                                  (X-Wing, ML-DSA-65 + Ed25519)
salt_a = SHA-256("theo/v1/auth-salt" ‖ server_origin ‖ namespace ‖ database ‖ normalized_username)

GRANTS  (Cloud)
for each domain that the member's roles can read:
   domain secret ──X-Wing encapsulate to member's public key──► grant row (only that member can read it)
```

- **Day-to-day sign-in** in Cloud mode needs only the account password, on any device.
  - It unwraps the personal keys, then the grants, then the member's domain keys.
  - Full-access members hold a grant of the root key itself (D-48), which unwraps every domain.
    They need the congregation password only to join, or to recover.
- HKDF is one-way. The server knows `auth_key`, but it cannot compute `account_kek` from it.
- `salt_a` is deterministic, because the client needs it before sign-in. Bitwarden uses the same
  approach. `salt_c` is random and stored in `vault_header`.
- **Changing the congregation password** re-wraps `root_key` only.
- **Rotating a domain** creates a new key version. New writes use it. Old records MAY be
  re-encrypted in the background.

| ID | Requirement |
|---|---|
| R-316 | Every key domain MUST be versioned. Readers keep old versions, so they can still read old records. |
| R-317 | Because the server stores the wrapped personal keys, a malicious operator could try account passwords offline. Argon2id plus R-315 makes that expensive. The account password protects only that member's domains. |

| ID | Requirement |
|---|---|
| R-314 | The app MUST **generate** the congregation password by default, as a 6-word passphrase from the EFF wordlist (about 77 bits). The admin MAY choose their own. It MUST have at least 6 characters, an uppercase letter, a lowercase letter, a number and a symbol (decided 2026-11-17); the strength meter is shown as advice. ⚠️ Six characters are weak against offline guessing if encrypted data leaks; a minimum of 10–12 characters is recommended (to decide). **Why:** the server stores the salt and the wrapped key, so a malicious operator could try passwords offline. Argon2id plus a strong passphrase makes that infeasible. | **Generator done** (2026-11-27, `theo_crypto::passphrase`): 6 words of the EFF large list (7,776 words, CC BY 3.0 US, attribution in the module) chosen with the OS CSPRNG by rejection sampling, ≈ 77.5 bits. It replaced a demo generator (68 words, not cryptographic, ≈ 36 bits). |
| R-315 | Account passwords MUST reach zxcvbn score 3 or more. | **Done** (2026-11-27): zxcvbn 3 (`theo-app/src/password.rs`), with the username and name as extra weak words. ⚠️ It adds about 0.8 MB (gzip) to the web app (see 9, size budgets). |

### 6.3 Argon2id parameters

| ID | Requirement |
|---|---|
| R-301 | Default: the RFC 9106 second recommended option, **m = 64 MiB, t = 3, p = 4**. Spike S4 checks this on web (single-threaded WASM) and on low-end Android. Target unlock time ≤ 3 s. Parameters MUST NOT go below the OWASP minimum (m = 19 MiB, t = 2, p = 1). |
| R-302 | Parameters MUST be stored with each salt (`vault_header`; account parameters are fixed per `format_version`), so they can be raised later. |

### 6.4 Encrypted envelope format (versioned, algorithm-agile)

```text
envelope  = magic "TH" (2 B) | format (1 B, =0x01) | suite (1 B) | domain_id (1 B) | key_version (4 B)
            | [suite 0x02 only: recipients] | nonce (24 B) | ciphertext ‖ tag (16 B)
suite 0x01 = domain-key encryption (XChaCha20-Poly1305, with the domain's record key)
suite 0x02 = sealed:      random content key, X-Wing-encapsulated to each recipient
                          (the domain's public key + the author's own public key)
AAD       = "theo/v1/record" ‖ congregation_id ‖ collection ‖ scope_id ‖ record_id ‖ version
            ‖ suite ‖ domain_id ‖ key_version
plaintext = pad_padme( CBOR(schema_version, payload) )
```

Implemented in `theo-crypto` (2026-11-25; module `envelope`, with `vault`, `keyring`, `account`, `grant`, `sign`):

- `recipients = count (1, ≥ 1) | count × ( key_id (8) | X-Wing ciphertext (1120) | wrapped content key (48) )`.
  - `key_id` is the first 8 bytes of `SHA-256("theo/v1/key-id" ‖ public key)`.
  - The wrapping key is `HKDF(shared secret, "theo/v1/seal")`.
- In the AAD, strings are length-prefixed (4 B LE). The trailing `suite ‖ domain_id ‖ key_version` is the whole envelope header, including the recipients.
- Padding is `length (4 B LE) | CBOR bytes | zeros`, up to the Padmé size. The caller does the CBOR encoding.
- Vault header, keyring rows, wrapped personal keys and grants each have their own magic (`THVH`, none, `THPK`, `THGR`) and a format byte. Each is bound to the congregation, and where it applies to the member, domain and key version.
- The fuzz target is in `theo-crypto/fuzz` (R-308).

| ID | Requirement |
|---|---|
| R-303 | Every encryption MUST use a fresh random 24-byte nonce. |
| R-304 | The AAD MUST bind the ciphertext to its congregation, collection, scope, record ID, version, key domain and key version. The server cannot then move records between rows, collections, scopes, versions or domains without detection. |
| R-305 | Plaintext SHOULD be padded (Padmé) to hide exact sizes. |
| R-306 | Serialization MUST be self-describing and able to evolve: CBOR. Implemented (2026-11-26) with `ciborium` over the models' serde form, field names as keys: `minicbor-serde` was tried and turns JSON `null` into an empty array, which loses `None`. |
| R-307 | Unknown `format` or `suite` values MUST fail closed, with a clear error. |
| R-308 | Envelope parsing MUST be fuzz-tested (`cargo-fuzz`). |

### 6.5 Key management on the device

| ID | Requirement |
|---|---|
| R-309 | Key material MUST be held in `Zeroizing`/`SecretBox` types, and wiped on lock, logout and drop. |
| R-310 | **Auto-lock** after a configurable idle time (default 5 min), and when a mobile app goes to the background (default on). Locking drops all keys and all decrypted data. |
| R-311 | **Optional recovery kit.** At setup, the admin MAY create a 256-bit recovery key, shown once as 24 words or a QR code. It wraps `root_key` a second time. Only the user holds it. It is off by default, and the UI explains the trade-off. |
| R-312 | **Biometric unlock** (replaces "remember on this device", 2026-11-16). After a password unlock, the user MAY turn on biometric unlock per congregation and per device. A key that unwraps the congregation's keys is kept in secure hardware and released only after a biometric check: **Web:** WebAuthn passkey with the PRF extension (the browser stores only a key wrapped by the PRF output; nothing usable without the authenticator). **Windows:** Windows Hello. **macOS / iOS:** Keychain item with biometry access control (Touch ID, Face ID). **Android:** Keystore key bound to BiometricPrompt. **Linux:** not available; password only. Off by default. Turning it off, changing the congregation password or rotating keys deletes the stored key. | **Done on the web** (2026-11-26, `platform::passkey_register`/`passkey_prf`, `theo_crypto::device`): the passkey's PRF output → HKDF → seals the root key of a Local congregation; a browser or authenticator without PRF is refused (a passkey that only proves who you are would not protect the key). Cloud congregations need no passkey: they open with the account. Kept on a password change (the root key does not change; R-246 rotation does not apply to Local). The apps (Windows Hello, Keychain, Android Keystore) are still to do. |
| R-313 | The app MUST show a clear, unskippable warning at setup: no one can recover a lost congregation password. |

### 6.6 Post-quantum features

| ID | Phase | Requirement |
|---|---|---|
| R-321 | 2 | **Key domains and grants** (R-247): domain secrets are encapsulated with X-Wing to each member's public key. (Was phase 4 in v0.2.) |
| R-322 | 2 | **Sign in anywhere with the account password:** this follows from R-321. (Was phase 4 in v0.2.) |
| R-323 | 4 | **Signed records and manifest:** hybrid ML-DSA-65 + Ed25519 signatures prove who wrote what. They also detect a server that deletes records or rolls them back, which AEAD alone does not detect. |
| R-327 | 2 | **Sealed submissions** (suite 0x02): a member can write a record into a domain they cannot read. Examples: their own field service report into `reports`, their own absence, or a change request for their own contact details into `people`. Readers of the domain and the author can decrypt it. Nobody else can. |

---

## 7. Security requirements and threat model

### 7.1 Attackers we defend against

| Attacker | Protection |
|---|---|
| Cloud server operator, or a leaked database dump | Only ciphertext plus the metadata in 7.3. The auth key cannot decrypt anything. |
| Network attacker | TLS 1.3 with hybrid PQ key exchange. On top of that, content is E2E encrypted. |
| A member trying to see more than their role allows | No key for domains outside their roles (R-247). Server-side permissions inside a domain (R-241). |
| A removed member | Membership revoked on the server, and their domains rotated (R-246). |
| Stolen or lost device, while locked | Data at rest is encrypted. Keys exist only after unlock. |
| Malicious server tampering | AEAD with AAD (R-304). Rollback and deletion detection comes in phase 4 (R-323). |
| "Harvest now, decrypt later" quantum attacker | 256-bit symmetric keys and hybrid PQ public-key crypto. |

### 7.2 Out of scope (stated honestly)

- **Malware on an unlocked device.** No app can defend against a compromised OS.
- **Record-level rules inside a domain.** Key domains separate members cryptographically. Finer
  rules *inside* a domain still rely on the server applying its permissions (R-241). Examples are
  "own group only" or "own record only". A malicious server operator could break those finer rules
  for a member who already holds that domain's key. Splitting a domain further (for example one
  `reports` key per field service group) is possible later, if needed.
- **A member's own copies.** A removed member keeps whatever they already decrypted on their device.
- **Web delivery risk.** The web build is only as trustworthy as its host. A hacked host could serve
  modified WASM that captures passwords. Mitigations: strict CSP, Subresource Integrity, and
  reproducible builds with published hashes, which a public repo makes possible. The docs MUST
  point users to the native apps for the highest assurance.
- **Weak passwords.** Reduced by R-314 and R-315.

### 7.3 Metadata that the storage layer can see

- Congregation ID, record IDs, versions, coarse timestamps, padded sizes, tombstones.
- **Collection names**, and so the number of records per module (for example how many field service
  reports exist in a month).
- **Scope IDs** (random, not names). Key domain and key version of each record.
- Cloud only: account usernames, memberships with their roles, which member holds which domain
  (grants), authorship of each change (audit log), invite hashes.
- Outside services: the **tile provider** sees which map areas are viewed (R-045). **jw.org** sees
  which publication issues and languages are downloaded. Neither sees congregation data.

Usernames SHOULD NOT be real names. The UI suggests a nickname or e-mail-like handle, and the real
name stays in the encrypted person record.

### 7.4 Security requirements for the app

| ID | Requirement |
|---|---|
| R-331 | The web build MUST ship a strict CSP: `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; base-uri 'none'; form-action 'none'`. **`img-src`:** `'self' data: blob:` plus the tile hosts. The public build allows `https:`, because the provider is configurable (R-043). **`connect-src`:** `'self'`, the jw.org download hosts (S8: `b.jw-cdn.org` for the links, which allows browsers, and the `*.jw-cdn.org` file hosts, which do not, so the web falls back to picking the file), and the SurrealDB server. The public build cannot know the user's server in advance, so it allows `https:` (the app calls SurrealDB with HTTPS requests, not WebSocket, D-47). A self-hosted build (the `theo-db/deploy` Caddy example) lists exact hosts. Spike S5 records any extra exception that Dioxus needs. |
| R-332 | Hosts that can set headers MUST send CSP as a header, plus HSTS, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `frame-ancestors 'none'` and a deny-all `Permissions-Policy`. On GitHub Pages, which cannot set headers, the CSP goes in a `<meta>` tag. Map tile images override the referrer policy with `referrerpolicy="strict-origin"`, because the OSM policy requires a Referer (R-041). |
| R-333 | Logs (`tracing`) MUST NEVER contain secrets, plaintext, usernames or record content. A log redaction test enforces this. |
| R-334 | All repos MUST run `cargo-deny` (advisories, licences, banned crates, duplicate versions) and `cargo-audit` in CI. |
| R-335 | `theo-crypto` MUST use `#![forbid(unsafe_code)]` and test every primitive against official test vectors (KATs). |
| R-336 | A third-party crypto review SHOULD happen before a 1.0 release. |
| R-337 | Release artifacts MUST be signed, with build provenance (GitHub artifact attestations). Builds SHOULD be reproducible. |

---

## 8. UI and design system

### 8.1 Layout

| Screen width | Navigation | Notes |
|---|---|---|
| `< 768px` (phones) | **Bottom dock** (daisyUI `dock`, max 5 items: for example Home, Meetings, Duties, Field service, More) + top app bar | Respect `env(safe-area-inset-*)`. Touch targets ≥ 44×44 px. |
| `768–1023px` (tablets) | **Collapsed sidebar** (icon rail) that expands as a drawer | |
| `≥ 1024px` (desktop) | **Full sidebar** (daisyUI `drawer` + `menu`), collapsible, grouped by module | |

| ID | Requirement |
|---|---|
| R-401 | One `AppShell` component in `theo-ui` MUST own this responsive behaviour. Screens never build their own navigation. |
| R-402 | Mobile-first CSS: base styles target phones, and `md:` / `lg:` add the larger layouts. |
| R-403 | All screens MUST work from 320px to 2560px wide, with no horizontal scrolling. Wide tables (schedules) switch to a card or list layout on phones. |
| R-404 | Navigation entries MUST follow permissions (R-245). A user only sees the modules they can use. |
| R-405 | A member with only the Publisher role gets a **simple home screen**: my next assignments, my absences, my report, this week's schedules. Large text and few choices, so less experienced users can use it. |

### 8.2 Component library (`theo-ui`)

| ID | Requirement |
|---|---|
| R-411 | All UI building blocks MUST come from `theo-ui` as typed Dioxus components with props (enums for variants and sizes, not free-form class strings). |
| R-412 | `theo-app` MUST NOT use raw Tailwind/daisyUI classes or inline styles. A CI check fails on `class:` or `style:` in `theo-app/src`, with no allowlist (8.4, R-431). |
| R-413 | v1 component set. **Layout:** `AppShell`, `Sidebar`, `Dock`, `TopBar`, `Page`, `PageHeader`, `Stack`, `Grid`, `Card`, `Divider`. **Inputs:** `Button`, `IconButton`, `Input`, `PasswordInput` (with strength meter), `PassphraseDisplay`, `TextArea`, `Select`, `Combobox` (search people), `Checkbox`, `Switch`, `Radio`, `DatePicker`, `WeekPicker`, `Field` (label + help + error), `Form`. **Feedback:** `Alert`, `Toast`, `Badge`, `Spinner`, `Skeleton`, `Progress`, `EmptyState`. **Overlay:** `Modal`, `ConfirmDialog`, `Drawer`, `Dropdown`, `Menu`, `Tooltip`. **Data:** `Table`, `List`, `Tabs`, `Avatar`, `Calendar`, `ScheduleGrid` (week × part × person), `MapView` (R-046), `FileDrop` (EPUB, GeoJSON, KML import). **Patterns:** the page templates and pattern components in 8.4. |
| R-414 | `theo-ui` MUST ship a **gallery** example app that shows every component in every variant, in light and dark themes. |
| R-415 | Themes: `theo-light`, `theo-dark` and "system", through daisyUI theme variables. Design tokens (colours, radius, spacing, font sizes) are defined once in `theo-ui/assets/theme.css`. |
| R-416 | Fonts: the **system font stack** only. No web fonts. |
| R-417 | Icons: **Lucide** (ISC licence) as Rust SVG components kept in `theo-ui/src/icon.rs` (no icon crate, so icons do not tie the app to one Dioxus version). Only the icons we use are compiled in. |
| R-418 | Accessibility: **WCAG 2.2 AA**. Keyboard navigation, visible focus, ARIA roles on custom widgets, contrast ≥ 4.5:1, `prefers-reduced-motion`, `prefers-color-scheme`. |
| R-419 | Form validation lives in `theo-core` (one source of rules). `Field` shows errors the same way everywhere. |
| R-420 | **Print styles:** schedule pages MUST print cleanly on A4 and Letter with `@media print` (M-13). PDF export is decided in spike S6. |

### 8.3 CSS toolchain

- The Tailwind CSS v4 **standalone CLI** and `daisyui.mjs` are pinned by version and checksum. No
  Node.js or npm.
- `dx` builds `tailwind.css` automatically. `theo-ui` exports its CSS as a Dioxus `asset!()`, so the
  app includes it once.
- `@source` points at the `theo-ui` `.rs` files only, because `theo-app` uses no classes (R-412).
  Unused classes are removed.

### 8.4 UI consistency rules (D-16)

**Goal:** a menu, form, button, list, dialog or message looks and behaves **the same on every page
and in every module**. Screens put together `theo-ui` components; they never style or rebuild
them. If a screen needs something new, it is added to `theo-ui` first, and every screen gets it.

**One component per pattern.** Each UI pattern has exactly one component. Screens MUST use it:

| Pattern | The only component allowed | What it fixes for every screen |
|---|---|---|
| Page layout | `ListPage`, `DetailPage`, `FormPage`, `SchedulePage`, `DashboardPage` | Header, title, breadcrumbs, primary action place, content width, padding |
| Navigation | `AppShell` (sidebar / rail / dock) | Order, icons, active state, permission filtering (R-404) |
| Actions on a record or row | `ActionMenu` | Same trigger (⋮), same position, same order, destructive actions last and in red |
| Several selected rows | `BulkActionBar` | Same place and behaviour in every list |
| Forms | `Form` + `Field` + input components | Layout, labels, help, errors, required mark, buttons, saving state |
| Lists and tables | `DataTable` / `DataList` | Sorting, filtering, search, paging, row actions, card layout on phones |
| Confirmation | `ConfirmDialog` | Text pattern, button order, destructive style |
| Messages | `Toast` (results), `Alert` (page-level), `Field` error (input-level) | Position, duration, colours, icons |
| Data states | `Skeleton`, `EmptyState`, `ErrorState`, `LockedState` | Loading, empty, error with retry, locked/offline look the same everywhere |
| People and dates | `PersonChip`, `PersonPicker`, `DateText`, `WeekText`, `DurationText` | One way to show and pick people, dates, weeks and durations |

**Requirements:**

| ID | Requirement |
|---|---|
| R-421 | Every screen MUST be built from one of the **page templates** above. Templates have named slots (header, filters, content, aside, footer actions). Screens fill slots; they do not change the layout. |
| R-422 | **Actions vocabulary:** `theo-ui` has one `Action` catalogue (`Save`, `Cancel`, `Edit`, `Delete`, `Add`, `Publish`, `Export`, `Print`, …). Each action has one label (i18n key), one icon and one style. Screens use catalogue actions, so "Delete" is always the same word, icon, colour and place. |
| R-423 | **Button hierarchy:** at most **one primary** button per screen or dialog. Then secondary and ghost buttons. Destructive actions always use the destructive style and always open a `ConfirmDialog`. |
| R-424 | **Button order and place:** the same everywhere. Larger screens: actions at the bottom right of forms and dialogs, primary last, with a minimum width. Phones: actions full width; on **edit pages** the title sits in a sticky bar with a back arrow (the way to cancel) and Save is a round floating button above the dock (2026-11-17). `theo-ui` decides this (`Page` with `back`, `Form` with `floating_save`), not the screen. |
| R-425 | **Form behaviour** is owned by `Form`: label above the input, help text below, error below in the error colour, `*` for required fields, validation on leaving a field and on submit, focus moves to the first error, Enter submits, buttons disabled with a spinner while saving, and a warning before leaving with unsaved changes. |
| R-426 | **Feedback:** success is a `Toast` (same corner, same duration). Errors in an input are shown in its `Field`. Page errors use `Alert` with a retry action. Native browser `alert()`/`confirm()` are never used. |
| R-427 | **Data display:** dates, times, weeks, durations, numbers and names MUST use the shared formatters and components (locale-aware). A person is always shown with `PersonChip` (same name order, same avatar style). |
| R-428 | **Icons:** one icon per concept, through an `Icon` enum in `theo-ui` (`Icon::Edit`, `Icon::Absence`, …). `theo-app` MUST NOT import icon crates directly. |
| R-429 | **Texts:** shared labels use common i18n keys (`common.save`, `common.cancel`). A screen MUST NOT define its own text for a shared action. |
| R-430 | **Closed components:** `theo-ui` components MUST NOT accept a free `class` or `style` prop. Variants are enums. A one-off override is impossible by design. |
| R-431 | **No local UI in `theo-app`:** in `rsx!`, `theo-app` MUST NOT use `class:`, `style:` or raw interactive or layout HTML elements (`button`, `input`, `select`, `textarea`, `form`, `a`, `table`, `dialog`, `ul`, `div` with layout). It uses only `theo-ui` components. |
| R-432 | **New patterns go to `theo-ui` first.** A pull request that needs a new component or variant adds it to `theo-ui` with a gallery entry (R-414), docs and an accessibility check. Then `theo-app` uses it. |
| R-433 | **Spacing and sizes** come only from design tokens (R-415). Components use the tokens; screens never set spacing. |
| R-434 | **Enforcement in CI:** (1) a lint step (an `xtask` in `theo-app` that parses the `rsx!` sources) fails on anything R-431 forbids; (2) **visual regression tests**: the `theo-ui` gallery and key screens are screenshotted at 375, 768 and 1440 px in light and dark themes, and compared with approved images; (3) accessibility checks on the gallery. |
| R-436 | **Lists are cards, not tables** (`RecordCard` in a grid), so they work on phones. Filters use `FilterBar`: search, then one menu per filter on tablets and desktops, or one "Filters" sheet on phones (the button shows how many filters are changed; there are no chips under it). Overlays use `Dialog` (a bottom sheet on phones, centred on larger screens). Menus (`MenuButton`) are dropdowns on larger screens and bottom sheets on phones. Detail pages use `Split`: the form on the left, related records (`RowList`) on the right; choosing several records uses `PickList` in a `Dialog`. |
| R-437 | **Web basics:** the page has `lang` (following the user's language), a meta description, a `main` landmark on every page, `robots.txt`, and a source map for each JavaScript file (added by `scripts/web-postbuild.py`). |
| R-435 | The pull-request template has a short UI checklist: page template used, catalogue actions used, all data states handled (loading, empty, error), checked on phone and desktop. |

---

## 9. Platforms, performance and size budgets

### 9.1 Platform matrix

| Platform | Renderer | Local engine | Min. version (to confirm in S1) | Package |
|---|---|---|---|---|
| Web | Browser DOM (WASM) | IndexedDB | Last 2 versions of Chrome, Firefox, Safari, Edge | Static files (GitHub Pages, or self-hosted with Caddy) |
| Windows | WebView2 | SQLite | Windows 10 1809+ | MSI / MSIX |
| macOS | WKWebView | SQLite | macOS 12+ | `.app` / DMG (universal) |
| Linux | WebKitGTK | SQLite | Current Ubuntu LTS, Fedora | AppImage, `.deb`, Flatpak |
| iOS | WKWebView | SQLite | iOS 16+ | App Store / TestFlight |
| Android | Android WebView | SQLite | Android 8 (API 26)+ | APK / AAB (arm64-v8a, x86_64) |

### 9.2 Budgets (CI fails when a budget is exceeded; calibrate after spike S1)

| Metric | Budget |
|---|---|
| Web: main `.wasm` (brotli) | ≤ 800 KB (stretch: 500 KB) |
| Web: CSS (brotli) | ≤ 40 KB |
| Web: first render, mid-range phone on 4G | ≤ 2 s |
| Desktop installer | ≤ 15 MB |
| Android APK per ABI | ≤ 15 MB |
| iOS app download | ≤ 20 MB |
| Unlock (Argon2id), mid-range device | ≤ 1 s native, ≤ 3 s web |
| Cold start to lock screen (desktop) | ≤ 1 s |
| Decrypt and index a full congregation (300 people, 5 years of history) | ≤ 1 s native, ≤ 2 s web |
| Idle memory (desktop, unlocked, same data set) | ≤ 150 MB |

### 9.3 Release profile (all crates)

```toml
[profile.release]
opt-level = "z"        # size first; spike S1 compares "s" against "z"
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true

# Web: strip would remove the custom sections wasm-bindgen needs (found 2026-11-16).
[profile.wasm-release]
inherits = "release"
strip = false
```

The web release also runs `wasm-opt -Oz` (done by `dx bundle`). Hosts serve brotli pre-compressed
assets.

---

## 10. Repository and dependency management

### 10.1 One repository, several crates (D-25)

Everything lives in **one public repository**, `theo-manager`, with one Cargo workspace. The crates
keep the boundaries below, so audit-critical code stays apart from fast-moving feature code, but
they share one history, one CI and one release. (Until 2026-11-17 the plan was one repository per
crate, D-06; it was replaced because one person maintains the project and changes usually touch
several crates at once.)

| Crate | Type | Contents | Depends on | Status |
|---|---|---|---|---|
| `theo-crypto` | lib | KDF, AEAD, envelopes, hybrid PQ KEM and signatures, key hierarchy, passphrases, zeroization | external crates only | Planned |
| `theo-core` | lib | Domain models for M-01 to M-13, eligibility, permission model, key domains and grants, use cases, session and lock lifecycle, search, conflict handling, jw.org EPUB parser (parsing only, no network) | `theo-crypto`, `theo-db` | In use: models and rules of every module so far (M-01 to M-12, M-14, M-15), the collection → key domain map (`collections.rs`), the encrypted `Store` of a congregation on `theo-db` (`store.rs`) and the synthetic demo congregation (`demo.rs`). |
| `theo-db` | lib | **The single database wrapper**: `Db` API, engines (`sqlite`, `indexeddb`, `surreal-remote`, `memory`), conformance suite, SurrealDB migrations (`surreal/`), deployment examples (`deploy/`) | external crates only | In use: `Db` API; memory, SQLite, IndexedDB and SurrealDB engines; conformance suite (2026-11-26). |
| `theo-ui` | lib | Dioxus components, `AppShell`, theme CSS, icons, gallery example | `dioxus` only (no domain knowledge) | In use |
| `theo-app` | bin | Routes, module screens, wiring, network fetches (EPUB downloads, map tiles), `Dioxus.toml`, platform configs | `theo-core`, `theo-db`, `theo-ui` | In use: Local congregations are stored encrypted on the device, Cloud congregations encrypted on the account's SurrealDB server; only the demo is an in-memory mock |

```text
theo-app ──► theo-ui
    ├──────► theo-core ──► theo-crypto
    │            └───────► theo-db
    └──────► theo-db      (only to choose DbConfig at startup)
```

**Rules of the graph:**
- No cycles.
- `theo-db` never depends on `theo-crypto` or `theo-core`. It handles envelopes only (R-204).
- `theo-ui` never depends on `theo-core`. It shows data, it does not own it.

**Why there is no `theo-cloud` crate:** the SurrealDB schema belongs to the `surreal-remote`
engine. Both change together, so they live together in `theo-db`. The app applies the schema
itself (R-228), so there are no deployment scripts to maintain.

### 10.2 Versions and dependencies

| ID | Requirement |
|---|---|
| R-501 | The app follows **SemVer**. A release is a GitHub release with a tag `vX.Y.Z` on `main`; the release workflow builds and publishes it (R-516). |
| R-502 | Crates depend on each other by **path** inside the workspace. Publishing to crates.io MAY come later. |
| R-503 | (removed: `cargo-semver-checks` was only needed for separately released crates.) |
| R-504 | The workspace commits its `Cargo.lock`. |
| R-505 | Dependency updates are automated with Dependabot (`.github/dependabot.yml`). Shared crates (`dioxus*`) are grouped. |
| R-506 | `rust-toolchain.toml` pins one stable Rust version for local builds and CI. That version is also the MSRV (minimum supported Rust version). |
| R-516 | **Release workflow** (`.github/workflows/release.yml`): publishing a release from a tag on `main` builds Windows (x64, x86, ARM64), macOS (x64, ARM64), Linux (x64, ARM64), Android and iOS packages, attaches them to the release, and deploys the web build to GitHub Pages. Android packages are signed with the release key from the `release` environment (how-to: `docs/release-signing.md`); desktop and iOS signing come later (R-704). The app is called "TheoManager" on every platform (the binary is `theo-manager`). |
| R-517 | **CI** (`.github/workflows/ci.yml`) on every pull request and push to `main`: clippy (native and WebAssembly), the desktop build, all tests including the UI rules, an up-to-date stylesheet check, and a secret scan. |

### 10.3 Repository layout

```text
theo-manager/
├── Cargo.toml            ← workspace and build profiles
├── rust-toolchain.toml
├── REQUIREMENTS.md
├── docs/model/           ← one data-model file per module (M-01 … M-14)
├── docs/design/          ← design proposals (for example sharing Local congregations)
├── scripts/              ← release helpers (web post-build)
├── .github/              ← CI, release, Dependabot, issue and PR templates
├── theo-ui/              ← design system
└── theo-app/             ← the app
```

### 10.4 Licence (D-13, accepted)

**Goal:** anyone may read, clone and fork the code, and contribute. Nobody else may publish a copy:
no app-store copies, no public websites, no binaries.

No standard licence matches this exactly:

| Licence | Read, clone, fork | Change (for pull requests) | Publish copies | Fit |
|---|---|---|---|---|
| MIT / Apache-2.0 / AGPL-3.0 | ✅ | ✅ | ✅ allowed | ❌ allows copies |
| PolyForm Noncommercial 1.0.0 | ✅ | ✅ | ✅ allowed (noncommercial) | ❌ allows copies |
| **PolyForm Strict 1.0.0** | ✅ (use) | ❌ forbidden | ❌ forbidden | ⚠️ closest; needs an addendum |

**Proposal:** **PolyForm Strict 1.0.0 + a short addendum** in `LICENSE`. The addendum grants three
extra permissions:
1. Making changes **only** to prepare contributions to this project, or to test the code privately.
2. Use by congregations and their members for their religious activities is a permitted purpose.
   (PolyForm lists "charitable organization" but does not name religious organizations, so we say
   it explicitly.)
3. A congregation MAY host the **unmodified official web build** for its own members.

| ID | Requirement |
|---|---|
| R-511 | The repository MUST carry `LICENSE.md` (PolyForm Strict 1.0.0 + addendum, in place since 2026-11-17). |
| R-512 | Contributions need a **CLA** (Contributor Licence Agreement, through the CLA Assistant GitHub app). Without it, the project could not ship contributed code under its own terms. |
| R-513 | The name and logo are reserved in a `TRADEMARKS.md`. A fake copy of an E2E app could steal passwords, and the reserved name makes takedown requests to app stores easy. |
| R-514 | Third-party licences of all dependencies MUST be collected into the app's "About → Licences" screen (`cargo-about`). `cargo-deny` allows only licences compatible with distribution in a closed binary (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode, MPL-2.0 file-level). |
| R-515 | A lawyer SHOULD review the addendum before the first public release (to confirm). |

**Consequences:**
- The project is **source-available, not "open source"** in the OSI sense.
- F-Droid will not list it.
- Some contributors avoid non-OSI projects.
- GitHub's terms of service still let anyone fork on GitHub.
- The app stays **free**, which the jw.org terms also require (R-038).

---

## 11. Engineering practices and public-repo hygiene

### 11.1 Quality

| ID | Requirement |
|---|---|
| R-601 | Every repo's CI runs `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`, `cargo-deny`, and a `wasm32-unknown-unknown` build (all libs except platform-only code). |
| R-602 | `theo-db` runs the **conformance suite** against every engine: SQLite on Linux, macOS and Windows; IndexedDB with `wasm-bindgen-test` in headless Chrome and Firefox; SurrealDB against a throwaway server container started by CI. |
| R-603 | `theo-crypto`: KATs, property tests (`proptest`: "decrypt(encrypt(x)) = x", "any tampering fails"), fuzz targets, and an Argon2 benchmark per platform. |
| R-604 | `theo-core`: unit tests for every eligibility and permission rule, and a **synthetic congregation generator** (`fake` crate) used by tests, the gallery and demos (R-022). |
| R-605 | `theo-app` CI builds all 6 platforms on every release tag. Public repos get free macOS runners for the iOS and macOS builds. CI enforces the size budgets (9.2). |
| R-606 | End-to-end tests in Rust: WebDriver (`fantoccini` or `thirtyfour`) against the web build. They cover setup, unlock, invite and join, CRUD, lock, and the layouts at 375, 768 and 1440 px. |
| R-607 | Error handling: `thiserror` in libraries. No `unwrap()`/`expect()` outside tests (clippy `unwrap_used` and `expect_used` = deny in libs). User-facing errors never show internals. |
| R-608 | Every public item in library crates is documented (`#![warn(missing_docs)]`). Each repo has a README with purpose, features and examples. |
| R-609 | Commits follow Conventional Commits, so `release-plz` can write changelogs. |
| R-610 | i18n from the start: every UI string goes through a translation layer (`theo-i18n`, D-53). Languages: English, Spanish (neutral for Latin America and Spain), French and German. Months, weekdays and plurals follow the language. |

### 11.2 Public repository hygiene (no secrets, ever)

| ID | Requirement |
|---|---|
| R-701 | No repo MAY contain a secret: no API keys, passwords, tokens, private keys, DB credentials, signing certificates or `.env` files. **The app needs no build-time secrets at all.** Server URLs and credentials are runtime input from the user. | Note (2026-11-27): release builds read the Cloud server address from the repository secret `THEO_CLOUD_URL` (D-49). It is not a credential (every built app contains it); it is a secret only so it stays out of logs and the repository. |
| R-702 | Every repo's `.gitignore` covers `.env*`, `*.pem`, `*.key`, `*.p12`, `*.jks`, `*.keystore`, `*.mobileprovision`, `*.sqlite*`, `*.db` and local exports. |
| R-703 | GitHub **secret scanning** with **push protection**, and Dependabot alerts, are on for every repo. CI runs `gitleaks` on every pull request. |
| R-704 | Release signing material (Apple, Android, Windows) lives only in GitHub Actions **environment secrets** of a protected `release` environment, with a required reviewer. Provenance uses keyless GitHub artifact attestations. |
| R-705 | Deployment examples in `theo-db/deploy/` use placeholders (`<CHANGE_ME>`). The SurrealDB owner password is set on the host at deploy time (Docker secret or environment variable), never committed. |
| R-706 | Test fixtures, screenshots and demo data are synthetic only (R-022). |
| R-707 | `main` is protected: pull request + green CI required. Signed commits are recommended. |
| R-708 | Each repo has a `SECURITY.md` and GitHub private vulnerability reporting turned on. |
| R-709 | Each repo has a `LICENSE` file (10.4). |
| R-710 | **Safe code, checked in CI** (2026-11-27): no `unsafe` in our crates (`unsafe_code = "forbid"` in all five); clippy denies `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!` and `dbg!` outside tests; data read from storage or a server is parsed with checked conversions (a bad value is an error, never a cut number). Dependencies, which do use `unsafe` (crypto, SQLite, browser bindings), are checked by `cargo deny` (`deny.toml`: RustSec advisories, licenses, sources) on every pull request and weekly. | `cargo deny` checks every build (`all-features`), and counts "unsound" and "unmaintained" advisories for every crate; the few that cannot be fixed (they come with the Dioxus desktop stack or zxcvbn) are listed in `deny.toml` with the reason each is not reachable or not a vulnerability (2026-11-27). |

---

## 12. Roadmap and de-risking spikes

### Phase 0: Spikes (each one is time-boxed, and its outcome goes into the Decision log)

| Spike | Question to answer | Exit criterion |
|---|---|---|
| **S1** | Do Dioxus 0.7 + Tailwind/daisyUI and `AppShell` (sidebar/dock) work on all 6 platforms? | Builds, runs and looks the same on each one. Sizes measured against 9.2. |
| **S2** | Does `rusqlite` (bundled) cross-compile for iOS and Android? | Conformance suite green on each platform. |
| **S3** | Web local engine: direct IndexedDB vs SurrealDB embedded (`kv-indxdb`). Also the WASM size of the remote-only `surrealdb` SDK. | Decision for `LocalBrowser`. SDK kept if it adds ≤ 250 KB brotli; otherwise a thin JSON-RPC client. |
| **S4** | Argon2id timing (web, low-end Android). Do libcrux ML-KEM/ML-DSA build on `wasm32` and mobile? | Final R-301 parameters and PQ crate choice. |
| **S5** | Does Dioxus web run under the CSP in R-331? | List of needed exceptions (ideally none). |
| **S6** | Schedule export: browser print CSS vs a Rust PDF crate (for example `printpdf`) in WASM | Chosen approach for M-13, with its size cost. |
| **S7** | SurrealDB permissions for role + scope rules (R-241), and full-access-only `vault_header` (R-256) | A working prototype of `fs_report.read@own_group`, with acceptable query speed. |
| **S8** | jw.org EPUB import: how the app finds the EPUB URL for an issue and language (the public download links), whether the web build can download it (CORS), and the WASM size of `zip` + `quick-xml` | Working import on native; direct download or file-only import on web (R-035); parser size. **Done 2026-11-24:** the links service (`GETPUBMEDIALINKS`) allows browsers, the EPUB file does not, so the web picks the file. The parser needs no `zip` or `quick-xml` crates: a small zip reader with `miniz_oxide` and a tag scanner (`theo-app/src/workbook.rs`). |
| **S9** | Rust `MapView`: OSM raster tiles, boundary polygons, pan/zoom on touch, drawing; OSM policy rules (R-041) | A smooth map on a mid-range phone, with no JS map library. |
| **S10** | Key domains end to end: invite bundle → grants → sealed submission → domain rotation (R-246, R-321, R-327) | Working flow with 3 roles, with ML-KEM in WASM inside the size budget. |

### Later phases

| Phase | Scope |
|---|---|
| **1. Foundation (Local)** | `theo-crypto` v0.1, `theo-db` (sqlite, indexeddb, memory), `theo-core` congregation lifecycle (create, unlock, lock, change password, export/import) with the keyring (key domains exist in Local too), `theo-ui` v1 + gallery, `theo-app` shell, setup and settings. |
| **2. Cloud** | `surreal-remote` engine, migrations and provisioning (R-228), accounts and personal PQ keys, both invite types (5.6), grants and sealed submissions (R-321, R-327), roles and permissions (5.5), domain rotation (R-246), live updates, conflict handling, Local → Cloud move. |
| **3. Modules** | Proposed order, each one starting with a data-modeling session: M-01 People → M-09 Field service groups → M-02 roles UI → M-03 Midweek (with jw.org import) → M-04 Weekend + M-06 Public talks → M-05 Duties → M-13 Schedule output → M-10 Reports → M-11 Attendance → M-07 Territories (with maps) → M-08 Public witnessing → M-12 Calendar. |
| **4. Advanced security** | Signed records (R-323), offline-first Sync mode (R-206), finer key domains if needed, external crypto review. |

---

## 13. Questions

### 13.1 Answered

| # | Question | Answer (2026-11-13) |
|---|---|---|
| Q1 | What does Theo Manager manage? | A Jehovah's Witnesses congregation: modules M-01 to M-13 (1.3). Each module is modeled later. |
| Q2 | Where does the code live? | **Public GitHub** repositories. No credentials in code or `.env` (11.2). |
| Q3 | Single user or shared? | Both. Local: one user, congregation password. Cloud: account sign-in + shared congregation password, and new users join through a link (5.6). |
| Q9 | Licence? | Allow clone and fork, block publishing copies. **Proposed:** PolyForm Strict 1.0.0 + addendum (10.4). Needs your confirmation (Q18). |
| Q11 | Cryptographic separation of sensitive modules? | **Yes**, it follows from Q15: publishers get accounts, so they must not hold the keys to all data. Key domains are in v1 (D-12). Needs your confirmation (Q19). |
| Q12 | Territory maps? | **OpenStreetMap** by default, with pluggable providers (1.7). |
| Q14 | Import from jw.org? | **Yes**, by downloading the official EPUB files on each device. No HTML scraping and no shared cloud copy, because the jw.org terms forbid both (1.6). |
| Q18 | Licence? | **PolyForm Strict 1.0.0 + addendum** in `LICENSE.md` (2026-11-17). CLA and trademark notice still to add (R-512, R-513). |
| Q15 | Accounts for publishers? | **Both:** publishers MAY have accounts for self-service (assignments, absences, reports). People without a device are managed by users with permissions (R-017, R-018). |

### 13.2 Open

| # | Question | Why it matters | Default if nobody decides |
|---|---|---|---|
| Q4 | Should Cloud mode keep an encrypted offline cache on the device? | Using the app without a connection (for example in the Kingdom Hall). | No cache in v1, Sync in phase 4 |
| Q5 | Offer the optional recovery kit (R-311), or strictly no recovery? | UX vs "lose the password, lose the data". | Offer it, off by default |
| Q6 | Allow one small hand-written service worker (JS) so the web app works offline as a PWA? | It breaks P1 by about 30 lines of JS. | No PWA in v1 |
| Q7 | Which UI languages? | i18n library and right-to-left support. Many congregations are foreign-language. | English + Spanish, i18n-ready |
| Q8 | Self-host SurrealDB, or use Surreal Cloud? | Ops effort vs control. | Self-host (docker-compose + Caddy) |
| Q10 | Final product name and crate prefix (`theo-`)? | Repo names, bundle IDs, GitHub organization name, trademark (R-513). | `theo-*` |
| Q13 | Are a "My assignments" view, local reminders and calendar (`.ics`) export enough, given that push and e-mail need a backend? | Expectations for notifications. | Yes |
| Q16 | Where is the official web build hosted? | Header-based CSP (R-332). | GitHub Pages + `<meta>` CSP; Caddy example for self-hosting |
| Q17 | In Cloud mode, should the congregation database store only references to workbook parts, with each device reading titles from its own EPUB (R-033)? Or also store the part titles? | Storing titles is easier, but it may count as "uploading such materials to a server" under the jw.org terms. | References only |
| Q19 | Confirm **key domains** (D-12)? This changes the Q3 answer slightly. Only full-access members use the congregation password. Publishers join by invite only, and day-to-day sign-in needs only the account password. | It is the core of the Cloud security model. | Key domains |
| Q20 | Which ideas from section 16 go into scope? | Scope of phase 3. | Decide per module, in its modeling session |

---

## 14. Decision log

| ID | Date | Decision | Status |
|---|---|---|---|
| D-01 | 2026-11-13 | UI framework: Dioxus 0.7 (over Tauri+Leptos, Tauri+Yew, GPUI) | Proposed, confirm after S1 |
| D-02 | 2026-11-13 | Styling: Tailwind CSS v4 + daisyUI 5 standalone, wrapped by typed `theo-ui` components | Proposed |
| D-03 | 2026-11-13 | No backend. Each congregation is Local or Cloud (Sync later) | Accepted |
| D-04 | 2026-11-13 | Engines: SQLite (native local), IndexedDB (web local; direct or SurrealDB `kv-indxdb`, decided by S3), SurrealDB server over WSS (Cloud) | Proposed, confirm after S2/S3 |
| D-05 | 2026-11-13 | Crypto: Argon2id → HKDF → XChaCha20-Poly1305. Hybrid PQ: X-Wing (ML-KEM-768) + ML-DSA-65/Ed25519 | Proposed, crate choice after S4 |
| D-06 | 2026-11-13 | Polyrepo with a meta repo and `.cargo/config.toml` `[patch]` for local development | Replaced by D-25 |
| D-07 | 2026-11-13 | **One database wrapper `theo-db`**: engine chosen by `DbConfig`. It owns the SurrealDB schema too. `theo-cloud` removed; `theo-store` renamed to `theo-db` | Accepted |
| D-08 | 2026-11-13 | Two secrets: per-user account password (Cloud sign-in) and a shared congregation password (decryption). Refined by D-12 | Accepted |
| D-09 | 2026-11-13 | One SurrealDB database per congregation. The app provisions it with owner credentials that it does not keep | Proposed, confirm in S7 |
| D-10 | 2026-11-13 | Two-layer access control: E2E encryption against the server, server-side role/scope permissions between members | Proposed, confirm in S7 |
| D-11 | 2026-11-13 | Public GitHub repositories, zero secrets, keyless provenance | Accepted |
| D-12 | 2026-11-13 | **Key domains** in v1. The congregation password unlocks a root key, which unlocks one key per domain. Members get only their roles' domains through X-Wing grants. Publishers submit sealed records. Day-to-day Cloud sign-in uses the account password only | Proposed (Q19), confirm in S10 |
| D-13 | 2026-11-13 | Licence: source-available, PolyForm Strict 1.0.0 + addendum, CLA, reserved trademark | Accepted 2026-11-17 (`LICENSE.md`); CLA and trademark notice pending |
| D-14 | 2026-11-13 | Maps: pluggable tile providers, OpenStreetMap by default under the OSMF policy, Rust `MapView` | Accepted, confirm in S9 |
| D-15 | 2026-11-13 | jw.org: official EPUB downloads parsed on each device. No HTML scraping, no shared cloud cache | Accepted (terms of use), details in S8 |
| D-16 | 2026-11-16 | Strict UI consistency: one component per pattern, page templates, an action catalogue, closed components, no local UI in `theo-app`, enforced by a lint and visual regression tests (8.4) | Accepted |
| D-17 | 2026-11-16 | D-01 re-checked against GPUI: stay with Dioxus (webview renderer). GPUI has no production web or mobile target and no CSS. Exit path: Dioxus Native. Guarded by R-104 and R-105 | Accepted |
| D-18 | 2026-11-16 | App flow (scaffold): landing → log in / sign up → choose congregation (dropdown with local/cloud icon) → congregation password or biometrics → `/app`. Sign-up continues to the congregation wizard. Accounts also exist in Local mode, as a profile on the device that lists its congregations (R-060) | Accepted |
| D-19 | 2026-11-16 | Navigation: sidebar (Home, Users, Meetings, Ministry, Congregation, then the user at the bottom) with the congregation switcher on top; icon rail on tablets; dock on phones with Home, Users, Meetings, Ministry and Congregation, and the user's avatar in the top bar (dock limit of 5). Animated dock, sidebar indicator and page transitions | Accepted |
| D-21 | 2026-11-17 | i18n with `dioxus-i18n` (Fluent). The language switch works now; texts stay English until translations are written. Device language detected with `sys-locale` | **Replaced by D-53** |
| D-22 | 2026-11-17 | Sub-navigation as in R-064. The first list of pages per section is a proposal, confirmed per module in its modeling session | Proposed |
| D-23 | 2026-11-17 | Data model M-01 (persons, families) and M-09 (field service groups) drafted in `docs/model/`. One identifier per record (random `record_id`); the UI shows no number. One family per person. Moved away kept 1 year (R-067). Members see only their own group's names (R-068). No password on the person: accounts link through memberships (R-019). Activity status is derived, never stored | Accepted (reviewed 2026-11-17) |
| D-24 | 2026-11-17 | Exports (CSV, DOCX, PDF) written by hand in `theo-app`, without extra crates (bundle budget). The PDF uses built-in Helvetica (Western European characters only) until spike S6 picks a font-embedding approach | Proposed |
| D-27 | 2026-11-18 | **Sharing Local congregations** without a server: one signed, encrypted change log, carried by encrypted packages (all platforms) or nearby peer-to-peer sync (installed apps; QR pairing for web). Read permissions = which key domains a device receives; write permissions = signed changes checked against an administrator-signed access list. Proposal: `docs/design/local-sharing.md` | Accepted 2026-11-18 (sharing later; backup built) |
| D-28 | 2026-11-18 | Main sections: Home, Users, Meetings, Ministry, **Departments** (audio, video and stage; attendants; microphones; cleaning; maintenance). *Congregation* is removed: *Events* moved to *Meetings*, and the congregation *Settings* open from a cog next to the open congregation in the switcher (`/app/settings`). The dock keeps 5 items with Home. Replaces the Congregation part of D-26 | Accepted |
| D-26 | 2026-11-18 | Navigation regrouped. *Ministry*: field service reports and groups first. *Congregation*: Events, Audio, video and stage, Attendants, Microphones, Cleaning, Maintenance, then Settings. Import and export and the activity log become parts of *Settings*. "Other congregations" is removed from the menu (to decide where it lives with public talks, M-06) | Accepted |
| D-29 | 2026-11-18 | *Users*: *Families* becomes a tab of *All users*; new sub-menu *Absences*. *Departments*: new sub-menu *Custom tasks*. *Meetings › Attendance* renamed *Meeting attendance*. Emergency contacts are fields inside the person (M-01 P5). Labels (R-077). One app icon source, `theo-app/icons/icon.svg`; platform icons are generated in the release workflow (`scripts/icons.sh`) | Accepted |
| D-30 | 2026-11-19 | Charts: series colours come from two theme tokens (`--chart-1`, `--chart-2`) with their own light and dark steps, checked with a palette validator (colour-blind separation, lightness, contrast). Line charts start at zero, have a legend for two series, end labels, and a tooltip on hover and keyboard focus; a table with the same numbers is on the page | Accepted |
| D-31 | 2026-11-19 | One month calendar component in `theo-ui` (`Calendar`) for every module that shows things over days (events now; schedules and absences later): a month grid with bars for things that last several days on larger screens, and a compact grid with dots plus a list on phones | Accepted |
| D-44 | 2026-11-25 | **No workbook relay.** A relay server (a Cloudflare Worker passing the jw.org EPUB to browsers) was built and then dropped: the project keeps no servers (P7). On the web the workbook is downloaded by the user and picked as a file (R-035); desktop and phone download it directly | Rejected |
| D-45 | 2026-11-25 | **Public talks by number only.** Theo Manager stores talk numbers, never titles: the outlines are not ours to publish. Models of M-04, M-05 and M-06 live in `theo-core` (`docs/model/m04…m06`) | Accepted |
| D-46 | 2026-11-26 | **SurrealDB without owner credentials.** One database per server holds every congregation, kept apart by permissions on membership; the owner applies `theo-db/surreal/schema.surql` once. The app signs in as a record user with the auth key (never the password), talks plain HTTP (`/signup`, `/signin`, `/rpc` with bound variables) and stores no credentials or tokens. Each member keeps the congregation's name encrypted with their own account key. Replaces R-221 (database per congregation) and R-228 (provisioning from the app) | Accepted |
| D-47 | 2026-11-26 | **Invites without SIGNUP changes.** A separate record access `join` signs in with the account's auth key and the invite's `proof`; its SIGNIN block (which runs with the access method's rights) checks the invite, creates the membership with the invite's role (`full` or `member`) and spends it. So an existing account can join, and the 1 KiB sign-up body limit does not matter. Personal keys and the encrypted display name are stored on the account after sign-up. A member invite's bundle holds the congregation name and the domain secrets of its permissions (`theo_core::invites::domains_for`); the new member turns them into grants to their own X-Wing key and deletes the bundle. Members open the congregation with their grants only (`Store::open_with_keys`), without the congregation password; full-access members still use the password. ⚠️ To decide: every member gets the **people** domain (the app needs names, the member's person and permissions), so a publisher can decrypt contact details until that domain is split | Accepted |
| D-48 | 2026-11-26 | **Full-access sign-in with a root-key grant.** The owner and full-access members receive the root key itself as a grant (domain 0, `theo_crypto::grant::grant_root`), X-Wing-encapsulated to their personal key. They then open the congregation with their account password only; the congregation password is needed once (to join with full access) or to recover. A root grant gives no more than the password already gives (the root key unwraps every domain), and it ends with the membership (R-246). Members keep domain grants only | Accepted |
| D-49 | 2026-11-26 | **Cloud is a service, its address set at build time.** The apps talk to one SurrealDB server chosen when they are built (`THEO_CLOUD_URL`, plus `THEO_CLOUD_NS`/`THEO_CLOUD_DB`, `theo-app/src/cloud.rs`); users never type a server address, and the address is not in the source code (release builds read the repository secret `THEO_CLOUD_URL`). The app still holds no credentials (D-46). Invite links carry only the token (`/join#t=…`); a link naming another server is refused. A build without the variable offers Local only | Accepted |
| D-50 | 2026-11-26 | **One sign-in, one fingerprint.** Sign-in is remembered per device (R-093) and only congregations lock. One passkey per account per device (credential reused), whose PRF output seals, per item: a Local congregation's root key, or the Cloud account's keys. So after the first time, opening a congregation is one fingerprint: for Cloud it opens the account keys and, through the grants, the congregation. The first unlock with a password suggests the fingerprint (switch on by default). *Stay unlocked* (R-092) skips the question for its time | Accepted |
| D-51 | 2026-11-27 | **Export, import and moving between Local and Cloud.** Exports are always encrypted, with a password chosen at export (a generated passphrase by default), never the congregation password; the file is CBOR + deflate inside the password envelope. Import replaces everything. A congregation moves between this device (IndexedDB or SQLite) and the Cloud (SurrealDB) keeping its id, keys and congregation password (`Store::copy_to`): the new copy is written completely first, the old one deleted after. Moving to a device is for the owner only and ends everyone else's access, which the app says before it starts. See `docs/design/local-sharing.md`, *Backup* Who may: export and import, the user of a Local congregation and the owner and full-access members of a Cloud one; moving to a device and deleting the whole congregation, the owner only (the server refuses everyone else, tested). Congregation details (name, number, language, time zone, meetings) are edited in *Settings* by whoever may write Congregation settings, in two dialogs: *Details* (name, number, language, time zone) and *Meeting times* (2026-11-30) | Accepted |
| D-52 | 2026-11-27 | **Reports follow the type of their month.** A person keeps a type history (each type and its first month); a change of type asks *Type since* (default the current month). A month's report form and its kind (took part only, or hours) follow the type in that month, so earlier reports of a new pioneer stay "took part". Yearly goals count only the months of the current kind (50 h per pioneer month); infirm (pioneers, special pioneers and missionaries only) means the goal counts as met. Rules: `docs/model/m10-field-service-reports.md` | Accepted |
| D-53 | 2026-11-30 | **Translations: English, Spanish, French, German.** All texts live in one crate, `theo-i18n`, as Fluent files per language and area (`common`, `dates`, `ui`, then one per part of the app), used by theo-core (labels, rules' messages, months, weekdays), theo-ui (actions, components) and the app. Fluent directly instead of `dioxus-i18n`: one lookup usable outside components, never a panic (missing text → English → id), no direction marks. The language is the user's choice, else the congregation's, else the device's (`sys-locale`); changing it redraws every screen. Spanish is neutral for Latin America and Spain (tú, no regionalisms); terms follow the publications (glossary in `theo-i18n/README.md`). Tests check that every language has every text with the same variables and that every id used in the code exists | Accepted |
| D-54 | 2026-11-30 | **Home layout follows the user.** A Cloud account keeps its home widget arrangement per congregation in its profile on the server, encrypted with the account key like the display name, so every device signed in to the account shows the same home. *Me › Same home layout on all my devices* (on by default) turns it off for one device, which then keeps its own. A device account has only one device, so it has no such switch | Accepted |
| D-55 | 2026-12-03 | **Up to 3 congregations per Cloud account** (schema v4). The server enforces it: creating a congregation is allowed only while the account owns fewer than `$max_congregations` (a database parameter, 3; self-hosters can change it). The app says so in words when the limit is reached. Joining others' congregations is not limited. Moving a congregation to a device or deleting it frees its place | Accepted |
| D-56 | 2026-12-03 | **Smaller web build and browser tests in CI.** `dx build --release` did not run wasm-opt (the 0.0.10 web app shipped unoptimised, with debug sections); the workflows now run binaryen's `wasm-opt -Oz --strip-debug` themselves (`scripts/optimize-wasm.sh`): 2.89 → 2.76 MB gzip, 8.3 → 7.3 MB raw. `opt-level = "s"` was measured and is larger. The browser tests (`theo-e2e`, Rust, DevTools protocol, no Node.js) run in CI against that optimized build and a throwaway SurrealDB | Accepted |
| D-57 | 2026-12-03 | **Android start crash fixed; no menu bar on Windows and Linux.** The Android app (0.0.10) aborted at start with "capacity overflow": dx starts the app's `main` on Android without real arguments, so `std::env::args()` (read to pick up invite links on desktop) sized a list from a garbage count. Phones no longer read arguments (found from the user's tombstone: build id matched to the release, frames read with `llvm-objdump`). The CI job *Android start check* starts the app in an emulator and keeps its log. Desktop apps on Windows and Linux no longer show Dioxus's *Window* and *Edit* menu bar (the webview handles copy and paste); macOS keeps it for Cmd+C, V and Q | Accepted |
| D-58 | 2026-12-03 | **New congregation from an export file.** The wizard starts with a choice: from zero, or from an export file (Settings › Export). With a file, its password opens it, its details and meeting times are taken over and the wizard goes straight to storage and the new congregation password; on creation the file's data is restored and the creator is linked to its owner | Accepted |
| D-59 | 2026-12-04 | **Look: mode and two themes, per device.** Light, Dark or System (default, follows the operating system live), plus the theme used for each: ours (theo-light, theo-dark) or one of daisyUI's (21 light, 14 dark; +6.5 KB gzip of CSS). Remembered on the device (*Me › Appearance*) | Accepted |
| D-60 | 2026-12-04 | **Home widgets at free places.** On 4 columns every widget has a column and a row, so empty cells are possible; a widget dropped on a cell keeps it and widgets in the way move down. On 2 or 1 columns the widgets follow the same order and a drop swaps two widgets. Places are saved with the layout (also in the Cloud profile, D-54); older layouts are packed in order | Accepted |
| D-61 | 2026-12-04 | **Ministry timer and shortcuts.** *My ministry* and a home widget have a timer (start, pause, add to today, reset) that keeps the moment it started, so it counts while the app is closed; kept on the device. The installed web app offers two shortcuts (long-press the icon): *Log today* (`/app/me/ministry/today`) and *Timer* (`/app/me/ministry/timer`). Native shortcuts and home-screen widgets on Android and iOS need native code (Kotlin, Swift) that Dioxus does not provide: not done | Accepted |
| D-62 | 2026-12-04 | **Start without a white flash; maps measured again.** Desktop and phone apps show the app icon on the app's background until the first screen is drawn (custom head of the webview page), and the Android window and splash screen use the app's colours (`theo-app/android/res`, copied by the workflows). Maps ask for their size again for a moment after they appear and draw tiles at a usual size until it is known (Android maps were blank) | Accepted |
| D-63 | 2026-12-05 | **Maps on by default; territory maps out for other apps.** Map images are on for new congregations (R-045 changed: the privacy notice shows when they are turned on again); when an administrator turns them off, the territories have no map at all (no map view, no map card) instead of an empty map. Territory exports: cards and registry as PDF, and the shapes as **GeoJSON** and **KML** for map apps (Google Earth, My Maps, QGIS, OsmAnd), never with do-not-calls; the registry is no longer exported as Word or CSV. The ministry timer is only the home widget (D-61), full size when the widget is taller; the *Timer* shortcut starts it and opens the home page. A theme choice shows a small preview of its colours. A panic now prints its message to the browser console before the app stops | Accepted |
| D-64 | 2026-12-05 | **Map images keep different keys; dx 0.7.11.** Zoomed far out the world repeats side by side, so the same map image shows more than once; each image now has its own key (the image address and a count), because two items with the same key made Dioxus stop with "invalid key" when the map went away (for example when maps were turned off). The Dioxus CLI is 0.7.11 (workflows, dev container, docs); the Dioxus libraries stay at 0.7.10, the newest 0.7 release. The `Route` enum is in a module that allows unreachable code, because with Rust 1.100 the code generated by the `Routable` derive warns about it | Accepted |
| D-65 | 2026-12-05 | **Web loading and Lighthouse.** `index.html` preloads the WebAssembly (it downloads while the JavaScript loads) and links the app icon (no request for `/favicon.ico`). Every route without parameters has its own `index.html` copy, so GitHub Pages answers 200 instead of 404 (a 404 page is never kept in the back/forward cache); routes with parameters still use `404.html`. Every form field has an id (`use_field_id`), radios of one group share a name, and chart bars have `role="img"` for their label; the browser tests check both on every page. Toasts are owned by the root scope, where they close. zxcvbn stays (R-315), although it is about 0.8 MB of the 2.8 MB download (gzip). GitHub Pages fixes cache lifetimes at 10 minutes; the service worker keeps the files after the first visit | Accepted |
| D-66 | 2026-12-05 | **My location on the maps.** Every map has a *My location* button (crosshair; *Use this view as the default* is now a bookmark): it centres the map on the user at street level and shows a dot. The spot is remembered **on this device only**, rounded to about 100 m (`theo-manager.map-spot`), never in the congregation's data. Maps with nothing else to show (no shapes, no congregation home view) start at the spot, and a new territory starts there instead of showing every territory, since territories made one after another are usually close. Without a spot, those maps ask for the location at the start (silently nothing if refused). Phone and desktop apps declare the location permission (`[permissions]` in `Dioxus.toml`) | Accepted |
| D-67 | 2026-12-05 | **Home widgets: steadier moves.** The grid's width is kept up to date (resize observer), so a move knows the cells from its first step; the target cell is the widget's place plus the distance dragged, in cells (the dashed preview and the drop always agree, whatever the scroll). A widget's contents are a component of their own, so a move redraws only the frames, not every chart. Sharing the layout with the Cloud account runs one task at a time with the newest layouts: two quick moves could save the older layout last, and it came back at the next sign-in. Below 1000 px of width the grid has 2 columns and widgets swap places (D-60) | Accepted |
| D-68 | 2026-12-05 | **Built-in labels follow the language; weekdays capitalized when alone.** The built-in assignment labels (Memorial, regional convention, special campaign) are stored in the language used when the congregation was made; while one keeps its built-in name in any language, it is shown in the language in use (`Directory::localize_built_in_labels`). Renamed labels stay as typed, deleted ones stay deleted. A weekday standing alone (the meeting day selects of the wizard, the congregation settings, service meetings and public witnessing, and the meeting days in the settings) starts with a capital letter (`theo_i18n::capitalize`); inside sentences weekdays keep the language's own case ("el jueves") | Accepted |
| D-69 | 2026-12-05 | **Widget sizes from the edges; steady columns; Android file picker.** In *Customize*, a widget changes its width from its right edge and its height from its bottom edge, besides the corner (both). With a mouse or pen the whole edge works and small grips show over the widget; on touch screens only the grips (always shown), so a scroll near an edge does not resize. One column (phones): no width handles. The page keeps the scrollbar's room (`scrollbar-gutter: stable`), so a scrollbar appearing (for example while a widget is moved below the others) no longer narrows the home grid from 4 to 2 columns near 1000 px, which showed widgets elsewhere than where they were saved. On Android, file buttons also accept every file (`*/*`): the web view turns extensions into MIME types and opened no file explorer for an extension Android does not know (`.theobackup`); the app checks the chosen file anyway | Accepted |
| D-70 | 2026-12-05 | **File picker on Android and iOS.** D-69 was not enough: on desktop and mobile, Dioxus catches every click on a file input and opens a native dialog (`rfd`), which exists only on Windows, macOS and Linux; on Android and iOS it returned no file without showing anything. There, `FileButton` keeps the click from Dioxus (a listener on the input stops it before Dioxus's window listener), so the web view opens the system's file explorer (wry's `onShowFileChooser`), and the page reads the chosen file and sends it to the app (`dioxus.send`, as hex). Desktop keeps Dioxus's dialog; the web is unchanged | Accepted |
| D-71 | 2026-12-07 | **Tablet rail on touch screens.** Hovering a rail section shows its pages only with a mouse or pen (`pointerenter` with the pointer type). A tap fires hover events too: the flyout opened during the tap, and Safari (iPhone in landscape, iPad) then took the tap as a hover only, so the section did not open and the flyout stayed open. A tap now opens the section's page, which lists its pages | Accepted |
| D-72 | 2026-12-07 | **Ministry timer: 24-hour stop and notification.** A running timer stops by itself 24 hours after it was started (it keeps what it counted up to then and the widget says it stopped by itself). In the web app (service worker) a notification follows the timer: *Pause*/*Resume*, *Log* and *Delete*, in the language in use; the service worker passes a button to the open app (a message), or opens `/app/me/ministry/timer/<action>` when the app is closed. Chrome and Edge show at most two notification buttons (the first two), Safari and Firefox none; the notification itself opens the app. Not in the native apps: their web views have no notifications | Accepted |
| D-73 | 2026-12-07 | **Custom tasks: people filters and dates.** The task dialog chooses people with the same filters as the events (type, appointment, group, gender, labels) and *Select all*. A task can be on set days: a first and last day, optionally from one hour to another (both or none; across midnight when it lasts two days), and a repeat (never, every week, every 2 weeks, every month, every year) until a day or with no end. Monthly repeats keep the day, or the month's last day. The task's card shows the next time and the repeat. Tasks without days are as before | Accepted |
| D-74 | 2026-12-07 | **Tasks in My assignments; reminders.** Each time of a custom task on set days is an assignment of the people who do it (*My assignments* page and widget), from a year back to half a year ahead. *My settings › Reminders* (on this device, any combination): on the day at 8:00, 1 hour before (assignments with a time), 24 hours, 2 days, 1 week before; without a time they count from 09:00, and none comes after the assignment starts. With no server of our own nothing can wake a closed app at a set time, so: while the app is open it shows due reminders every minute; opened later, those due in the last 12 hours whose assignment has not started; and the installed web app in Chrome or Edge shows them through *periodic background sync* when the browser wakes the service worker (best effort, may be late). For that the device keeps the list of the user's coming assignments without encryption (said in the setting). No reminders in the native apps (no notifications in their web views) | Accepted |
| D-75 | 2026-12-07 | **Weekend meeting screen** (*Meetings › Weekend meeting*, M-04): week, month and statistics like the midweek meeting. The week shows the opening, the public talk (talk number, speaker and their congregation, hospitality for a visiting speaker, the talk warnings), the Watchtower Study (article reference, conductor, reader) and the closing, with times from the congregation's start; switches for no meeting and the circuit overseer's visit. Places are chosen with the usual candidate dialog; the talk has its own dialog (no speaker yet, local or visiting, the talk number with the speaker's list and live warnings, the host). Settings: the chairman prays, a local speaker prays. Fill and clear (the talk stays), send, export (PDF, Word, CSV). Visiting speakers and other congregations are managed in *Public talks* (M-06), still without a screen | Accepted |
| D-76 | 2026-12-07 | **Departments: duties at the meetings.** *Audio, video and stage*, *Attendants* and *Microphones* share one screen: week (both meetings, each duty with its places), month and statistics (places filled, duties per person, per duty, longest without). Default types: audio, video, stage; hall and entrance attendant and an optional Zoom attendant; two microphones. Each department fills, clears and **sends its own** duties. Candidates show who is away and who already has a part or duty that week, also at the other meeting; autofill prefers people with nothing else that week | Accepted |
| D-77 | 2026-12-07 | **Cleaning schedules** (`cleaning.rs`): any number of schedules with when (after the meetings, every few weeks on a weekday, monthly on the first…last weekday) and who (groups in turn, chosen people or any publisher, some at a time). Absences are skipped or shown; single times can be changed or cancelled. The page's permission decides who manages; anyone can take part. Cleaning shows in *My assignments* | Accepted |
| D-78 | 2026-12-07 | **Maintenance tasks** (`maintenance.rs`): a *Maintenance* privilege; tasks with a date (once or repeating), categories and labels, several people (absences on the date shown). The people report done or not (with a note) from *My assignments*; reports are their own data (new collection `maintenance_reports`, in `OWN_DATA`), so a task's state comes from them: open until reported done, then due again if it repeats | Accepted |
| D-79 | 2026-12-07 | **Home widgets with real data; territory picker; complete backups.** *Duties this week* lists this week's duties of the departments the user may see (the plan for planners, what was sent for others); the meeting attendance bars show each month's average. Assigning a territory uses search and the people filters (people without a territory first) instead of a dropdown. Backups hold every collection (a test checks all of them) and are made from the stored data | Accepted |
| D-80 | 2026-12-07 | **Weekend answers, cleaning days, department exports.** In the circuit overseer's visit week there is no Watchtower reader (only the conductor). An interpreter place for the public talk exists only in bilingual congregations (*Weekend meeting › Settings › Bilingual congregation*). Coordinators' contact details are never shared between congregations. Cleaning "after the meetings" follows the congregation's current meeting days (kept in `cleaning.meeting_days`). Duties, cleaning and maintenance export to PDF, Word and CSV: duties one line per meeting with a column per duty, cleaning one line per time, maintenance one line per task with its state and latest report | Accepted |
| D-81 | 2026-12-07 | **Done dates and built-in duty names.** A maintenance task is done on the day it was done: the report (*My assignments*) and the planners' *Mark done* ask for the day (today by default, never in the future), and a repeating task's next date counts from it. The built-in duty types (audio, video, stage, Zoom host and attendant, entrance, hall, roving microphones) follow the language in use while they keep their built-in name, like the built-in assignment labels (D-68); renamed duties stay as typed | Accepted |
| D-82 | 2026-12-09 | **Weekend from the study edition; talk titles; per-week prayer; main conductor.** The weekend's middle and closing songs and the study article come from the Watchtower study edition EPUB (as the midweek workbook; web: download and pick the file), where still empty; the opening song stays for the planners. Public talk titles are built in (English, Spanish, French; German shows English) and editable per congregation in *Meetings › Public talks*, which replaces the 2026-11-25 rule that titles are never stored (owner's decision). The closing prayer is decided per week (the speaker stays or not). A main Watchtower conductor is chosen in the settings; the others are auxiliary. `serde_json` 1.0.157 (RUSTSEC-2026-0649, -0650) | Accepted |
| D-83 | 2026-12-10 | **No account for Local congregations** (R-060). *Sign up* and *Log in* on this device open the congregation choice or the wizard directly; only Cloud asks for a username and password. You are the person the wizard creates; on a device every congregation stored there is listed. Moving a congregation to this device needs no account either | Accepted |
| D-84 | 2026-12-10 | **View as another person.** An administrator can open a person (*Users › All users*) and choose *View as this person*: menus, pages, permissions and *My assignments* follow that person until *Back to my view* (a banner says so). It only changes what the app shows on this device; the data stays the administrator's to change, and changes are saved as usual. It ends on lock, sign-out or another congregation. Not offered for yourself or for people who moved away | Accepted |
| D-85 | 2026-12-10 | **Elderly care built (M-14).** Kinds of help: *Transport* and *Care visit* come with the app; a congregation adds its own (*Kinds of help*) and can rename or remove them while no task uses them. A task is one kind of help for one person: helpers (people with the *Elderly care* privilege first), optional set days (repeat as other tasks), practical notes, and a history of visits and rides (day, by whom, note; never in the future). Each set time shows in the helpers' *My assignments*. Permission *Users › Elderly care* | Accepted |
| D-86 | 2026-12-10 | **Live updates by polling.** While a shared congregation (Cloud, or the web) is open, the app asks for changes every 10 s and merges the records changed by others into what is shown, so a later save does not overwrite them. It never pulls while a save is pending or running, and drops a pull that crossed a change made here (the next one brings it). Polling, not a live query: the client has no WebSocket to SurrealDB, and saving already retries a write that met a newer version | Accepted |
| D-87 | 2026-12-10 | **Outgoing talks and the speakers on screen (M-06).** *Meetings › Outgoing talks* lists a month's talks of local speakers in other congregations (date, time, speaker, congregation, talk and title), with their warnings (away, a weekend part here, over the monthly limit, a talk not in his list) already in the form before saving, and sends them: the speaker sees the talk in *My assignments*; deleting a sent one tells him it is cancelled. Others see only what was sent. *Meetings › Public talks* has tabs for the talks, the speakers (the talks each local speaker gives; visiting speakers with their congregation, appointment, contact and talks) and the other congregations (address, meeting time, coordinator), plus the settings (months before a talk repeats, outgoing talks per speaker and month). The repeated-talk warning shows its date in the user's format | Accepted |
| D-88 | 2026-12-10 | **Guidance for new congregations.** Administrators see *First steps* on the home page until each is done or they hide it (on this device): add the people, give privileges, make groups, plan a meeting, and invite helpers (Cloud) or export a backup (Local). A Local congregation not exported for 30 days (counted from its first day on the device) shows a backup reminder, which can wait a week. The demo shows a banner that its data is made up and offers to start your own congregation. Activity log lines are written in the language of whoever made the change (as permission changes already were); the 8 lines that were English-only are translated | Accepted |
| D-89 | 2026-12-10 | **Administration and safety.** Time zones: about 230 IANA zones to choose from (one or more per country), and a new congregation starts with the device's zone. Administrators holding the root key change the congregation password (*Settings*; only the vault header changes, so the passkey and *Stay unlocked* keep working) and delete the congregation after typing its name and the password (Local: from the device; Cloud: from the server, owner only). **Data format:** the details carry `data_format` (`theo_core::store::DATA_FORMAT`, now 1); an app refuses to open or save a congregation saved with a newer format and asks to be updated, so an old app cannot drop what a newer one added. Raise it whenever a release stores something older releases would lose. **Releases:** every GitHub Action is pinned to a commit; Android signing is its own job (`sign-android`, `release` environment) that runs no project code, so the build and its dependencies never see the key. **Cloud schema:** change numbers only go up (counter and records), so a member cannot hide changes from live updates | Accepted |
| D-90 | 2026-12-10 | **Cloud sign-in through `/rpc`.** Sign-up, sign-in and joining with an invite use the RPC methods `signup` and `signin` on `/rpc`, not the `/signup` and `/signin` endpoints: SurrealDB Cloud's gateway answers 401 to every record-access sign-in on `/signin` (sign-up works), while `/rpc` reaches the database. Same schema, same permissions; works on self-hosted servers too. CI tests the SurrealDB version the Cloud service runs (4.0.2), pinned. The app never shows the Cloud server's address (wizard, settings, error texts); it is still in the built app and its requests, so it is not a secret, and the data's safety rests on the schema's permissions and end-to-end encryption. The app's version and build commit are shown small on public, auth and wizard pages and in the account menu | Accepted |
| D-91 | 2026-12-10 | **Permissions in the app, not only on the server.** The menu and section hubs show only the pages a member may read; any other page shows *No access*. A page they may read but not write is read-only: `theo_ui::ReadOnly` leaves out every `ActionButton` whose action changes data (`Action::changes_data`); Reports stays writable with *their own group's reports*. A member's change to a collection outside `writes_for` (what the server lets them write) is undone at once with a warning (`AppState::update_directory`), so what a member sees is always what is saved; the activity log stays the administrators'. Live updates also link people whose invite was used (an administrator's open app, not only at opening), keep a member's own link on their device until then, and reload a member's keys within 30 s when permissions granted after joining bring new ones. Invite links on the web include the folder the app is served from (`DIOXUS_ASSET_ROOT`, GitHub Pages). The web build's security policy allows its Cloud server when that is plain http (local test servers, CI) | Accepted |
| D-92 | 2026-12-10 | **Meetings and public talks.** *Zoom host* is no longer an Audio/Video duty (Zoom attendant stays under Attendants); an old Zoom host duty is removed when an administrator opens the congregation. Workbooks and Watchtower study editions are never downloaded by themselves: a week that needs one (a planner's week without a plan or study article, or a planned week whose text is not on this device, for example another device of a Cloud congregation) shows an alert with *Obtain from the web* (installed apps only), *Download from jw.org* (the address comes from jw.org's links service, which browsers may ask) and *Upload file*. *Refresh workbook* / *Refresh study* change only the shown week, keeping assignments and edited parts; obtaining a workbook for a week also plans its weeks that have no plan yet. Other congregations have a meeting weekday and hour, which fill the date (in the chosen week) and time of an outgoing talk. Speakers' talks are chosen from the outline list as tags; an outgoing talk is chosen from the speaker's talks, or is another talk with a title (funerals, weddings) | Accepted |
| D-93 | 2026-12-10 | **Password links (Cloud, schema 5).** An administrator (owner or full access) sends a member who forgot their password a single-use link (3 days) from the person's *Account* card. Whoever opens it sets a new password for the same username. The server allows a link only for a `member` account whose only membership is this congregation, checked when it is made and again when it is used, so an administrator cannot take over an owner, a full-access account or an account that belongs to other congregations too. Using it replaces the auth hash and removes the personal keys, display name and grants (all sealed with the old password); the account makes new keys at sign-in and an administrator's open app grants the congregation's keys again within a minute, then deletes the link. Anyone holding the link can set the password, like an invite: send it to the person only. The server id is SHA-256 of the proof, as for invites; making and using a link is in the audit log. The app still works with schema 4 (without links) | Accepted |
| D-94 | 2026-12-10 | **Elderly care turns.** Each kind of help has the people who may give it; a help (one person, one kind) has weekdays, an optional time, how many help each time and, optionally, its own helpers. *Fill month* makes a turn for each of those days (not when the person helped or the whole congregation is away) and, with *assign*, gives each turn helpers in rotation: the fewest turns that month, then the longest gap, never someone away or already helping that day. Turns are changed, deleted (sent ones stay visible until the next send), listed per month and on a calendar, and sent: helpers see them in *My assignments* with a notice. New collection `care_turns` (people domain). Help with set days from before (repeating schedules) still shows in the helpers' assignments until it gets weekdays | Accepted |
| D-95 | 2026-12-11 | **Elderly care export and statistics; home widgets per department.** Elderly care exports the help list (PDF, Word, CSV; notes are left out) and the turns of chosen months (planners get their plan, everyone else what was sent). A *Statistics* tab shows, over the last 3, 6 or 12 months, the sent turns, those without enough helpers, who helped of those who may, the visits and rides recorded, and the turns per helper, per kind of help and per person helped. The home widget *Duties this week* shows for anyone who may read one of the departments (only those departments), not only Audio/Video | Accepted |
| D-96 | 2026-12-11 | **Limits, link expiry, retention, my absences, assignment details.** Schema version 6 limits what one server holds, so a free SurrealDB instance cannot be filled by mistake or on purpose: accounts on the server (2000), members per congregation (500), characters per record (3 000 000), per congregation (150 MB) and on the whole server (900 MB), and live records per collection (people 500, announcements 30, announcement files 30); the values are schema parameters each server can change, and the app explains each refusal. Invite links last 48 hours and password links 24 hours. Plans and records older than three years (meetings, duties, talks, public witnessing, field service meetings, reports, attendance, events, absences, ministry log) are deleted when an administrator opens the congregation. Everyone adds and deletes their own absences in *My absences* (new collection `own_absences`, people domain; the server lets each member write only the records they wrote); the shared `absences` stay with the *Absences* permission. The home page pins *My ministry*, *My assignments* and *My absences* above the widgets and shows the app version at the bottom. *My assignments* shows the part's title and description, the assistant, student, reader or conductor, the second hall, the talk title and who else is on the same shift or turn | Accepted |
| D-97 | 2026-12-11 | **Public witnessing: assign together.** An optional setting lists, per witness, the people they may be assigned with (*Pair families* fills it from the families). When it is on, filling shifts first puts a partner into a shift where their partner already is, and avoids filling a place in a way that leaves out a partner who could have come too; partners without a shared availability are still assigned separately, and weekly fairness comes first | Accepted |
| D-98 | 2026-12-11 | **Announcements.** *Meetings › Announcements* is the congregation's notice board, on the home page too: a title, an optional description, a first day (public from then), an optional last day (deleted the day after, with its file) and an optional photo or PDF (up to 1.5 MB; big photos are made smaller in the page). Everyone reads it; the *Announcements* permission adds, changes and deletes, and sees the announcements not public yet (they are hidden in the app, but members who hold the schedule key could decrypt them). Files are end-to-end encrypted like every record, with the schedule domain, in their own collection `files`, which the database never returns with the changes: a file is downloaded only when it is shown. SurrealDB file buckets are not used (experimental, and not encrypted by the app). Backups and exports do not include the files; moving a congregation between this device and Cloud does | Accepted |
| D-99 | 2026-12-11 | **Change numbers under concurrent writes; file viewer; aliases; witnessing rules.** Two saves at the same moment could leave the congregation's change counter behind a record, and the next save of that record was refused ("Found … for field `seq`"). Each write now gives a record a change number above both the counter and the record's own, and raises the counter in the same transaction; a refused write repairs the counter and is tried again (up to 4 times). The app also waits for a pending save before it stores or deletes an announcement file. An announcement's photo or PDF opens in a viewer in the page (PDFs in the browser's own viewer from a `blob:` address, allowed by the CSP `frame-src`), with a *Download* button. The weekend meeting has a *Hospitality* setting (on by default); off, there is no host place, field or export column. A person may have an *alias*, shown in the app instead of the name; the congregation display defaults choose whether reports and exports use it (on by default). Data format 2: older versions of the app must update. An absence can be *only for witnessing*: it counts for public witnessing and field service meetings and nothing else. Public witnessing: partners can be marked *always together* (when both can come, filling a month puts both in the shift or neither; otherwise together when possible), and people can be kept *apart* (never put in the same shift by filling, whether assigning together is on or not; choosing them by hand shows a warning). Choosing someone by hand lists first the available partners of people already in the shift. On larger screens, *+n more* in the calendar scrolls that week by one, and *+n more* at the top scrolls back | Accepted |
| D-100 | 2026-12-11 | **Staying signed in, and saves that try again.** The server's tokens last an hour, and the app used to stop saving after that until it was reloaded, losing what was not saved. A Cloud session now keeps the account's username and auth key in memory (never stored; forgotten when the app locks or signs out, like the keys) and, when the server answers 401 or 403, signs in again and repeats the request once. A refused sign-in (the password was changed elsewhere) still says to sign in again. A save that fails in a way that may pass (no connection, a busy or failing server, a token, another writer) is tried again by itself after 10 s, 20 s, 40 s and then every minute. Until it goes through, live updates from other devices wait, so they cannot replace the changes not saved yet, and closing or reloading the page asks first (the browser's own question). The change number fix of D-99 also repairs a congregation whose counter was already behind: the record gets a number above its own and the counter catches up | Accepted |
| D-101 | 2026-12-11 | **Files are shown by the app, not by the browser.** Phones (Android above all) cannot show a PDF inside a page, so announcement PDFs are drawn as pictures by the app itself with hayro (pure Rust, no unsafe; only the standard PDF fonts are built in). A full-screen viewer shows photos and PDF pages (up to 40, drawn one by one); a tap zooms in and out, and a button downloads the file. Cards and the edit form show a preview: the photo, or the first page of the PDF. The `frame-src` rule for `blob:` URLs is gone from the page's security policy. Cost: the web app is about 1.35 MB larger when compressed (4.87 MB instead of 3.52 MB) | Accepted |
| D-102 | 2026-12-11 | **Own territories.** A member can have "See their own territories" without reading the Territories page. Their device then gets the territories key, so a person who takes the key out of the app could read every territory; the app only shows the territories assigned to them. The Publisher and Group overseer presets have it on; for others it is off until an admin switches it on. A copy sealed for each member would be stronger and may come later. In public witnessing, "presets" are now called **schedules** (field service meetings keep "presets"), and the dialogs for assigning together, not assigning together and shift overseers have a search and filters | Accepted |
| D-103 | 2026-12-11 | **Own pages in the dock.** A member who sees nothing but their own pages and the pages everyone sees (a publisher) has Home, Ministry, Assignments, Absences and, with *See their own territories*, Territories in the sidebar and the dock, and the home page leaves out its buttons to them. Everyone else keeps the sections in the dock and the buttons on Home. *My territories* (`/app/me/territories`) lists the territories a member has now, to read | Accepted |
| D-104 | 2026-12-23 | **Feels like an app of the device, the same everywhere.** Built once in theo-ui, so Android, iOS, Windows and macOS (browser, installed, desktop and phone builds) behave alike: *back* (Android's back, a mouse's back button, the browser's back, Safari's swipe) closes the open sheet, dialog, menu, file viewer or full-screen map first, through a step in the browser history that is removed again when the layer closes another way; on phones a sheet without a form closes when pulled down by its handle or title (a form springs back, as with a tap outside); no tap flash, no text selection or long-press callout on buttons, links, menus and the dock, no double-tap zoom delay; fields have 16 px text on touch screens (iOS does not zoom into them); the installed app does not bounce or reload when pulled; the status bar and title bar take the colour of the theme in use; Share (the system's share sheet) next to Download in the file viewer where the device can share files; a short tick (Android) when a widget is picked up or a sheet will close | Accepted |
| D-32 | 2026-11-19 | Field service meetings keep the **sent version** next to the current one: planners work on a draft month and send it; a change after a send is visible to others only after the next send. Preset availability lists who **can** conduct each preset: nobody is available until ticked. Sending notifies only the people concerned, in *My assignments* on the home page | Accepted |
| D-25 | 2026-11-17 | **One repository** (`theo-manager`) with a Cargo workspace instead of one repository per crate. GitHub Actions for CI and releases; the web app on GitHub Pages | Accepted |
| D-20 | 2026-11-16 | `/app` home is a user-arranged dashboard: widgets reorder and resize by dragging (pointer events, works with touch). Layout saved per congregation (R-061) | Accepted |

---

## 15. Glossary

| Term | Meaning |
|---|---|
| **Account** | A Cloud login (username + account password). It is not the same as a person. |
| **AEAD** | Authenticated Encryption with Associated Data. It encrypts and detects tampering. The AAD is extra data that is authenticated but not encrypted. |
| **Argon2id** | A memory-hard password hashing function. It makes guessing passwords expensive. |
| **Blind index** | A keyed hash of a value. It allows equality search on encrypted data, but leaks which values are equal. |
| **CLA** | Contributor Licence Agreement: contributors give the project the right to ship their code. |
| **Full access** | A membership that may use the congregation password and holds every key domain. |
| **Grant** | A key domain's secret, encapsulated to one member's public key, so only that member can open it. |
| **Key domain** | A group of collections that share one encryption key, for example `reports`. A member can read a domain only if they hold a grant for it. |
| **Root key** | The random 32-byte key that the congregation password unlocks. It unlocks every key domain. |
| **Sealed record** | A record written into a key domain by someone who cannot read that domain (envelope suite 0x02). |
| **E2E / zero-knowledge** | Only the users' devices can decrypt. Servers store data they cannot read. |
| **Envelope** | Our binary format for one encrypted record (6.4). |
| **HKDF** | A function that derives several independent keys from one key. |
| **Invite** | A single-use, expiring link that lets a new account join a Cloud congregation. |
| **KAT** | Known-Answer Test: official test vectors for a crypto algorithm. |
| **KEK** | Key-Encryption Key: a key that only encrypts other keys. |
| **KEM** | Key Encapsulation Mechanism: a public-key way to share a secret key. |
| **Membership** | The link between an account, a person and the roles that the account has in a congregation. |
| **ML-KEM / ML-DSA** | The NIST post-quantum standards for key exchange (FIPS 203) and signatures (FIPS 204). |
| **Padmé** | A padding scheme that hides the exact length of a message, at low overhead. |
| **PQC** | Post-Quantum Cryptography: algorithms believed secure against quantum computers. |
| **Scope** | Which records a permission covers: `all`, `own_group` or `own`. Not the same as a key domain. |
| **X-Wing** | A hybrid KEM that combines X25519 and ML-KEM-768. It is secure if either part holds. |

---

## 16. Ideas from similar apps (to review)

We looked at the public websites and documentation of **Hourglass**, **NW Scheduler** and
**Organized** (2026-11-13). We take ideas only, never code, texts or designs. Organized is
MIT-licensed, but we do not copy from it either. Nothing in this section is in scope until you
confirm it (Q20).

### 16.1 What they do (short)

| | Hourglass | NW Scheduler | Organized |
|---|---|---|---|
| Platforms | Web, iOS, Android | Windows desktop + publisher app (iOS, Android) | Installable web app (PWA) |
| Data | Cloud (AWS); E2E is **optional**, and must be off to export | Local-first; optional E2E sync (Argon2id + AES-256) | Local-first; E2E sync with an access code + master key |
| Workbook import | Not found | Automatic for English; EPUB by hand for other languages | jw.org button or EPUB/JWPUB file |
| Publisher self-service | Accept or decline assignments, reports, reminders | Own assignments, away periods (also for family), reports, own territories | Own assignments, reports, auxiliary pioneer application |
| Territories | Drawing, maps, S-13, address visits | Drawing, KML (Google My Maps) import, S-13, printed cards | Not built yet |
| Notifications | In-app; e-mail/SMS/WhatsApp for public witnessing | Push reminders: first + final, 1 h to 14 days before | None yet |
| Export | PDF, DOCX, CSV, JSON | Word, PDF, e-mail | PDF made offline, one slip per assignment |
| Known complaints | Little documentation; no custom schedule types | Sync overwrites good data with incomplete data | Autofill skips eligible students; no AV/attendant schedules yet |

### 16.2 Proposed improvements for Theo Manager (each needs your yes or no)

| # | Idea | Seen in | Fit with our design |
|---|---|---|---|
| I-01 | **Encryption always on, export always possible** | Contrast with Hourglass | Already true: export runs on the device after decryption. |
| I-02 | **No "last sync wins" overwrites:** merge field by field, and show a clear conflict screen when two people changed the same field | Lesson from the NW Scheduler complaints | Extends R-224. The main reliability risk for Cloud mode. |
| I-03 | **Draft, then publish** schedules: members see a schedule only after it is published | Organized | Fits: a "published" flag plus a server read rule. |
| I-04 | **Explain the assignment helper:** "why this person" and "why not that person" | Organized (users' requests) | Extends R-011. Pure `theo-core` logic. |
| I-05 | **Warnings that do not block** (same day, recent part) vs **absences that do block** | Hourglass, Organized | Refines R-012. |
| I-06 | **Accept or decline** an assigned part from the member's app | Hourglass | A sealed reply (R-327). The scheduler sees the status. |
| I-07 | **Family delegates:** a family head manages absences and reports for family members | Hourglass, NW Scheduler, Organized | Extends R-018: a delegate links accounts to several people. |
| I-08 | **Calendar export (`.ics`)** of my assignments, plus local reminders (first + final) | None of the three seem to have `.ics` | A real advantage, and it needs no backend (Q13). |
| I-09 | **One slip per assignment** (PDF or image) to send by messenger app | Organized | Fits M-13. Made on the device. |
| I-10 | **Custom duty and schedule types** from day one (for example sign-language interpreting or extra cleaning tasks) | Hourglass and Organized users' requests | Shapes the M-05 model: duty types are data, not code. |
| I-11 | **KML, GeoJSON and Territory Helper import** for territories | NW Scheduler | Extends R-044. |
| I-12 | **Import from other apps** (CSV, JSON exports of other tools) to make switching easy | Hourglass imports from other tools | Local parsing. Each format is a small parser in `theo-core`. |
| I-13 | **"Copy from another language"** when a workbook language is not available yet | NW Scheduler | Fits R-036 and R-037. |
| I-14 | **Device and session list** with "sign out this device" | Organized | Server-side session revocation, then domain rotation if needed. |
| I-15 | Public witnessing for **several congregations together** | Hourglass | **Defer.** It needs sharing across congregations, which is hard with E2E. |

## References

- Dioxus: https://dioxuslabs.com, https://github.com/DioxusLabs/dioxus/releases
- daisyUI without Node.js: https://daisyui.com/docs/install/standalone/
- SurrealDB Rust SDK: https://surrealdb.com/docs/sdk/rust/setup
- RFC 9106 (Argon2): https://www.rfc-editor.org/rfc/rfc9106
- FIPS 203 (ML-KEM), FIPS 204 (ML-DSA): https://csrc.nist.gov/pubs/fips/203/final, https://csrc.nist.gov/pubs/fips/204/final
- X-Wing KEM: https://datatracker.ietf.org/doc/draft-connolly-cfrg-xwing-kem/
- OWASP Password Storage Cheat Sheet: https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html
- EFF diceware wordlists: https://www.eff.org/dice
- jw.org Terms of Use: https://www.jw.org/en/terms-of-use/
- OSMF Tile Usage Policy: https://operations.osmfoundation.org/policies/tiles/
- PMTiles: https://docs.protomaps.com/pmtiles/
- PolyForm Strict 1.0.0: https://polyformproject.org/licenses/strict/1.0.0
- PolyForm Noncommercial 1.0.0: https://polyformproject.org/licenses/noncommercial/1.0.0
- Hourglass: https://www.hourglass-app.com/en/features, https://www.hourglass-app.com/en/security
- NW Scheduler: https://nwscheduler.com/frequently-asked-questions/, https://nwscheduler.com/jw-scheduler-security-and-privacy/
- Organized: https://guide.organized-app.com, https://github.com/sws2apps/organized-app
