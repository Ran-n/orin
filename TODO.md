[//]: # ( ---------------------------------------------------------------------- )
[//]: # (+ Authors: 	Ran# <ran.hash@proton.me> )
[//]: # (+ Created: 	2026/11/12 13:19:21.692778 )
[//]: # (+ Revised: 	2026/11/25 17:32:14.144088 )
[//]: # ( ---------------------------------------------------------------------- )

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **8** | **6** |

Next item number: 64

## Index

- [36. Ship installers for Linux and macOS](#36-ship-installers-for-linux-and-macos)
- [38. Run the rendered UI tests on Linux and macOS](#38-run-the-rendered-ui-tests-on-linux-and-macos)
- [58. Build the account service: accounts, sign-in and recovery](#58-build-the-account-service-accounts-sign-in-and-recovery)
- [59. Store a profile picture and preferences in the account service](#59-store-a-profile-picture-and-preferences-in-the-account-service)
- [60. Run the account service on the owner's home server](#60-run-the-account-service-on-the-owners-home-server)
- [61. Sign in to an Orin account from the app](#61-sign-in-to-an-orin-account-from-the-app)
- [62. Show and change the profile picture and display name](#62-show-and-change-the-profile-picture-and-display-name)
- [63. Sync preferences with the Orin account](#63-sync-preferences-with-the-orin-account)

## Adding an item

- Write for someone who has never seen the conversation: what happens today,
  what should happen instead, and why each non-obvious decision was made.
- Be concrete: real file paths, names, sizes, colours, keys. No open "maybe";
  if the implementer must choose, say how to choose and how to check.
- Use the template below. Implementation is a numbered list of steps in the
  order to do them; Done when is a checklist.
- Number it with "Next item number" above, then increase that number.
- File order is priority: the first item is the next one to do.
- Numbers ascend in file order. Deleting leaves a gap; when adding at the top
  or moving an item breaks the order, renumber every item in file order (from
  the lowest number in use) and update every reference to them.
- Keep the Index in file order: one `- [<n>. title](#anchor)` line per item;
  update it whenever an item is added, retitled, moved or deleted.
- Keep the count table above the Index equal to the items here and in
  `BACKLOG.md`, in both files; update it whenever an item is added, deleted,
  promoted or parked.
- Screenshots go in `docs/todo/<n>-<slug>.png`, linked from the item.
- Split anything bigger than one sitting into items that ship alone.

## Implementing an item

1. Read the whole item and every file it names; check `git status` first.
2. If the code has drifted from the item, adapt and note it; if the item
   contradicts a newer decision, ask before building.
3. Do the Implementation steps in order.
4. Write the listed tests, plus any others the change needs.
5. Lint, format, update file headers and run the full test suite until clean.
6. For visible changes, run the app and check it in the states the item names.
7. Update the listed docs; write the changelog line when committing.
8. Tick every Done when line, with evidence.
9. Delete the item, its Index line and its screenshots; add follow-up work as
   new items here and do them in the same run (`BACKLOG.md` only for a
   genuinely unplanned new idea, never for follow-ups).

## Template

```markdown
## <n>. <short imperative title>

**Why:** what happens today and what is wrong with it.
**Goal:** the result, as the user will see it.

### Behaviour
- One bullet per case, edge cases included.

### Out of scope
- What this item deliberately doesn't change.

### Implementation
1. `<path>`: what changes and why.

### Tests
- `<test file>`: each case and what it proves.

### Docs
- `<doc file>`: what to change. Changelog: "<line>".

### Done when
- [ ] Checkable result.
```

---

## 36. Ship installers for Linux and macOS

**Why:** `feedback_build_matrix.md` wants a portable build **and** an installer for every supported platform. Orin
supports Windows, Linux and macOS (`TARGETS` in `crates/model/update/src/target.rs`), but only Windows has an installer
(`packaging/windows/`); Linux and macOS ship the portable binary alone.
**Goal:** the Linux and macOS releases each carry an installer that installs per user, without a password, that the
in-app updater can replace, with its own test script run by CI.

### Behaviour
- Installs into a user-writable folder, never needing `sudo` or an administrator password.
- The installed program is the portable binary renamed to `orin`, so the updater replaces it in place.
- Adds the system's app entry (Linux: a `.desktop` file and icon under `~/.local/share`; macOS: `Orin.app` in
  `~/Applications`), and an uninstall path that leaves the user's settings.
- Asset names `orin-<version>-linux-x86_64-setup.<ext>` and `orin-<version>-macos-aarch64-setup.<ext>`, each with
  `.b3` and `.minisig`.

### Out of scope
- Code-signing or notarising for macOS (no certificate); the README's Gatekeeper note stays.

### Implementation
1. Ask the owner with AskUserQuestion which format each system gets (the rule leaves it open: Linux a per-user
   install script, `.deb` or AppImage; macOS a `.dmg` with the `.app`, or a `.pkg` set to install for the user
   only). Recommend the forms that keep the per-user, updater-can-replace rule: a self-extracting per-user
   install script for Linux and a `.dmg` holding `Orin.app` for macOS.
2. `packaging/linux/build-installer.sh` and `packaging/macos/build-installer.sh`: read the version from
   `Cargo.toml`, take binary and output folder as options, fail when the file wasn't produced, print its path.
3. `packaging/linux/test-installer.sh` and `packaging/macos/test-installer.sh`: the checks the rule lists (refuse
   when a real install exists, install into a scratch folder, check entry, icon and `orin --version`, reinstall,
   uninstall leaves nothing, clean up, never delete outside the build folder).
4. `.github/workflows/release.yml`: build and test the installer on the Linux and macOS runners; raise the expected
   file count.
5. `crates/model/update/src/registration/`: the installed copy's version record, where the format has one.

### Tests
- The two test scripts above, run in CI on every tag.
- `crates/model/update/` tests for any registration code the format needs.

### Docs
- `README.md` download table (installer marked as the pick on each system), `docs/user-guide.md`,
  `docs/development.md` "Releases". Changelog: "Linux and macOS now have installers."

### Progress (2026-11-18)
- The owner chose a self-extracting per-user script for Linux (`orin-<version>-linux-x86_64-setup.sh`, into
  `~/.local/bin`, a `.desktop` entry and icon under `~/.local/share`, `--uninstall` keeps settings, refuses root) and a
  `.dmg` holding `Orin.app` for macOS (`orin-<version>-macos-aarch64-setup.dmg`, dragged into `~/Applications`).
- Built: `packaging/unix-common.sh`, `packaging/{linux,macos}/{build,test}-installer.sh`, `packaging/linux/install.sh`,
  the release workflow's build-and-test step on both runners with `.b3`, the publish count 14 → 18, README, user guide
  and development guide. The Linux build and test pass locally (Git Bash and `dash`); shellcheck is clean.
- Step 5 done (2026-11-21): `crates/model/update/src/bundle.rs` rewrites the `.app`'s `Info.plist` version at start-up
  after an in-app update (`orin-ui-update` `tidy_after_updates`), with tests.
- Left: the first tag build (the macOS scripts and `hdiutil`/`iconutil` are untested off a Mac). Set the scripts'
  executable bit (`git update-index --chmod=+x packaging/**/*.sh`) when committing.
- On hold (owner, 2026-11-22): only GitHub's Linux and macOS runners can prove this, and they need the work pushed;
  the owner wants it left for their next `dbp`, so finish it in that run (the tag build is the first Done-when).

### Done when
- [ ] A tag build produces and tests both installers; the release carries them with `.b3` and `.minisig`.
- [x] README, user guide and development guide list them.

## 38. Run the rendered UI tests on Linux and macOS

**Why:** `feedback_tests_rendered_ui.md` ("Same test depth on every UI target") wants the same rendered suite on
every target the app ships. Orin ships Linux and macOS builds, but `crates/app/orin/tests/desktop.rs` starts with
`#![cfg(all(target_os = "windows", feature = "desktop"))]`: the driver, the cloaked window and the `PrintWindow`
capture are Windows-only, so Linux and macOS have no rendered tests at all.
**Goal:** the same rendered flows run on Linux and macOS, with each target's own baselines, without moving the real
mouse or keyboard and without showing the window.

### Behaviour
- One driver protocol (`tests/rendered/protocol.rs`) and one set of flows; one window adapter per system.
- Linux: run under a virtual display (Xvfb or a headless Wayland compositor) so nothing shows; capture from it.
- macOS: an off-screen window captured with the window-server API.
- Baselines per target under `tests/rendered/baselines/<target>/`.

### Out of scope
- Making the window adapters part of the app; they stay in the test crate.

### Implementation
1. `crates/app/orin/tests/rendered/window.rs` and `capture.rs`: split the Windows code behind a `Window` trait (show
   hidden, capture, close); add the Linux and macOS adapters.
2. `desktop.rs`: drop the Windows-only `cfg`, keep `desktop`.
3. Record and review the Linux and macOS baselines.
4. `.github/workflows/ci.yml`: run the rendered suite on the Linux and macOS runners.

### Tests
- The whole rendered suite on each system.

### Docs
- `docs/development.md`: how to run and update the rendered suite on each system. Changelog: none.

### Progress (2026-11-22)
- On hold (owner): the Linux and macOS adapters can only be proven on GitHub's runners, which need the work pushed;
  the owner wants it left for their next `dbp`, so do this item in that run.

### Done when
- [ ] The rendered suite passes on Windows, Linux and macOS with reviewed baselines, in CI.

## 58. Build the account service: accounts, sign-in and recovery

**Why:** Orin has no account: the title bar's Accounts menu shows "Not signed in · Orin accounts are coming later" and a
disabled "Sign in to sync settings…" (`crates/ui/workspace/src/menus/account_menu.rs`). The owner asked (2026-11-25) for
basic accounts with a profile picture and saved preferences, on a backend light enough for their small home server.
First of six items (58 to 63), done in order; each ships alone.
**Goal:** a new repository, `orin-backend`, with a service that registers, signs in, signs out and recovers accounts.

### Decisions by the owner (2026-11-25)
- **Optional account.** Orin works fully without one; signing in only adds the picture and synced preferences.
- **Username and password.** No email and no outside sign-in.
- **Rust + axum**, in a **separate repository**.

### Behaviour
- JSON over HTTP under `/v1`; every error is `{"error": {"code": "<snake_case>", "message": "<sentence>"}}`.
- `POST /v1/accounts` `{username, password, device_name}` → 201 `{token, recovery_code, account}`. Username: lower-cased,
  then 3 to 32 of `a-z 0-9 _ -`, starting with a letter; otherwise 422 `bad_username`; taken → 409 `username_taken`.
  Password: 10 to 128 characters, not equal to the username; otherwise 422 `weak_password`.
- `POST /v1/sessions` `{username, password, device_name}` → 201 `{token, account}`. A wrong password and an unknown
  username both give 401 `wrong_credentials` after the same work (an unknown username is checked against a fixed dummy
  hash), so sign-in doesn't tell who has an account.
- `DELETE /v1/sessions/current` → 204. `GET /v1/sessions` lists device name, created, last used and `current`.
  `DELETE /v1/sessions` signs out every other device in one call.
- `POST /v1/accounts/recover` `{username, recovery_code, new_password, device_name}` → 200 with a new token and a new
  recovery code; every other session ends. Without email the code is the only way back in: 160 random bits, shown once
  as 8 groups of 4 base32 characters, accepted in any case, with or without dashes.
- `PUT /v1/account/password` `{current_password, new_password}` → 204; every other session ends.
- `DELETE /v1/account` `{password}` → 204; every row of the account goes with it.
- `GET /v1/account` → `account`: `{username, display_name, created_at, picture_revision}` (the last is `null` until
  item 59).
- `GET /healthz` → 200 only when the database answers; 503 otherwise.
- Tokens are 256 random bits, sent as `Authorization: Bearer`. A session ends 180 days after its last use; the last-used
  time is written at most once a day, because the server's disk is an SD card.
- Limits: 5 failed sign-ins or recoveries per username and 20 per client address in 15 minutes → 429 with
  `Retry-After`; 5 new accounts per address per day; at most `ORIN_BACKEND_MAX_ACCOUNTS` (default 1,000) accounts → 403
  `registration_closed`. Counters live in memory, in a map of at most 10,000 entries (oldest dropped). The client
  address is `CF-Connecting-IP`, trusted because the service listens on loopback only, behind the tunnel.
- Bodies over 16 KiB → 413 (item 59 raises it for pictures and preferences).
- SIGTERM and Ctrl+C stop it cleanly: requests in flight finish (at most 10 s) and the pool closes.

### Out of scope
- Email, two-factor, sign-in with other services, admin screens, public profiles, teams.
- Picture and preferences (item 59), deployment (item 60), the app (items 61 to 63).

### Implementation
1. No skeleton is approved for Rust + axum (`feedback_source_organization.md`). Propose this one with AskUserQuestion
   before creating anything, then save it under "Approved skeletons": the Rust + gpui tree with `api/` in place of `ui/`:
   `crates/app/orin-backend` (main, configuration, logging, wiring), `crates/model/{accounts,profiles,preferences}`
   (rules, and the repository trait each needs), `crates/api/{shared,accounts,profiles,preferences}` (axum routes),
   `crates/platform/{database,passwords}`, `migrations/`; `members = ["crates/*/*"]`. `platform/database` implements the
   model's traits so model crates never see `sqlx`; that makes `platform/` depend on `model/`, against the skeleton's
   "platform → the OS only", so say so in the proposal.
2. Create the repository next to Orin's, following `feedback_new_repo_scaffold.md` (PBL license, README, CHANGELOG,
   CONTRIBUTING, CONTRIBUTORS, branch `main`, gitleaks hooks, file headers). Ask its visibility when it is first pushed.
3. Copy Orin's `clippy.toml`, `[workspace.lints]` and pinned toolchain, so the clean-code limits match.
4. Dependencies (versions on crates.io on 2026-11-25; take the newest at the time): `axum` 0.8, `tokio` (2 worker
   threads), `sqlx` 0.9 (`postgres`, `migrate`, `macros`; 2 connections at most), `argon2` 0.6, `blake3`, `getrandom`,
   `serde`, `thiserror`, `tracing`, `tracing-subscriber` (JSON). Turn off unused default features: memory is the limit.
5. `migrations/0001_accounts.sql` (PostgreSQL 17), in BCNF: `accounts(id bigint identity pk, username text unique,
   display_name text null, password_hash text, recovery_hash bytea, created_at timestamptz)` and `sessions(id bigint
   identity pk, account_id → accounts on delete cascade, token_hash bytea unique, device_name text, created_at,
   last_used_at)`. No `expires_at`: it depends on `last_used_at`, which is not a key, so it is computed.
6. `crates/platform/passwords`: Argon2id with OWASP's minimum (19 MiB, 2 iterations, parallelism 1) on
   `spawn_blocking`, behind a semaphore of **one**, at most 8 waiting (more → 503 `busy`), so hashing never holds more
   than 19 MiB. Tokens and recovery codes are stored as BLAKE3 hashes: they are random, so a slow hash adds nothing.
7. `crates/model/accounts`: username, password, recovery-code and token types that can only be built valid; `Debug` of
   every secret prints `[redacted]`. The rules above as plain functions with the clock passed in.
8. `crates/api/*`: the routes, the bearer extractor, one place for the error mapping, and the rate limits.
9. `crates/app/orin-backend`: `ORIN_BACKEND_DATABASE_URL`, `ORIN_BACKEND_LISTEN` (default `127.0.0.1:8090`),
   `ORIN_BACKEND_MAX_ACCOUNTS` and `ORIN_BACKEND_LOG`, all in `.env.example`; migrations run at start-up; a bad value
   stops the start with a sentence; `--version`. Logs name account ids, never usernames, secrets or addresses.
10. `docs/api.md`: every route, its body, answers and error codes. `contract/*.json`: one golden request and answer per
    route; Orin copies these (item 61), so the two repositories can't drift without a failing test.
11. `.github/workflows/ci.yml`: format, clippy with `-D warnings`, tests against a PostgreSQL 17 service, a coverage gate
    at the first measured whole number; actions pinned by commit, as in Orin.

### Tests
- Unit: username and password limits at and one past each edge; recovery code in lower case, with and without dashes;
  redacted `Debug`; expiry at 180 days minus and plus a second; every rate limit, with a fake clock.
- Property (`proptest`): an accepted username stays the same when normalised again; recovery codes round-trip.
- Integration, real PostgreSQL: every route's success and each error code; missing and expired bearer; two
  registrations of one name at once give one 201 and one 409; deleting an account leaves no row; recovery ends the other
  sessions and the old code stops working; a session used twice in a day is written once.
- Migrations: up on an empty database; run again on a full one changes nothing.
- Contract: every route's answer equals its file in `contract/`.
- Logging: a failed sign-in logs at `warn` without the username; no secret reaches a log line; a database failure logs at
  `error` and answers 503.
- Lifecycle: SIGTERM during a request finishes it and exits 0. Entry point: each bad variable stops the start.
- Boundaries: a test like Orin's `crates/app/orin/tests/component_boundaries.rs` for the layers in step 1.

### Docs
- The new repository's `README.md`, `docs/api.md`, `docs/design-decisions.md` (Rust + axum instead of the default FastAPI
  stack, for memory; username and password without email; the skeleton). Changelog (there): "First version of the
  account service."

### Done when
- [ ] The owner approved the skeleton, and it is saved with the other approved ones.
- [ ] Format, clippy and every test pass in the new repository, coverage gate included.
- [ ] Register, sign out, sign in, recover and delete work with `curl` against the running service.
- [ ] Resident memory is under 25 MiB idle and under 60 MiB during 50 sign-ins at once; the figures are in its README.

## 59. Store a profile picture and preferences in the account service

**Why:** after item 58 an account is only a name and a password. The owner wants a profile picture and saved preferences.
**Goal:** the account service keeps each account's display name, one picture, and one preferences document.

### Behaviour
- `PATCH /v1/account` `{display_name}` → `account`; 1 to 40 characters after trimming, no control characters; `null`
  puts the username back.
- `PUT /v1/account/picture`, `Content-Type: image/png`, at most 128 KiB, exactly 256 × 256 → 200 `account`; otherwise 413
  `too_large`, 415 `not_png` or 422 `wrong_size`. The app crops, resizes and re-encodes (item 62): that keeps the
  server light, and location data in a photo never leaves the computer.
- `GET /v1/account/picture` → the PNG, with its revision as `ETag`; `If-None-Match` → 304; none → 404 `no_picture`.
  `DELETE` → 204. Only its owner can read a picture: there are no public profiles.
- `GET /v1/preferences` → `{revision, document}`; `{0, null}` when nothing was saved. `DELETE` → 204.
- `PUT /v1/preferences` with `If-Match: <revision>` and an object of at most 32 KiB → 200 `{revision}`, one higher. A
  stale revision → 412 `preferences_changed` with the current `{revision, document}`, so the app can merge without
  asking again. No `If-Match` → 428.
- The server checks only the document's size and that it is an object, so a new preference in Orin needs no server
  release.

### Out of scope
- Picture history, animated pictures, sharing a picture, per-device preferences, storing projects or conversations.

### Implementation
1. `migrations/0002_profiles.sql`: `pictures(account_id pk → accounts on delete cascade, png bytea, revision bigint)` and
   `preferences(account_id pk → accounts on delete cascade, document jsonb null, revision bigint)`. BCNF: the only
   determinant is the key. `document` is one opaque value to the server; record that in the design decisions. Picture
   revisions come from a sequence, so a re-upload never reuses a number a cached copy has; deleted preferences keep
   their row with a `null` document and a higher revision, for the same reason.
2. `crates/model/profiles`: display name and picture types. Read the PNG's header and refuse any size but 256 × 256 before
   decoding (`png` crate), so a small file can't expand into a large allocation.
3. `crates/model/preferences`: the revision rule, as one `UPDATE … WHERE revision = $n` with no read first, so two
   devices saving at once can't both win.
4. `crates/api/{profiles,preferences}`: the routes, with the 128 KiB and 32 KiB limits on those two routes only.
5. `docs/api.md` and `contract/*.json`: the new routes.

### Tests
- Unit: display name edges; a 255 × 256 and a 257 × 257 picture, a JPEG renamed to PNG, a cut-off PNG and a PNG declaring
  60,000 × 60,000 are each refused, the last without allocating for it.
- Property: random bytes never panic the picture check; a document round-trips unchanged.
- Integration, real PostgreSQL: each route's success and error codes; 304 on a matching `ETag`; account A can't read
  account B's data; two `PUT`s with one revision give one 200 and one 412; deleting the account deletes both rows;
  delete then upload gives a higher revision.
- Migrations: from 0001 with accounts in it, the accounts are untouched. Contract: the new golden files.

### Docs
- The service's `docs/api.md` and `docs/design-decisions.md`. Changelog (there): "Accounts have a display name, a profile
  picture and saved preferences."

### Done when
- [ ] Every test passes and the coverage gate holds.
- [ ] Memory stays within item 58's budgets while 10 pictures are uploaded at once.

## 60. Run the account service on the owner's home server

**Why:** items 58 and 59 run only on a developer's computer. The owner wants the service on the small home server that
already runs another one, whose memory must stay free.
**Goal:** `https://orin-api.breren.com` answers, restarts by itself, is backed up, and stays within a memory budget.

### Behaviour
- Follows "Adding a service" in the owner's home-server notes (global memory, `reference_pi_server.md`), which also hold
  the addresses and access. Those never go into either repository.
- Its own system user, systemd unit, loopback port, PostgreSQL role and database (in the PostgreSQL already running) and
  backups. Nothing of the other service's is read or changed.
- `MemoryHigh=64M` and `MemoryMax=96M`, so a leak ends this service and never the neighbour.
- A nightly dump, the newest 14 kept.
- Updating is one command, which keeps the previous binary and puts it back when `/healthz` doesn't answer in 30 s.

### Out of scope
- Other hosts, containers, a staging server, a status page.

### Implementation
1. `orin-backend/.github/workflows/release.yml`: on a tag, build `aarch64-unknown-linux-musl` and
   `x86_64-unknown-linux-musl` (static, so they don't depend on the server's libc), named
   `orin-backend-<version>-linux-<arch>-portable`, with `.b3` and `.minisig`. A server has no window, so no installer and
   no in-app updater: record that departure from `feedback_build_matrix.md`; step 4 replaces both.
2. `orin-backend/packaging/linux/orin-backend.service`: `EnvironmentFile` readable only by root and the service's user,
   the memory limits, `Restart=on-failure`, `NoNewPrivileges=yes`, `ProtectSystem=strict`, `ProtectHome=yes`,
   `PrivateTmp=yes`, `RestrictAddressFamilies=AF_INET AF_UNIX`, an empty `CapabilityBoundingSet=`.
3. `orin-backend/packaging/linux/backup.{service,timer,sh}`: `pg_dump -Fc` of its own database, mode 0600, 14 kept; a failed
   dump fails the unit, so `systemctl --failed` shows it.
4. `orin-backend/packaging/linux/deploy.sh`: takes a binary, checks its signature and BLAKE3, installs it beside the old
   one, switches, waits for `/healthz`, rolls back on failure. The host is an argument, never in the file.
5. Ask with AskUserQuestion before the first deployment: it makes the service public. Then check the server's free
   memory and taken ports, and use the first free port from 8090.
6. Add the hostname to the existing tunnel as the notes describe, validate, restart, and check the neighbour still answers.
7. Cloudflare: a rate-limiting rule on `/v1/sessions` and `/v1/accounts*`; no caching of `/v1/*`.

### Tests
- `packaging/linux/test-deploy.sh`, in CI against a scratch folder: installs, rolls back on a failing health check, refuses
  a wrong signature. `shellcheck` on every script; `systemd-analyze verify` on the units.
- On the server, results in the reply: register, sign in, upload and delete through the public name; stop PostgreSQL and
  see 503, start it and see it recover; a reboot brings the service back; a dump restored into a scratch database has
  the same row counts.

### Docs
- `orin-backend/docs/deployment.md`, without private details. A line for the service in the owner's home-server notes.
  Changelog (there): "Deployment scripts for a small Linux server."

### Done when
- [ ] `https://orin-api.breren.com/healthz` answers 200 from outside the home network.
- [ ] A day after deployment its resident memory is under 40 MiB and the neighbour has the free memory its notes ask for.
- [ ] A backup was restored, and a rollback was tried.

## 61. Sign in to an Orin account from the app

**Why:** the Accounts menu's profile is a placeholder (ADR-008). With the service up (item 60), the app can use it.
**Goal:** from Settings › Accounts the user creates an account, signs in, recovers it, signs out or deletes it, and Orin
stays signed in between runs. Without an account nothing changes.

### Behaviour
- **Accounts menu, signed out:** the avatar circle, "Not signed in", "Sign in to keep your preferences on every
  computer" (until item 63 ships: "Orin works without an account"), and an enabled "Sign in to Orin…" in place of
  `account-menu-sync`. It opens Settings › Accounts.
- **Accounts menu, signed in:** the avatar, the username, then "Manage account…" and "Sign out". The agents' rows below
  don't change.
- **Settings › Accounts:** an "Orin account" card above the agents' cards, edited in place, with no dialog. Signed out: a
  Sign in / Create account switch, Username, Password (masked, with a show/hide eye), and the primary button on a row of
  its own. "Forgot password?" is a small link that shows the recovery fields in the same card.
- **After registering or recovering:** the recovery code with Copy and "I saved it". It stays shown until that is
  pressed, also after leaving and returning to the page in this run; it is never written to disk.
- **Signed in:** username, Change password, the signed-in devices with "Sign out other devices", Sign out, and Delete
  account, which asks for the password in place, in the danger colour, and says what is deleted.
- The primary button is disabled and dimmed until the fields meet the service's rules; what is missing is said under
  the field. While a request runs the card shows it, its buttons are disabled, and Esc cancels.
- **Errors** are a sentence in the card, one per code. Unreachable: "Orin's account service can't be reached. Orin works
  without it." A 429 says how long to wait. The rest of Orin is never blocked.
- **A 401 with a saved token** (signed out from another device): the card says so, the token is deleted, and local
  preferences stay as they are.
- **The token** is kept in the system's credential store (Windows Credential Manager, macOS Keychain, Linux Secret
  Service), never in `workspace.json`. Without a store the sign-in lasts for this run, and the card says why.
- **Orin makes no request to the service until the user signs in.** After that, one at start-up, after the first frame
  and off the UI thread. Quitting cancels a running request and never waits for the network.

### Out of scope
- Picture (item 62), preference sync (item 63), any sign-in wall or first-run prompt, keeping agents' credentials.

### Implementation
1. Check item 60 is live. Record the decision: `docs/design-decisions.md` **ADR-012: An Optional Orin Account**, a pointer to
   it from ADR-007's and ADR-008's account lines, and the owner's project specification in memory (its "no Orin account"
   lines; the owner chose this on 2026-11-25).
2. `crates/platform/http` (`orin-http`): move the agent builder and the failure wording (`network`) out of
   `crates/model/update/src/source/http.rs`, so both clients share timeouts, the HTTPS rule and the sentences.
   `orin-update` uses it with no change in behaviour; its tests pass unedited.
3. `crates/platform/credentials` (`orin-credentials`): a `CredentialStore` trait (`read`, `write`, `delete`), the system
   store with `keyring` (4.2 on 2026-11-25, native backends only; the release binary may grow by at most 1 MiB), and an
   in-memory one behind `test-support`. The test driver always uses the in-memory one.
4. `crates/model/account` (`orin-account`): `AccountClient` (blocking `ureq`, through `orin-http`), request and answer
   types, `AccountError` with a variant per code, secrets with a redacted `Debug`, the field rules, and
   `testing::FakeService` behind `test-support`. Base URL `https://orin-api.breren.com`; debug builds honour
   `ORIN_ACCOUNT_SERVICE` (plain HTTP allowed), as with `ORIN_UPDATE_SOURCES`; list it in `.env.example`
   (`crates/app/orin/tests/env_example.rs` checks). Copy the service's `contract/*.json` to
   `crates/model/account/tests/golden/`.
5. `crates/model/settings/src/model/account.rs`: `AccountSettings { username: Option<String> }` in `WorkspaceSettings` as
   `account`, absent in older files (no schema bump, like `keymap`), limited in `validate.rs` and `savable.rs`. The first
   frame can then show the name without a request.
6. `crates/ui/shared/src/editor/`: a masked mode for `TextEditor::prompt`: one bullet drawn and measured per grapheme, one
   line, copy and cut do nothing, no undo history, and its text never in the driver's state.
7. `crates/ui/account` (`orin-ui-account`): `OrinAccount`, the entity with the state machine (signed out, working, showing
   the recovery code, signed in, unreachable), and `OrinAccountSection`, the card. Requests run on a dedicated
   `orin-account` thread, as the updater's do, so a slow one holds no slot of the shared pool. Answers return as a new
   `Event::OrinAccount` in `crates/ui/shared/src/events.rs` (`Event::Accounts` is the agents'), with a generation, so a
   cancelled request's late answer is dropped.
8. `crates/ui/workspace/src/workspace/assembly/entities.rs` and `entities/shell.rs`: build the entity. Add `orin_account:
   AnyView` to `PageParts` (`crates/ui/settings/src/settings_page.rs`) and draw it above `accounts` in
   `settings_page/content.rs`. `assembly/connect.rs`: observe it.
9. `crates/ui/workspace/src/menus/account_menu.rs`: the two menus; delete `SYNC_UNAVAILABLE`, `sync_item` and the
   placeholder lines. Keep `account-menu-manage` (the agents'); add `account-menu-sign-in`, `account-menu-orin` and
   `account-menu-sign-out`.
10. `crates/ui/workspace/src/shutdown/cleanup.rs`: cancel the request and join its thread within the existing limit.
11. `crates/ui/workspace/src/driver/state.rs`: `orin_account` (state, username, error code; never a secret).
12. Log through the target `orin::account`: codes and outcomes, never usernames, tokens, passwords or recovery codes.
    The interface is English only, so there are no locale files to update.

### Tests
- Unit: every code's sentence; field rules at their edges; every transition of the state machine, refused ones included;
  a late answer after Cancel changes nothing; redacted `Debug`.
- Property: text typed into a masked field never appears in the driver's state, the log or the clipboard.
- Contract: requests and parsed answers equal the golden files; an unknown field in an answer is ignored.
- Integration, with a local stand-in like `orin-update`'s `FixtureServer`: success and each error of every call; a hung
  server, a cut-off answer, an oversized one; plain HTTP refused in a release build.
- Settings: an older file without `account` loads; the golden `workspace-v3.json` still loads; limits hold.
- Credentials: write, read and delete in memory; an unavailable store keeps the sign-in for the run; an ignored `live` test
  of the real store that cleans up after itself.
- Component: card and menu in each state; disabled buttons dimmed; keyboard order; Esc.
- Rendered (`crates/app/orin/tests/rendered/orin_account_flow.rs`, page object `pages/orin_account.rs`, entries in
  `tests/desktop/settings.rs`): create, save the code, sign out, sign in, wrong password, recover, unreachable, delete,
  against the stand-in, with reviewed light and dark baselines and invented usernames. Update `workspace_flow.rs` and
  `assertions/tests.rs` (both name `account-menu-sync`) and the `account-menu-1280` baseline.
- `desktop_real`: Tab through the form and type a password.
- Network: a whole run without an account makes no request to the stand-in.
- Shutdown: every quit path while a request hangs ends within the limit. `component_boundaries` passes.
- Budgets: `resources` stays within its limits, signed in and signed out.

### Docs
- `README.md`: "Uses the agents you already have", Privacy ("No account, no telemetry" and the network line) and the FAQ "Do I
  need an Orin account or API key?": not needed; optional; what it stores.
- `docs/vision.md`: "It adds no account…" and the out-of-scope "user accounts": an optional one, never required.
- `docs/user-guide.md`: the Accounts menu and Settings › Accounts paragraphs and the data section: the card, what is stored
  where, that the connection passes through Cloudflare, which decrypts it on the way, and that losing both the
  password and the recovery code loses the account.
- `docs/design-decisions.md`: ADR-012, and rows 5 and 6 of "Implementation Status of Open Areas".
- `docs/development.md`: the new crates, the variable, and running against a local service.
- Changelog: "You can create an optional Orin account and sign in from Settings › Accounts."

### Done when
- [ ] Every flow works against the live service and the stand-in, in light and dark.
- [ ] The token is in the system's credential store; `workspace.json` and the log hold no secret.
- [ ] Signed out, Orin makes no new request, and every document that said "no account" says "optional".
- [ ] Format, clippy, headless and rendered tests pass.

## 62. Show and change the profile picture and display name

**Why:** after item 61 the avatar is still the generic person icon, and the name shown is the username.
**Goal:** the user picks a picture and a display name; both show in the title bar, the Accounts menu and Settings.

### Behaviour
- **Where:** the title bar's Accounts button (a 20 px circle in place of the icon), the Accounts menu (32 px, its
  `AVATAR_SIZE`; the display name with `@username` below it) and the Orin account card (72 px). Crisp at every display scale.
- **No picture:** the display name's first letter on a theme colour chosen by a hash of the username, so it is the same on
  every computer. Signed out: the person icon, as today.
- **Choosing:** "Choose picture…" opens the system's file picker (PNG, JPEG or WebP, at most 20 MiB and 8,192 px a side);
  dropping an image on the avatar does the same. Orin applies the EXIF rotation, takes the centre square, resizes it to
  256 × 256 and saves a PNG without metadata of at most 128 KiB. If it is larger, colours are reduced to 256, which
  always fits (64 KiB of pixels before compression).
- The new picture shows at once with a progress ring; if the upload fails the old one returns, with the reason and Retry.
- "Remove picture" puts the letter back. The display name is edited in place: Enter or leaving the field saves, Esc puts it
  back, and an unchanged name sends nothing.
- The picture is cached by revision in the cache folder and shown at start-up before any request. Signing out or deleting
  the account deletes it. A damaged cached file is deleted and fetched again.

### Out of scope
- Cropping by hand, animated pictures, pictures for agents, taking a photo, Gravatar.

### Implementation
1. `Cargo.toml`: add `jpeg` and `webp` to the `image` features (only `png` today).
2. `crates/model/account/src/picture.rs`: decode with `image`'s limits set first, rotate, crop, resize (Lanczos, as the
   mascot), encode: pure functions over bytes.
3. `crates/model/account`: `AccountClient`'s picture and display-name calls, with `If-None-Match`.
   `crates/model/settings/src/model/account.rs`: `display_name` and `picture_revision`, for the first frame.
4. `crates/ui/shared/src/avatar.rs`: one avatar element for the three places. Its per-size cache of BGRA frames is the one
   in `crates/ui/shared/src/assets/mascot.rs`: move that into a helper both use.
5. `crates/ui/shared/src/folders.rs`: `pick_file` beside `pick_folder`, with the same stand-in under test.
6. `crates/ui/account`: the avatar editor, the upload and the name field; decoding runs off the UI thread.
7. `crates/ui/workspace/src/layout/title_buttons.rs` (`accounts_button`) and `menus/account_menu.rs` (`avatar`,
   `profile_lines`): the shared avatar and the name; the button's tooltip is "Accounts (<display name>)".
8. The cached file is `account/picture-<revision>.png` in the cache folder, written to a temporary file and renamed; older
   revisions are deleted.

### Tests
- Unit: crop of wide, tall and square images; each EXIF rotation; the result is 256 × 256, at most 128 KiB, with no
  metadata chunk (input: a JPEG with GPS tags); noise that compresses badly still fits; too large, not an image, cut-off;
  a declared 30,000 × 30,000 is refused without allocating; the letter for an emoji or combining first character.
- Property: any image within the limits gives a valid result; random bytes never panic.
- Contract: picture and name golden files, 304 included. Integration: a failed upload returns the old picture; a damaged
  cached file is fetched again; signing out deletes it.
- Component: the three sizes in each state, light and dark; the letter's contrast on every colour it can have.
- Rendered: choose, drop, remove, rename, and a restart without a server (the cached picture shows), in both schemes, with
  pixel assertions at the avatar's centre. `desktop_real`: a real drop.

### Docs
- `docs/user-guide.md` (the card and the title bar); `README.md`'s account menu picture if its baseline changes.
  Changelog: "Your Orin account has a profile picture and a display name."

### Done when
- [ ] A picture and name set on one computer show on another after it starts.
- [ ] The uploaded file holds no metadata, and the avatar is crisp at 100%, 150% and 200%.
- [ ] Format, clippy, headless and rendered tests pass.

## 63. Sync preferences with the Orin account

**Why:** every computer starts from Orin's defaults; preferences live only in that computer's `workspace.json`.
**Goal:** signed in, the user's preferences follow them to every computer, with no button to press.

### Behaviour
- **Synced:** theme and text size (`Appearance`), the chosen layout (`Layout.kind`), `markdown_preview`,
  `selected_provider`, `agent_options`, `updates.check_automatically`, and the changed shortcuts (`Keymap.overrides`), kept
  per system (`keymaps.windows|linux|macos`) because their keys differ.
- **Never synced:** projects, paths, recent and tool folders, open files, window place and size, region widths, searches,
  the skipped version, and the two fonts (the installed families differ per computer).
- **A change here** is sent 3 s after the last one; at quit only within the cleanup limit, otherwise at the next start.
  **A change elsewhere** arrives at start-up, when the window regains focus (at most every 5 minutes), and from a 412.
- **Merge, per field, against the last synced document:** changed on one side → that side; on both → this computer's, the
  one the user just touched. Maps (`agent_options`, shortcuts) merge per entry.
- **First sign-in on a computer:** an empty account takes this computer's preferences. Otherwise the account's are applied
  and the card says "Your account's preferences were applied", with **Keep this computer's instead** until dismissed. What
  this computer had is kept, so the button also works after a restart.
- **A "Sync preferences" switch** in the card, on by default, remembered on this computer only. Off: nothing is sent or
  applied, and the account's copy stays. "Delete synced preferences" empties that copy and turns the switch off.
- The card shows "Synced 5 min ago", "Waiting for a connection", or the reason it failed with Retry. Failures retry after
  1, 5, then every 30 minutes, with no banner.
- A value from a newer Orin is kept in the document untouched and not applied. A value out of limits is ignored and
  logged. A higher `schema` pauses sync: "Update Orin to sync".
- Signing out keeps the preferences on this computer and deletes the merge base.

### Out of scope
- Syncing projects, conversations, fonts or region sizes; choosing fields one by one; history; live push.

### Implementation
1. `crates/model/account/src/preferences.rs`: `SyncedPreferences` (schema 1), taken from and applied to
   `WorkspaceSettings`; the three-way merge as a pure function over JSON values, so unknown fields survive. Golden file
   `crates/model/account/tests/golden/preferences-v1.json`.
2. `crates/model/settings/src/model/account.rs`: `sync` (true by default), `revision`, `base` (the last synced document) and
   `before_sync` (for "Keep this computer's"), each at most 32 KiB, so `workspace.json` stays well under its 1 MiB.
3. `crates/model/account`: `AccountClient::preferences`, `save_preferences` (`If-Match`; 412 returns the current document)
   and `delete_preferences`.
4. `crates/ui/account/src/sync.rs`: observes `Shared`, compares only the synced fields (scrolling or resizing sends
   nothing), debounces, sends, merges and retries, with the clock passed in. It applies through
   `SharedAccess::change_settings`; an applied change is not sent back.
5. An applied change must do what the same choice by hand does: redraw for theme and text size, rebind the shortcuts
   (`crates/ui/settings/src/settings_page/keyboard_actions.rs`), switch the layout (`choose_layout` in
   `layout_card.rs`). Move what those do beyond editing the settings to one place both call. A layout change waits while a
   permission request or an unsaved edit is on screen, and applies afterwards.
6. `crates/ui/workspace/src/shutdown/cleanup.rs`: the last send, within the limit.
7. The signed-out menu line becomes "Sign in to keep your preferences on every computer" (item 61's wording).

### Tests
- Unit: each field's merge in the nine cases (unchanged, changed, removed on each side); shortcuts per system; limits; an
  unknown field kept; a higher schema pauses; a test that lists every `WorkspaceSettings` field as synced or never synced,
  so a new field fails it until it is put in one list.
- Property: merging equal sides gives that side; merging twice changes nothing; no path ever appears in the document.
- Contract: the golden document. Settings: an older file loads; limits hold.
- Integration (stand-in): a 412 merges and retries; offline then online sends once; two clients end with the same document;
  the switch off sends nothing.
- Component: the card's states; "Keep this computer's instead", also after a restart.
- Rendered: a theme changed in one run shows in a second run with another settings file and the same stand-in account, in
  both directions; offline; the switch.
- Logging: field names and outcomes at `info`, never values. Shutdown: a hung server doesn't delay the quit.
- Budgets: idle CPU with sync on stays within the limit in `resources`.

### Docs
- `docs/user-guide.md`: the two lists and the merge rule. `README.md` Privacy: what leaves the computer when signed in.
  `docs/design-decisions.md` ADR-012: the lists and the merge rule. `docs/development.md`: a new setting goes in one list.
  Changelog: "Your preferences follow your Orin account to every computer."

### Done when
- [ ] A theme, layout and shortcut changed on one computer show on another when it starts or regains focus.
- [ ] Nothing on the never-synced list is in a captured request.
- [ ] Offline, Orin behaves as before and sends the change when the connection returns.
- [ ] Format, clippy, headless and rendered tests pass, and the budgets hold.
