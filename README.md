# matrix

A native, keyboard-first SSH client for macOS built with Rust, [Blood](https://github.com/anomalyco/blood), and [Rune](https://github.com/anomalyco/rune).

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [MIT License](LICENSE)

![matrix on macOS](assets/hosts.png)

**Experimental.** matrix uses your local OpenSSH client and stores credentials in macOS Keychain. Local vault metadata is unencrypted until you set a passphrase in Settings → Vault. Encrypted iCloud Drive snapshots include passwords and keys by default; keep the passphrase safe because it cannot be recovered.

## Features

- Hosts, groups, search, grid/list views, and a keyboard-first New Tab.
- Embedded SSH terminal tabs with splits, scrollback, paste review, and reconnect.
- Reusable password and private-key credentials in macOS Keychain, selectable per host.
- Short-lived per-session `ssh-agent` and one-shot `SSH_ASKPASS` helpers.
- Interactive SFTP sessions and loopback local, remote, and dynamic forwarding.
- Snippets, known hosts, port forwarding rules, and in-memory session logs.
- Optional local vault encryption with lock and unlock.
- Manual encrypted iCloud Drive snapshots with addition-only merges.
- Synchronization of keys and identities inside encrypted snapshots, with a local-Keychain-only option.

## Run on macOS

Install Xcode Command Line Tools, rustup, and Blood 0.0.22.

```sh
cargo run --locked
```

Use fictional sample data with:

```sh
cargo run --locked -- --demo
```

See [Security](SECURITY.md) and [production readiness](docs/production-readiness.md) for current limitations. Public binaries are not yet Developer ID signed or notarized.
