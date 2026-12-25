# matrix: from host manager to SSH client

Research note · 24 December 2026 · baseline `d35323a` · macOS first

**Build one reliable journey first: find the right machine, verify its identity, work in a real terminal, and recover from a disconnect.** Use the system OpenSSH client inside a matrix tab. Keep the existing external Terminal action as a fallback. Make local use independent of an account, iCloud, and a matrix server.

The recommendations below are proposed decisions. The product comparisons use published documentation; the two local experiments used fictional data. No production host was contacted.

## What to borrow

| Reference | Useful behavior | Decision for matrix |
|---|---|---|
| [Termius](https://termius.com/) | Hosts, file transfer, forwarding and encrypted vaults in one place | Make a host the starting point for related actions. Keep a single local vault as the default. |
| [Tabby](https://tabby.sh/) | Connection manager, jump hosts, agent support and SFTP from a session | Put Files and Tunnels on the session toolbar. Keep advanced network settings collapsed. |
| [WezTerm](https://wezterm.org/ssh.html) | Embedded SSH with interactive authentication and ad hoc destinations | Let users open a one-off session without first creating a host. Offer Save after connecting. |
| [iTerm2](https://iterm2.com/documentation-shell-integration.html) | Recent directories scoped to user and host; contextual file actions | Scope history to the destination. Make remote shell integration optional and explain any installation. |
| [OpenSSH](https://www.openssh.com/manual.html) | Aliases, agents, jump hosts, host certificates and established trust files | Support existing local workflows. Show which settings came from the user's SSH configuration. |

These are feature observations, not comparative security audits. Test the interaction model with operators who use aliases and newcomers who only have an address.

## Findings in the current build

| Priority | Evidence | Required change |
|---|---|---|
| P0 | [Tab rendering](../src/ui.rs) gives every terminal a green dot. [Launching](../src/ssh.rs) observes AppleScript completion. | A successful handoff means **Opened in Terminal**. Reserve **Connected** for a confirmed session. Remove simulated actions from normal mode. |
| P0 | [Search](../src/new_tab.rs) and [session state](../src/app.rs) identify machines by display name. [SSH arguments](../src/ssh.rs) always include a port. | Use stable host and session IDs. Bind each tab to an immutable destination. Distinguish an inherited port from explicit 22. |
| P0 | [Storage](../src/storage.rs) starts a SQLite CLI process per operation and writes a plaintext JSON document. The editor closes before persistence succeeds. | Encrypt the local vault, use transactions on a worker, retain drafts on failure, and provide retry and recovery. |
| P0 | [Library](../src/library.rs) stores generic names and details. A known-host address carries no proof of identity. | Mark imported descriptions as incomplete. Never treat a label as a credential, a verified key or an active tunnel. |
| P1 | [Snapshots](../src/sync.rs) choose the greatest filename and merge additions. There is no common ancestor or deletion history. | Label this Backup and Import. Add a snapshot picker, dry run and rollback before introducing automatic sync. |
| Release | [Packaging](../scripts/package.sh) uses ad hoc signing plus an optional detached signature. | Require Developer ID, hardened runtime, notarization, stapling and update verification for public binaries. |

### Two small experiments

1. **Configuration precedence.** On macOS OpenSSH 10.3p1, `ssh -G -F fixture -- sample` returned port **2222**; adding the current `-p 22` returned **22**. Both retained the jump host. Reproduce with this isolated fixture:

   ```sshconfig
   Host sample
       HostName 192.0.2.10
       User demo
       Port 2222
       ProxyJump relay.example.org
   ```

   Make this a regression test. `-G` evaluates `Match` clauses; `Match exec` can run local commands. Never use it to inspect untrusted imported configuration or to populate search suggestions. See [ssh(1)](https://man.openbsd.org/ssh.1) and [ssh_config(5)](https://man.openbsd.org/ssh_config.5).

2. **Terminal feasibility.** A local shell with a controlling pseudo-terminal (PTY) reported `24 80`, then `40 132` after resize, returned UTF-8 `界`, and exited cleanly. The first simple pipe-style setup timed out waiting for input. Test controlling terminal setup, resize and child cleanup explicitly. This experiment did not test Rune rendering, SSH authentication or network recovery.

## The first five minutes

1. **Empty vault:** show Add host, Connect once and Import. Offer a separate demo. Explain where data lives in one sentence. Ask for cloud access only when enabling it.
2. **Find:** ⌘K searches open tabs, saved hosts and recent destinations. ⌘T opens a new tab with the same search. Show `label · group · user@host:port` and distinguish **Switch to tab** from **Connect**. Arrow keys move the highlight. Return acts on the highlighted row. Require an explicit selection when results are ambiguous. Never reinterpret an unmatched search as a shell command.
3. **Connect:** require only address or trusted local alias. Show inherited user, port, identity source and jump route where known. Keep unknown values visibly unresolved. Offer a deliberate direct-connect row for `user@host` and bracketed IPv6 with port. Keep Edit reachable by keyboard, VoiceOver and context menu as well as hover.
4. **Trust:** for first contact, keep the genuine OpenSSH prompt visible and give guidance on verifying the fingerprint independently. A changed key stops the connection. Offer **Review host identity** and **Cancel**. Explain that reinstallation and impersonation are both possible. Never silently replace the stored key.
5. **Work:** keep the destination visible above the terminal. Give each split a clear focus ring and accessible name. Route keystrokes to one pane. Confirm multiline or control-character paste with a preview and destination. Snippets insert for review; execution requires a separate action.
6. **Recover:** preserve scrollback in memory after disconnect, show the destination and exit status, and offer Reconnect or Close. A new SSH shell does not restore running jobs. Offer documented, opt-in tmux attachment later. Never replay previous input.

Example: two results named **api** in *Staging* and *Production* must remain separate even after a rename. Switching to an existing tab must never open another connection. An edited host affects future sessions only.

## Engineering decisions

### Transport and rendering

| Option | Benefit | Cost and decision |
|---|---|---|
| External Terminal | Familiar and already available | matrix cannot observe session lifetime. Keep as an explicit fallback. |
| System OpenSSH in a PTY | Reuses the installed client, agent, interactive MFA and local configuration | Text prompts are not a structured API. **Prototype first.** |
| [russh](https://docs.rs/crate/russh/latest) and SFTP support | Structured channels, authentication callbacks and protocol events | The app owns trust handling, prompt UX and compatibility. Reconsider if structured controls become essential. Avoid shipping two independent trust policies. |

Use Rust for session supervision, storage and platform adapters. Keep Blood for layout and Rune for the native interface. Prototype [portable-pty](https://docs.rs/crate/portable-pty/latest) with [alacritty_terminal](https://docs.rs/crate/alacritty_terminal/latest) behind a small renderer interface. Check license compatibility, release activity, advisories, accessibility and performance before pinning dependencies. The terminal engine maintains the grid; Rune draws changed cells, selection, cursor and composition text.

```text
Rune view → application action → validated destination + SessionId
                               → session worker → PTY → /usr/bin/ssh
Rune view ← bounded updates    ← terminal grid ← PTY output
          ↕
vault worker → encrypted SQLite       macOS adapter → Keychain
```

- Spawn the executable with a distinct argument vector and a controlled environment. Never construct shell text for the embedded client. Reject options disguised as destinations, arbitrary extra arguments and control characters. Keep authentication input inside the PTY or agent.
- Separate **managed hosts** from **trusted local aliases**. Managed hosts use reviewed options and isolated configuration; evaluate enterprise requirements because `-F none` also skips system configuration. Local aliases use the user's trusted OpenSSH settings. Never activate imported `ProxyCommand`, `Match exec`, `LocalCommand`, `RemoteCommand`, agent forwarding or automatic tunnels. Show security-sensitive exceptions.
- Default to `StrictHostKeyChecking=ask` or stricter, agent forwarding off and no X11 forwarding. Use the local SSH agent without forwarding it. Prefer `ProxyJump`. Keep host-key verification with OpenSSH, including nonstandard ports, certificates and hashed known-host records.
- Model `Starting → Interactive → Exited` plus `Cancelled`, `Launch failed` and `Handed off`. Interactive includes authentication prompts. Child creation, output bytes and prompt text cannot prove authentication. Show neutral **Session open** unless a separate reliable signal exists. Never infer trust from terminal text.
- Use bounded buffers, backpressure, batched rendering and scrollback limits. On close, signal and reap the child, then release descriptors. Test each pane independently. Treat terminal output as untrusted: deny clipboard reads, gate writes, restrict link schemes and prevent escape sequences from changing trusted destination labels.
- Add SFTP through a structured subsystem client, with the same destination and verification policy. Test cancellation, partial files, symlinks, conflicts and space exhaustion. For forwarding, default to loopback, show the listener and owner, confirm wider exposure and end listeners on close. A bound port does not prove the downstream service is reachable.

### Vault, migration and recovery

- Replace the CLI with [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/) and evaluate [SQLCipher](https://www.zetetic.net/sqlcipher/) for local encryption. Use a random vault key protected by [macOS Keychain](https://developer.apple.com/documentation/security/keychain-services); define a separate recovery path before relying on device-only keys. Prefer agent and Keychain references over copying private keys. Avoid promising that a vault lock ends active SSH sessions.
- Give hosts, groups, identities, snippets and forwarding rules stable IDs and typed fields. Persist revisions, source provenance and migration version. Keep session IDs transient. Defer raw session recording. Exclude commands, credentials, addresses and terminal output from diagnostics by default.
- Migrate side by side: snapshot the source consistently, create the encrypted destination, validate counts and relationships, reopen after restart, then switch atomically. Preserve a documented rollback path and flag old plaintext copies for explicit cleanup. Test interrupted migration, low disk space, wrong passphrase and lost Keychain access. [SQLite's backup API](https://www.sqlite.org/backup.html) supplies consistent snapshots; encryption requires a separate verified step.
- Import through a supported export or reviewed data file. Preview **Ready / Needs review / Skipped**, show conflicting fields and require confirmation. Importing twice must be idempotent. Verify disputed usernames and missing credentials before first use. Never connect during import.
- Preserve existing `matrix-v1` PBKDF2/AES-GCM backup readability. [GLOSSARY.md](../GLOSSARY.md) proposes Argon2id/XChaCha20-Poly1305 for portable vaults. Decide the portable format separately from database encryption, document versioning and recovery, and require independent review before changing formats.
- Keep Drive snapshots immutable and encrypted. Show **Saved locally**, **Waiting for iCloud** and **Downloaded** only when supported by platform evidence. Never sync a live SQLite database. For optional automatic sync, evaluate [CKSyncEngine](https://developer.apple.com/documentation/cloudkit/cksyncengine) with app-encrypted records, persisted sync state, deletion markers and explicit conflict resolution. Require two-device offline edit, delete, account change and recovery tests. Keep a portable backup independent of Apple services.

## Release sequence and evidence

| Stage | Ship when |
|---|---|
| 1. Accurate host manager | Duplicate labels, aliases, renamed hosts, explicit ports and IPv6 select the intended destination. Demo and external handoff never appear connected. Failed saves preserve edits. |
| 2. Private terminal alpha | A disposable SSH server passes first contact, changed key, agent, password, MFA, jump host, cancellation and disconnect tests. `vim`, `tmux`, Unicode, IME, resize and paste work. Closing 100 test sessions leaves no children or sockets. |
| 3. Local-first beta | Encrypted migration and restore pass on a clean Mac. Lock behavior is clear. No sensitive fixture values appear in logs, exported diagnostics or unencrypted database side files. Keyboard-only and VoiceOver tests pass. |
| 4. Public 1.0 | Independent security review and fixes complete. CI checks Rust, Blood, dependency advisories, licenses and release artifacts. Verify signed updates, reject tampered or older releases, test rollback with compatible data, and [notarize](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution) the app. Publish supported versions and a private reporting channel. |

Keep SFTP, forwarding and automatic sync hidden or explicitly experimental until each passes its own tests. A smaller reliable 1.0 is a useful release.

**Usability study:** recruit five people across novice and experienced SSH users. On fictional systems, ask them to connect once, distinguish duplicate labels, edit a port, respond to a changed key and recover after disconnect. Record task success and confusion with consent, without capturing terminal contents. Proposed targets: at least four of five finish routine tasks unaided, zero wrong-host connections, everyone stops at the changed key. Treat failures as design feedback, not statistical proof.

**Performance targets to measure:** p95 search-to-results under 100 ms for 1,000 hosts, local keystroke-to-frame under 50 ms, responsive typing while another tab streams output. Measure on a named baseline Mac in release mode. These are targets, not benchmark results.

**Next implementation PR:** add typed host/session IDs, distinguish inherited ports, make search selection explicit and replace false connection indicators. Include the alias fixture above. Follow with an isolated PTY prototype using synthetic data, keeping vault migration out of the terminal experiment.

## Implementation status · 25 December 2026 · 0.2.0

### Implemented

- Embedded SSH and SFTP sessions run system OpenSSH in a PTY with an Alacritty grid, tabs, splits, scrollback, resize, paste review, reconnect, a connecting/failed/open phase model with Cancel, and child cleanup on close or vault lock.
- A structured dual-pane SFTP browser uses one-shot `/usr/bin/sftp -b -` batch operations for remote lists, uploads, and downloads, with local/remote panes, breadcrumbs, filters, history, and error states.
- Host Details follows a Termius-inspired layout with tags, group and OS dropdowns, colored OS icons, and reusable password/SSH-key selection from macOS Keychain. The Keychain page manages saved keys and identities, including imported public keys. After the first successful SSH connection, a fixed read-only OpenSSH probe updates an untouched host's OS while manual choices stay authoritative.
- Stable host and session IDs, immutable destinations, inherited ports for aliases, explicit IPv6/port handling, loopback-only `D`/`L`/`R` forwarding, and validated argument vectors.
- Search ranking, selection wrapping, responsive grids, terminal sizing, and column layout in Blood (`matrix_rank`, `matrix_select`, `matrix_cells`).
- `rusqlite` storage with revision-checked parameterized writes, owner-only paths, optional nonce-per-write AES-256-GCM vault encryption, and lock/unlock.
- Passwords and imported private keys in macOS Keychain, validation and zeroization, one-session `ssh-agent` loading, and a one-shot `SSH_ASKPASS` helper with peer-process checks.
- Encrypted iCloud Drive snapshots with addition-only merges, credential metadata, and encrypted secret sync on by default with a persisted local-keychain-only toggle and import rollback.
- Disposable-fixture verification of key authentication (encrypted Ed25519 key through temporary agent and askpass), embedded shell output, SFTP subsystem handoff, encrypted snapshot publish, import into a fresh profile, vault encryption, and lock/unlock.

### Still open before public 1.0

- Public binaries require a Developer ID Application identity, hardened runtime, notarization, stapling, and release verification. No Developer ID identity was available in this environment, so artifacts remain ad-hoc signed with a detached maintainer ZIP signature.
- End-to-end iCloud synchronization needs Apple capabilities and a second device. The merge is addition-only; deletions, edits, a snapshot picker, dry run, and rollback UI are still future work.
- The dual-pane SFTP browser re-authenticates each one-shot remote operation rather than keeping a persistent session; transfers are bounded and cancelable, downloads use local no-clobber staging, and uploads require hard-link support for no-clobber publication. Interrupted uploads may leave a temporary remote directory; conflict prompts, resume, drag-and-drop, and directory upload remain future work. Forwarding supports validated loopback rules and ends with the session.
- OS detection runs a second read-only OpenSSH connection after the fixed local authentication marker; unknown Linux distributions map to Generic. Hosts behind interactive MFA that rejects a second connection keep their current OS.
- Host verification and interactive prompts rely on OpenSSH text UI. Password askpass, changed-key handling, and MFA/jump-host flows should be exercised against disposable fixtures before broadening claims.
- Session Keychain and agent setup run off the UI thread; credential editing and snapshot actions still need responsiveness checks. Independent security review, automated end-to-end tests in CI, and VoiceOver/keyboard audits remain.

- Authentication readiness uses a fixed local OpenSSH [LocalCommand](https://man.openbsd.org/ssh_config.5#LocalCommand) and a private temporary directory, not PTY output. This proves SSH authentication, not downstream tunnel health. Linux testing does not validate macOS Keychain, signing, or native window behavior.
