<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/12 13:19:21.692778
+ Revised: 	2026/12/02 22:03:00.293382
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **8** | **7** |

Next item number: 102

## Index

- [36. Ship installers for Linux and macOS](#36-ship-installers-for-linux-and-macos)
- [38. Run the rendered UI tests on Linux and macOS](#38-run-the-rendered-ui-tests-on-linux-and-macos)
- [60. Run the account service on the owner's home server](#60-run-the-account-service-on-the-owners-home-server)
- [89. Rerun the idle budgets and the real-input tests on a quiet machine](#89-rerun-the-idle-budgets-and-the-real-input-tests-on-a-quiet-machine)
- [90. Check the agent chat against a real Claude Code session](#90-check-the-agent-chat-against-a-real-claude-code-session)
- [99. Find why the Git status stayed stale after an outside merge](#99-find-why-the-git-status-stayed-stale-after-an-outside-merge)
- [100. Find why the chat-window test fails one run in three](#100-find-why-the-chat-window-test-fails-one-run-in-three)
- [101. Find why a quit with blocked workers outlived the test driver's limit](#101-find-why-a-quit-with-blocked-workers-outlived-the-test-drivers-limit)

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

## 60. Run the account service on the owner's home server

**Why:** items 58 and 59 run only on a developer's computer. The owner wants the service on the small home server that
already runs another one, whose memory must stay free.
**Goal:** `https://api.orin.breren.com` answers, restarts by itself, is backed up, and stays within a memory budget.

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

### Progress (2026-12-02)
- Deployed 2026-11-29 (0.1.0, built locally, not from a tag: `orin-backend` has no commits or remotes yet); steps
  1–6 are in `orin-backend` (`packaging/linux/`, `packaging/cloudflare/worker.js`, `docs/deployment.md`).
- Checked: `/healthz` 200 through the public name; register, second sign-in, picture upload and read, preferences
  save, account delete and the dead token's 401, all through the public name; peak resident memory 21 MiB
  (`VmHWM`) after 3 days, 616 MiB available on the host; nightly dumps present, the newest restored into a scratch
  database with equal row counts (then dropped); `test-deploy.sh` passes on the server itself (install, upgrade,
  rollback on a failing health check, refused signature) in a scratch root.
- Left: a rollback of the live service waits for the first tag-built release (`orin-sign` signs only Orin's own
  assets, so a deliberately broken release can't be signed by hand); step 7's Cloudflare rate-limit rule is unchecked; the PostgreSQL-stop and reboot
  checks would take down the neighbour too, so they need the owner's go-ahead and a quiet moment.

### Done when
- [x] `https://api.orin.breren.com/healthz` answers 200 from outside the home network.
- [x] A day after deployment its resident memory is under 40 MiB and the neighbour has the free memory its notes ask for.
- [ ] A backup was restored, and a rollback was tried. (Restore done; live rollback left, see Progress.)

## 89. Rerun the idle budgets and the real-input tests on a quiet machine

**Why:** item 61's last budget run measured the signed-out idle CPU at 1.25%, 1.25% and 0.94% against limits of 0.92%,
1.23% and 1.54%, while other projects' test suites kept the computer about 50% busy. The empty-window baseline itself
read 0.0% to 1.9%, so the result can't tell Orin's own cost from the noise. The real-input tests of items 61, 65, 66
and 67 (`desktop_real`) haven't run, because they can't open the clipboard from Claude's shells.
**Goal:** every resource budget and every `desktop_real` test has a clean result from a quiet computer, or a fixed cause.

**Progress (2026-12-02):** still waiting for a quiet machine. Other projects' test suites and builds kept the computer
busy through the whole session, so neither the budgets nor `desktop_real` were rerun. The exit fix of that day (Orin's
threads lifted to normal priority before the process ends, `orin_process::exit`) changes no idle measurement, but a
`resources` run that timed a quit may now end sooner.

### Behaviour
- Before measuring, the computer's total CPU stays under 5% for a minute with no build running; until it does, wait.
- The resource budgets run one at a time on the release build, as in `docs/development.md` › Resource budgets.
- `desktop_real` runs through a one-off interactive scheduled task, as the project memory "Real-input tests" describes,
  and the task is deleted afterwards.

### Out of scope
- Changing a budget's limit without a cause: a budget over its limit on a quiet computer is a bug in Orin to fix.

### Implementation
1. Build `target/release/orin.exe` with `--features agent-fixture` and the `empty_window` example.
2. Run `cargo test -p orin --all-features --test desktop resources -- --ignored --test-threads=1` three times with
   `ORIN_TEST_BINARY` set; read every `BUDGET` line.
3. If the signed-out idle CPU is still over, profile it (which thread wakes, how often) and fix the wake-up, with a
   `regression` test.
4. Run `cargo test -p orin --all-features --test desktop desktop_real -- --ignored --test-threads=1` through the
   scheduled task, including `desktop_real_account_form`.

### Tests
- The runs above; a fix in step 3 adds its own test beside `crates/app/orin/tests/rendered/resources/idle.rs`.

### Docs
- `docs/design-decisions.md` row 8: the quiet-machine figures. Changelog only if step 3 changes code:
  "Orin uses less CPU while idle".

### Done when
- [ ] Three runs on a quiet computer have every budget within its limit.
- [ ] Every `desktop_real` test passes, and the scheduled task is gone.

---

## 90. Check the agent chat against a real Claude Code session

**Why:** the image, slash-command, mention, context-meter and reopen features were proven against the ACP test
fixture only. Their checks against a real Claude Code
session weren't done: a pasted screenshot described correctly, the adapter's own slash commands listed and `/compact`
run, and a file mentioned with `@` read by the agent.
**Goal:** each of those works with the real Claude Code adapter, or the difference is fixed.

**Progress (2026-12-02):** not started: it needs a signed-in Claude Code session that the owner drives, and Claude's
shells can't sign in for them. The features it checks were finished and proven against the fixture the same day.

### Behaviour
- Orin runs from a debug build in a scratch project folder with demo files only, never the user's own projects, and
  never the user's installed Orin under `AppData\Local\Programs\Orin`.
- One Claude Code agent is started from the Agents column with the owner's existing sign-in; nothing is changed in
  that sign-in.
- Paste a screenshot of the demo project's README and ask what it shows: the answer describes it.
- Type `/`: the menu lists the adapter's commands; pick `/compact` and send: the adapter compacts and says so.
- Type `@README.md`, pick it and ask for the file's first heading: the answer quotes it.
- After a few messages, the context meter beside Send shows the session's use once it passes the threshold, with
  its tooltip; if the adapter sends no `usage_update`, the user guide says the meter needs one.
- Close the session and reopen it with Ctrl+Shift+T: it comes back with its messages.

### Out of scope
- Any agent other than Claude Code.

### Implementation
1. Build `cargo build -p orin`; create the scratch project in the session scratchpad.
2. Run the three checks above through the UI test driver (`--test-driver`, hidden window) or by hand, recording the
   agent's answers.
3. A failed check is a bug: find the cause in `crates/model/agents` or `crates/ui/agents`, fix it, and add a
   `regression` test against the fixture that reproduces the adapter's behaviour.

### Tests
- The checks above; each fix adds a `regression` test beside the item's existing tests.

### Docs
- `docs/user-guide.md` only if a check changes what the guide says. Changelog only for a fix.

### Done when
- [ ] A real Claude Code session describes a pasted screenshot correctly (answer noted in the reply).
- [ ] A real Claude Code session lists its commands and `/compact` runs.
- [ ] A real Claude Code session reads a file mentioned with `@`.
- [ ] A real Claude Code session shows its context meter, or the guide says it can't.
- [ ] A real Claude Code session closed and reopened shows its messages.
- [ ] The scratch project and every process started for the check are gone.

---

## 99. Find why the Git status stayed stale after an outside merge

**Why:** on 2026-12-02, in one full rendered-suite run, `merge_conflicts_are_sent_to_a_new_agent`
(`crates/app/orin/tests/rendered/agent_flow/conflicts.rs`) timed out waiting for the Resolve with agent button. The
test commits, branches and merges with conflicts from outside Orin, after the workspace has loaded. Ten seconds after the
merge, Orin's state still read `"git":{"branch":"main","files":{"README.md":"M","src/main.rs":"M"}}`. That is the
status from before the merge was written, with `git_failed` false and no watcher error. The test passed alone, on the
rerun, and 6 times in a row under full CPU load. If Orin can miss the last change of an outside Git command, Source
Control and the Changes view show an old state until something else changes.
**Goal:** after any outside Git command, Orin's Git status matches `git status` once the changes settle, every time.

### Behaviour
- A merge, commit, checkout or reset run in a terminal outside Orin is reflected in Orin's Git status within the
  watcher's settle time (`SETTLE` 250 ms, at most `LONGEST_WAIT` 2 s, in `crates/ui/shared/src/project_model/watching.rs`)
  plus one status read.

### Out of scope
- Polling Git on a timer: the watcher is the design; this item finds the change it missed.

### Implementation
1. Reproduce: run the whole rendered suite (`cargo test --locked -p orin --all-features --test desktop -- --ignored
   --test-threads=1`) until the conflicts test fails again. On a failure, keep the test's log (the driver prints it). If
   needed, first add `debug` logs of the watcher's changes in `crates/model/project/src/watch.rs` (`WatchState::record`:
   the paths) and of each Git read's start and answer in `crates/ui/shared/src/project_model/reading.rs`.
2. From the log, find which link failed: no watcher event for `.git/index` (`WatchState::path_counts`), an event noted
   but never read (`Pending` in `watching.rs`, the window's tick in `crates/ui/workspace/src/workspace/ticking.rs`), or
   a read made but its answer dropped (`InFlight::start_git`/`finish_git`, `ProjectModel::is_current` generations).
3. Fix that link in Orin, with a `regression` test in the crate where it is (the watch tests in
   `crates/model/project/src/watch/tests.rs`, or the project model tests in `crates/ui/shared/src/project_model/tests.rs`).
4. Remove the debug logs again unless they earn their place.

What is already ruled out, by reading the code on 2026-12-02: `.git/index`, `HEAD` and `refs` count as changes; a change
noted while a read is in flight makes the read run again (`Asked::AgainSince`); the window ticks while changes settle.

### Tests
- The regression test from step 3; the conflicts test 10 times in the full suite.

### Docs
- `docs/development.md` › Tests: drop "Git status unavailable"-style hints that the fix makes untrue. Changelog: the
  fix, as the user sees it ("Source Control now updates after a merge made outside Orin").

### Done when
- [ ] The failing link is named, with the log that shows it.
- [ ] The regression test fails before the fix and passes after.
- [ ] The full rendered suite passes 3 times in a row, the conflicts test included.

## 100. Find why the chat-window test fails one run in three

**Why:** on 2026-12-02 `closing_a_chat_window_ends_the_chat_and_the_next_opens_as_it_was_left`
(`crates/app/orin/tests/rendered/chat_flow.rs`, `a_chat_window_ends_its_chat_and_the_next_opens_as_it_was_left`)
failed 3 times in 6 runs, on a machine kept busy by other builds:
- In the full rendered suite, "timed out waiting for a chat window with its agent ready". The log said "a chat window
  opened", but the driver's state listed no chat window (`"chat_windows":[]`).
- Twice, a driver request got no answer within 15 s ("timed out waiting on channel", `AppDriver::request` in
  `crates/app/orin/tests/rendered/driver.rs`). The error didn't say which request, and the log attached to it was
  empty, though another failing run's log began with "a chat starts", so where the app stood is not known.
It passed alone 3 times. Every other rendered test passed in the same runs, so either this flow starts slower than the
others or a chat window's state can lag behind its window.
**Goal:** the test passes 10 runs in a row on a busy machine, for a known reason.

**Progress (2026-12-02):** a third failure shape, "an ended chat's folder is deleted", came from the test. The window
leaves the state at once, and a worker deletes the folder only after the engine has stopped, so the test now waits up
to 10 s for the folder to go (`gone_soon` in `chat_flow.rs`). A driver request with no answer now names the command
sent. With both changes, this test and `new_chat_opens_a_chat_with_orin_in_its_own_window` passed 10 runs in a row
on the busy machine (45–61 s a run). The two shapes above did not come back. Left: catch either one again, now that the
error names the request, and find its cause.

### Behaviour
- A chat window that has opened is in the driver's `chat_windows` state once its agent is ready.
- Orin answers the driver's first request within its limit on a busy machine, or the limit is shown to be too short.

### Out of scope
- The other rendered tests, which passed.

### Implementation
1. Reproduce: loop the test (`cargo test --locked -p orin --all-features --test desktop -- --ignored --test-threads=1
   closing_a_chat_window`) with one busy process per core running beside it (a scratch Python script whose
   `multiprocessing.Pool(cpu_count())` spins until a stop file appears), keeping each failing log.
2. For a first request with no answer: time Orin's start to its first log line and to the driver's first answer. Find
   whether the start itself is slow (a fresh build scanned, the disk), or the driver's limit is too short for a cold start.
3. For the missing chat window: read how `chat_windows` is filled in the driver's state
   (`crates/ui/workspace/src/driver/state.rs`). Find whether a chat window can open without being listed.
4. Fix the cause in Orin with a `regression` test, or in the test when it is the test's assumption (wait for the event,
   not for a time).

### Tests
- The loop above: 10 loaded runs in a row pass.

### Docs
- `docs/development.md` › Tests, if a limit or a wait changes. Changelog only for a fix in Orin.

### Done when
- [ ] Each failure's cause is named, with the log that shows it.
- [ ] 10 loaded runs in a row pass.

## 101. Find why a quit with blocked workers outlived the test driver's limit

**Why:** on 2026-12-02, after the exit fix that lifts Orin's threads to normal priority (`orin_process::exit`, called at
the end of `main` in `crates/app/orin/src/main.rs`), `editor_ctrl_s_saves_the_edits` failed once in a full rendered
run with "native app did not shut down cleanly". The process was still running 10 s after the quit request
(`AppDriver::shutdown` in `crates/app/orin/tests/rendered/driver.rs`). Its log, quit at 19:46:12.19:
- `orin-pty-reader` was still blocked 0.5 s after the stop.
- The background workers `orin-io-0` and `orin-io-1` were still blocked at the 4 s deadline ("Shutdown step still
  running at the deadline; leaving it to exit with Orin", step "background workers").
- "Threads lifted for the exit" lifted 12 threads and refused none, and "Orin exited" came at 19:46:16.24.
The process then lived about 6 s more. The machine was busy with other builds. The test passed on its rerun.
**Goal:** a quit ends the process within the driver's 10 s on a busy machine, or the blocked work is named and fixed.

### Behaviour
- Quitting while a background job or the shell is busy still ends the process promptly: the blocked workers are left
  as designed, and the process exit doesn't wait on them.

### Out of scope
- The driver's 10 s limit, unless the cause is shown to be the limit itself.

### Implementation
1. Reproduce: loop `editor_ctrl_s_saves_the_edits` (`crates/app/orin/tests/desktop/workspace.rs`) with one busy process
   per core beside it, keeping each failing log.
2. Name what `orin-io-0`/`orin-io-1` were running at the quit (the job queued last: a Git read, a save, a listing), and
   what kept the process alive after "Orin exited". Sample its threads while it lingers, with each thread's start module
   (`NtQueryInformationThread` class 9), as was done for the driver threads.
3. Fix it in Orin with a `regression` test, or show that it is the machine.

### Tests
- The loop: 10 loaded runs in a row pass.

### Docs
- `docs/development.md` › Tests: the quit paragraph, with the cause. Changelog only for a fix in Orin.

### Done when
- [ ] What held the process is named, with the log or thread sample that shows it.
- [ ] 10 loaded runs in a row pass.

