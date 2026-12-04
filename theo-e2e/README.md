# theo-e2e

Browser tests of the built web app. They start headless Chrome (or Chromium or Edge), drive it
through the DevTools protocol like a user, and check what the screens show. CI runs them on every
push (job *Browser tests*).

| Test | What it checks |
|---|---|
| `every_page_opens_with_its_texts` | The demo opens; every page has its title, shows no text id instead of a text, and throws no JavaScript error. |
| `the_users_language_is_used` | Choosing Spanish in *Me* shows Spanish (and `<html lang="es">`). |
| `a_local_account_creates_a_congregation` | A new account on this device creates a Local congregation (stored in the browser) and adds a person. |
| `an_export_file_starts_a_new_congregation` | An export of the demo creates a new congregation in the wizard (*From an export file*), with all its people. |
| `the_tablet_rail_opens_sections_on_click_and_pages_on_hover` | At tablet width, hovering a section in the icon rail shows its pages and clicking it opens the section. |
| `a_widget_can_be_left_with_empty_space` | On a wide screen a home widget dropped on an empty cell stays there, leaving a gap. |
| `map_images_can_be_turned_off_and_on` | Turning map images off and on (slowly, then quickly) never stops the app. |
| `the_home_layout_follows_a_cloud_account` | Cloud only: the home layout arranged on one device shows on a second device of the same account. |

## Run them

1. Build the web app. For the Cloud test, build it with the address of a SurrealDB server that has
   the schema (see the top of `theo-db/tests/surreal.rs` for a local one):

   ```sh
   cd theo-app
   THEO_CLOUD_URL=http://127.0.0.1:8000 dx build --release --platform web
   ```

2. Run the tests with the build's folder. They need Chrome, Chromium or Edge; set
   `THEO_E2E_CHROME` to the browser's path if it is somewhere unusual.

   ```sh
   THEO_E2E_DIST=target/dx/theo-manager/release/web/public \
   THEO_E2E_CLOUD=1 \
   cargo test -p theo-e2e -- --test-threads=1
   ```

Without `THEO_E2E_DIST` the tests are skipped, so `cargo test --workspace` stays fast. The tests
serve the build themselves on a free local port, so nothing else needs to run (except the
SurrealDB server for the Cloud test).
