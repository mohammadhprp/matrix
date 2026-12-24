# matrix

A native, keyboard-first SSH client for macOS built with Rust, [Blood](https://github.com/anomalyco/blood), and [Rune](https://github.com/anomalyco/rune).

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [MIT License](LICENSE)

![matrix on macOS](assets/hosts.png)

**Experimental.** Save hosts locally and open SSH in macOS Terminal. Settings → Vault supports manual, encrypted iCloud Drive snapshots. Local data is unencrypted. Keep secrets out of matrix.

## Run on macOS

Install Xcode Command Line Tools, rustup, and Blood 0.0.22.

```sh
cargo run --locked
```
