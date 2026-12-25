# matrix

A native, keyboard-first SSH client for macOS built with Rust, [Blood](https://github.com/anomalyco/blood), and [Rune](https://github.com/anomalyco/rune).

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [MIT License](LICENSE)

![matrix hosts and groups in demo mode](assets/hosts.png)

**Experimental.** matrix uses your local OpenSSH client and stores credentials in macOS Keychain. Local vault metadata is unencrypted until you set a passphrase in Settings → Vault. Encrypted iCloud Drive snapshots include passwords and keys by default; keep the passphrase safe because it cannot be recovered.

## Features

- Hosts, groups, tags, search, grid/list views, and a keyboard-first New Tab. Import literal aliases from ~/.ssh/config; OpenSSH resolves their existing settings when connecting.
- Termius-inspired Host Details with OS/group/tag pickers, colored OS icons, and a password/SSH-key selector.
- Automatic OS detection from the connected system after the first successful connection, with manual override.
- Embedded SSH terminal tabs with splits, scrollback, paste review, reconnect, and live authentication prompts, verified connection state, and Cancel.
- Keys and identities pages with reusable passwords and imported private keys in macOS Keychain.
- Public-key import or automatic public-key derivation, plus short-lived per-session `ssh-agent` and one-shot `SSH_ASKPASS` helpers.
- Structured dual-pane SFTP browser with local and remote panes, breadcrumbs, filters, cancellable transfers and no-overwrite publication. Uploads require server hard-link support; verify the host key in an SSH session before using SFTP.
- Loopback local, remote, and dynamic forwarding rules, snippets, read-only OpenSSH known-host fingerprints, and in-memory session logs. If a saved password prevents first-contact verification, use Connect manually and independently verify the host fingerprint.
- Optional local vault encryption with lock and unlock.
- Manual encrypted iCloud Drive snapshots with addition-only merges and key/identity synchronization.

## Run on macOS

For an Apple Silicon Mac on macOS 15+, see the [macOS preview build](https://github.com/mohammadhprp/matrix/actions/workflows/macos-preview.yml) and [migration checklist](docs/termius-replacement.md#first-workday-migration). Preview artifacts are ad-hoc signed, not notarized.

To build locally, install Xcode Command Line Tools, rustup, and Blood 0.0.22.

```sh
cargo run --locked
```

Use fictional sample data with:

```sh
cargo run --locked -- --demo
```

Linux builds are for tests and demo previews only; real credentials require macOS Keychain.

See [Security](SECURITY.md) and [production readiness](docs/production-readiness.md) for current limitations. Public binaries are not yet Developer ID signed or notarized.
