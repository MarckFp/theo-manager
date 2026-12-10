# Theo Manager

A private app to organise a congregation of Jehovah's Witnesses: people and families, field service
groups, meeting schedules, territories, public witnessing, meetings for field service and field
service reports. One Rust codebase runs on the web, Windows, macOS, Linux, Android and iOS, in
English, Spanish, French and German.

> **Status: beta, not production-ready yet.** Data is encrypted end to end and stored on the
> device (Local) or on a server (Cloud), but some pages are still missing and the security design
> has not had an independent review. Try the built-in demo (invented data). See
> [What is missing](#what-is-missing) before you enter real personal data.

## Get the app

[<img src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" alt="Get it on Obtainium" height="54">](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/MarckFp/theo-manager)

- **Android:** tap the badge on the phone (with [Obtainium](https://github.com/ImranR98/Obtainium)
  installed): it installs the app from the GitHub releases and keeps it up to date. Or download
  the `.apk` from the [latest release](https://github.com/MarckFp/theo-manager/releases/latest).
- **Web, and iPhone or iPad:** open the [web app](https://marckfp.github.io/theo-manager/) and add
  it to the Home Screen; for the iOS app see [`docs/ios-install.md`](docs/ios-install.md).
- **Windows, macOS, Linux:** installers in the [latest release](https://github.com/MarckFp/theo-manager/releases/latest).

## Why it is different

| | |
|---|---|
| **No backend of our own** | The app is the whole product. A congregation is either **Local** (its data stays on one device) or **Cloud** (on a SurrealDB server, so members can share it). The server only stores encrypted data. |
| **End-to-end encrypted** | Only members' devices can read the data. Lose the congregation password, lose the data: there is no reset. |
| **Post-quantum** | Key exchange and signatures use hybrid post-quantum algorithms (X-Wing with ML-KEM-768, ML-DSA-65 with Ed25519), so recorded data stays safe later too. |
| **Least access** | Each member gets only the keys of the data their role needs. Publishers see their own assignments; only users with permissions see everyone's data. |
| **Your language** | English, Spanish, French and German. The app follows the device, the congregation's choice or your own. |
| **Consistent UI** | Every screen is built from one design system, `theo-ui`. A test fails the build if a screen writes its own markup or styles. |

The full design, with every decision and its reasons, is in [`REQUIREMENTS.md`](REQUIREMENTS.md).

## What works today

- **Accounts and congregations:** sign up on this device or on the Cloud, a congregation wizard
  (from zero, or from an export file),
  unlock with the congregation password or a passkey (fingerprint, face or PIN, in the browser),
  *Stay unlocked*, invites with roles and permissions, removing members, moving a congregation
  between this device and the Cloud. A Cloud account can create up to 3 congregations.
- **Home:** widgets you place (gaps allowed) and resize; Cloud accounts see the same arrangement on
  every device. Light, dark or system look, with a choice of themes.
- **Users:** all users with search and filters, the person page (family, privileges, emergency
  contacts, labels, field service reports), families, absences, people who moved away, privileges
  and permissions.
- **Meetings:** the midweek meeting with the workbook import from jw.org, meeting attendance, events.
- **Ministry:** field service reports with pioneers' goals and statistics, *My ministry* (a daily
  log that becomes your report, and a timer that keeps counting with the app closed), field service groups, territories with maps, public witnessing,
  meetings for field service, custom tasks.
- **Data:** export a whole congregation to one encrypted file and import it again; export lists
  to PDF, Word and CSV (also on phones).
- **Activity log** on the device and, for Cloud congregations, an audit log kept by the server.

## What is missing

| Area | State |
|---|---|
| Weekend meeting, public talks, outgoing talks | Not built yet (the menu shows "coming soon"). |
| Departments (audio and video, attendants, microphones, cleaning, maintenance), elderly care | Not built yet. The *Duties this week* widget shows sample data. |
| Fingerprint unlock in the desktop and phone apps | Simulated. The web app uses real passkeys; the apps need the systems' key stores. |
| Android app | Release 0.0.10 closes on start; fixed for the next release. The CI job *Android start check* starts the app in an emulator. |
| Security | No independent review of the cryptography and the server rules yet. |
| Packages | Android is signed; Windows and macOS packages are not. iOS has no App Store version (it needs the paid Apple Developer Program): use the web app, or the `.ipa` with AltStore or SideStore ([`docs/ios-install.md`](docs/ios-install.md)). |

## Stack

| Part | Choice |
|---|---|
| Language | Rust (edition 2024), no `unsafe` in our crates |
| UI | [Dioxus](https://dioxuslabs.com) 0.7: web (WebAssembly), desktop (system webview) and mobile |
| Styles | Tailwind CSS v4 + daisyUI 5, built with the standalone CLI (no Node.js) |
| Icons | Lucide shapes kept in `theo-ui/src/icon.rs` (see THIRD-PARTY.md) |
| Translations | `theo-i18n` (Fluent): English, Spanish, French, German |
| Storage | SQLite on desktop and phones, IndexedDB in the browser, SurrealDB 4 for Cloud congregations, behind one API (`theo-db`) |
| Cryptography | Argon2id, HKDF, XChaCha20-Poly1305, X-Wing (ML-KEM-768 + X25519), ML-DSA-65 + Ed25519 |

## Repository layout

One repository, one Cargo workspace:

| Path | What it is |
|---|---|
| [`theo-crypto/`](theo-crypto) | Cryptography: keys, envelopes, grants, invites, passphrases. |
| [`theo-db/`](theo-db) | Storage: one API over SQLite, IndexedDB, memory and SurrealDB; the server schema in `theo-db/surreal/schema.surql`. |
| [`theo-core/`](theo-core) | The domain: people, meetings, reports, territories, permissions, the encrypted store. |
| [`theo-i18n/`](theo-i18n) | Every text in every language, with the style rules and a glossary. |
| [`theo-ui/`](theo-ui) | The design system: components, page templates, icons, the stylesheet. |
| [`theo-app/`](theo-app) | The app: routes, screens and wiring for all platforms. |
| [`theo-e2e/`](theo-e2e) | Browser tests that drive the built web app (also run in CI). |
| [`docs/`](docs) | The data model (one file per module), the sharing design, self-hosting and release signing. |
| [`REQUIREMENTS.md`](REQUIREMENTS.md) | Requirements, architecture, security model and the decision log. |
| `scripts/` | Build helpers used by the release workflow. |
| `.github/` | CI, release workflow, issue and pull request templates. |

## Run it

The quickest start is a **GitHub Codespace** (or VS Code's *Dev Containers*): the repository's
[`.devcontainer`](.devcontainer) installs Rust, the Dioxus CLI, cargo-deny, the desktop libraries,
Chromium for the browser tests and Docker for a local SurrealDB. Otherwise, on your machine:

You need Rust (the version in `rust-toolchain.toml`) and the Dioxus CLI:

```sh
cargo install dioxus-cli --version 0.7.11 --locked
```

Then, from `theo-app/`:

```sh
dx serve --platform web --release   # browser, http://127.0.0.1:8080
dx serve --platform desktop         # native window
```

The debug web build is large and slow to load; use `--release` to see the real size. After you
change a component or `theo-ui/css/input.css`, rebuild the stylesheet with
`theo-ui/scripts/build-css.sh` (or `.ps1` on Windows) and commit `theo-ui/assets/theo-ui.css`.

**Cloud.** A build only offers the Cloud when `THEO_CLOUD_URL` is set when it is built (for example
`THEO_CLOUD_URL=http://127.0.0.1:8000 dx serve …`). No server address or credential is stored in
the repository. To run your own server, see [`docs/self-hosting.md`](docs/self-hosting.md).

## Checks

The same checks run in CI on every push:

```sh
cargo clippy --workspace --all-targets -- -D warnings -A unreachable-code
cargo clippy -p theo-app --target wasm32-unknown-unknown -- -D warnings -A unreachable-code
cargo test --workspace     # unit tests, UI rules, every text in every language
cargo deny check           # known vulnerabilities, licences
```

With a local SurrealDB (see the top of `theo-db/tests/surreal.rs`), `THEO_SURREAL_URL=http://127.0.0.1:8000`
also runs the tests against a real server. The browser tests are described in
[`theo-e2e/README.md`](theo-e2e/README.md).

## Releases

Publishing a GitHub release with a tag like `v0.2.0` on `main` starts
[`.github/workflows/release.yml`](.github/workflows/release.yml). It builds the app for Windows,
macOS, Linux (x64 and ARM64), Android and iOS, attaches the packages to the release, and deploys
the web app to GitHub Pages. Android packages are signed when the signing secrets are set (see
[`docs/release-signing.md`](docs/release-signing.md)).

### Android with Obtainium

[Obtainium](https://github.com/ImranR98/Obtainium) installs the Android app from the GitHub
releases and keeps it up to date. With Obtainium installed on the phone, open this link there:

[<img src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" alt="Get it on Obtainium" height="54">](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/MarckFp/theo-manager)

Or add the app by hand in Obtainium with the address `https://github.com/MarckFp/theo-manager`.

### iPhone and iPad

Not in the App Store. Add the web app to the Home Screen from Safari, or install the release's
`.ipa` with AltStore or SideStore: see [`docs/ios-install.md`](docs/ios-install.md).

## Contributing

Contributions are welcome. Read [`CONTRIBUTING.md`](CONTRIBUTING.md) first: it explains the UI
rules, how to run the checks, and why demo data must be invented. Report security problems
privately, as described in [`SECURITY.md`](SECURITY.md).

## Licence

Source-available, not open source: you may read, clone, fork and contribute, but not publish
copies or builds. See [`LICENSE.md`](LICENSE.md) (PolyForm Strict 1.0.0 with an addendum for
contributions and congregations).

Theo Manager is an independent project. It is not made, endorsed or supported by Jehovah's
Witnesses or the Watch Tower Bible and Tract Society.
