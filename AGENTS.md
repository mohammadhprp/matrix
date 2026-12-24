# Working on matrix

These instructions apply throughout the repository.

## Scope

Read `README.md` for current behavior and `GLOSSARY.md` for the product direction. Use lowercase `matrix` for the app name and distribution files. This native Rust, Blood, and Rune SSH client starts on macOS. The current release is an embedded SSH client with Keychain credentials and encrypted snapshot sync. Keep `--demo` sample data in memory and label simulated sessions clearly.

## Code map

| Area | File |
|---|---|
| Window, fonts, and startup | `src/main.rs` |
| Application state, navigation, and shortcuts | `src/app.rs` |
| Theme, tabs, sidebar, and shared UI | `src/ui.rs` |
| Host dashboard, groups, and editor | `src/hosts.rs` |
| New Tab search and result selection | `src/new_tab.rs` |
| Embedded sessions, splits, paste, and handoffs | `src/session.rs` |
| PTY and Alacritty terminal engine | `src/terminal.rs` |
| OpenSSH, SFTP, and forwarding arguments | `src/ssh.rs` |
| Keychain credentials and editors | `src/credentials.rs` |
| Temporary session agent and askpass helper | `src/agent.rs` |
| SQLite vault and snapshot payloads | `src/storage.rs`, `src/storage/database.rs` |
| Encrypted iCloud Drive snapshots | `src/sync.rs` |
| Library views, forwarding rules, and logs | `src/library.rs` |
| Blood layout and search logic | `src/core/`, `package.blood`, `build.rs` |
| Outline icons | `src/icons.rs` |
| Behavior tests | `src/tests.rs` |
| Local macOS bundle | `scripts/package.sh` |

## Interface and privacy

- Follow the palette, typography, and spacing in `GLOSSARY.md`. Use the system UI font and bundled OpenMono. Keep green accents limited to the brand, cursor, and connection state.
- Keep keyboard shortcuts and control labels consistent. Give dynamic Rune siblings stable keys when switching views or inserting controls.
- Use fictional identities and documentation addresses such as `192.0.2.10`. Never include private keys, credentials, real host inventories, or local paths in commits or screenshots.
- Keep builds reproducible with the pinned Rust toolchain, Rune revision, and `Cargo.lock`. Preserve the font license when packaging.

## Verification and commits

Use Blood 0.0.22. Run `blood check`, `blood lint`, and `blood test` for core changes. Keep exported symbols under `matrix_*` and check Rust declarations against the generated `matrix.h`.

Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`. For UI changes, run `cargo run --locked` and check the flows in `CONTRIBUTING.md`. For packaging changes, run `bash scripts/package.sh` on macOS.

Review the staged diff and record user-visible changes under **Unreleased** in `CHANGELOG.md`.

## Commit messages

Use `feat(topic): message` for every commit, including fixes, documentation, tests, maintenance, and squash commits. Keep the literal `feat` prefix. Choose a short lowercase topic, use a single space after the colon, and write an imperative summary without a trailing period.

Examples:

- `feat(search): wrap to the first match`
- `feat(hosts): preserve the selected group when editing a host`
- `feat(docs): explain how to build the macOS app`
