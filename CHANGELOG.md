# Changelog

## Unreleased

### Added

- Remove saved hosts with explicit confirmation while keeping reusable credentials and guarding active sessions.

- Read-only OpenSSH known-host fingerprints, including hashed entries and revoked/CA markers, with search and refresh. Connect manually after a saved-password failure to verify first-contact host keys without modifying credentials.

- Import literal aliases from the active local OpenSSH config without copying passwords, keys, or running config commands. Existing hosts are never overwritten.

- Redesigned Hosts dashboard and Host Details drawer with colored OS icons, editable tags, group and OS dropdowns, `ssh, <user>, <tags>` card subtitles, and a Termius-style password/SSH-key picker with inline editors.
- Keychain page for saved SSH keys and identities, including public-key import and derivation from private keys, identity labels, and reusable password identities.
- Automatic OS detection over a fixed read-only OpenSSH probe after the first successful connection; manual OS choices are preserved.
- Structured dual-pane SFTP browser with local and remote panes, breadcrumbs, navigation history, filters, upload, download, refresh, and disconnected/empty/error states.
- Connecting state with progress animation, per-phase tab icons, connection logs, and an explicit Cancel action; demo connections remain clearly labeled as simulated.
- Native macOS layout preview built with Rust and Rune, with a collapsible sidebar and integrated title bar tabs.
- Sample hosts and groups with search, grid and list views, and an in-memory editor.
- Terminal previews with horizontal and vertical splits, a two-pane SFTP placeholder, and keyboard navigation.
- Local macOS app packaging with the matrix icon and bundled OpenMono font.
- Drag-to-install DMG, ZIP archive, SHA-256 checksums, and a detached ZIP signature for maintainer builds.
- Blood core for responsive grid sizing, search ranking, and result navigation, linked automatically by Cargo.
- Store hosts, groups and library entries in local SQLite. Add manual encrypted iCloud Drive snapshots and conflict checks when merging additions.
- Open a searchable New Tab with +, ⌘T or ⌘K. Show accessible host editing controls. Refresh the Dock icon and dashboard screenshot.
- Embedded terminal tabs using the system OpenSSH client in a native PTY, with splits, scrollback, resize, Unicode, bracketed paste, paste review, reconnect, and clean child cleanup.
- SFTP and loopback local, remote, and dynamic forwarding handoffs from a session.
- Reusable password and private-key credentials in macOS Keychain, private-key file import with optional passphrase, validation, and a host credential picker.
- Short-lived per-session `ssh-agent` for encrypted keys and a one-shot permission-restricted `SSH_ASKPASS` helper for passwords.
- Optional passphrase encryption for the local vault with lock and unlock.
- “Sync keys and identities” for encrypted snapshots, on by default, with a local-Keychain-only option, Keychain restore on import, and rollback on save failure.
- Revision-checked parameterized SQLite writes through `rusqlite`, with rollback when persistence fails.

### Changed

- Refine the vault chrome, host cards, tabs and quick-connect with a cool charcoal Termius-inspired visual hierarchy, responsive toolbar, visible settings and import actions, and a full-width editor at compact window sizes.
- Make connection setup and authenticated state explicit; keep the terminal darker than the vault. Improve SFTP column widths, breadcrumb navigation, split divider and transfer status.
- Move long notices outside the title bar so they do not crowd session tabs.

- Move preferences and About into a native Settings window. Add compact vault views, a host details drawer, snippet packages, and a connection preview.
- Use the lowercase name `matrix` throughout the app and macOS distribution.
- Apply Raycast-inspired dark surfaces, inset card edges, circular icon backgrounds, and neutral primary buttons. Keep SF Pro, OpenMono, and green indicators.
- Use stable host and session IDs, immutable session destinations, and inherited OpenSSH ports instead of forcing port 22.
- Make demo mode the only place for simulated terminal previews; real sessions show process state rather than claiming a verified connection.

### Fixed

- Keep interactive host verification and password prompts visible during connection; mark tabs authenticated only after OpenSSH emits a fixed local readiness signal. Prepare session credentials off the UI thread, cancel obsolete launches, and keep exited tabs neutral.
- Public-key import checks the public key independently and rejects mismatched key pairs. Vault locking cancels remote file operations.
- SFTP serializes operations, verifies known hosts, bounds process time/output, stages downloads without replacement, and publishes uploads with a no-clobber hard link. Unsupported names and transfer conflicts fail safely.

- The digital rain fills the macOS Dock icon without an inset frame.
- Host and password edits preserve drafts and roll back in-memory state when storage fails.
- Preserve credential links and merge additions without overwriting local hosts, groups, entries, or Keychain items.
