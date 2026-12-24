<img src="assets/logo.png" width="72" alt="">

# Matrix

A native, keyboard-first SSH client in development with Rust, [Blood](https://github.com/anomalyco/blood), and [Rune](https://github.com/anomalyco/rune). macOS comes first, with Linux and Windows planned.

![Matrix Hosts dashboard on macOS](assets/hosts.png)

## Layout preview

Browse sample hosts, filter by group, switch between grid and list views, or open the editor with the pencil icon. Click a host to preview a terminal tab and try the horizontal and vertical split controls.

All changes disappear when you quit. Connection indicators are simulated. SSH, quick connect, shell execution, SFTP transfers, vault storage, and locking are unimplemented. Use sample data only.

## Run on macOS

Install [rustup](https://rustup.rs/), [Blood 0.0.22](https://github.com/anomalyco/blood), and Xcode Command Line Tools. Make sure `blood --version` works in your shell. Cargo builds and links the Blood core automatically.

```sh
git clone https://github.com/mohammadhprp/matrix.git
cd matrix
cargo run --locked
```

Run `bash scripts/package.sh` to build `dist/Matrix.app`, a drag-to-install DMG, a ZIP, and SHA-256 checksums. The macOS app is ad hoc signed and has not been notarized.

Maintainer builds also include `Matrix.zip.sig` when the Matrix signing key is available. Verify the archive from the repository root:

```sh
ssh-keygen -Y verify -f assets/update-signers -I matrix -n matrix-update \
  -s dist/Matrix.zip.sig < dist/Matrix.zip
```

| Shortcut | Action |
|---|---|
| ⌘F / ⌘N | Search / new host on the Hosts dashboard |
| ⌘B | Toggle sidebar |
| ⌘1 / ⌘2 | Vaults / SFTP |
| ⌘3–9 | Select a terminal tab |
| ⌘T / ⌘W | Open a local preview / close the active terminal or window |
| Esc | Dismiss the editor, clear search, or leave a group |

See the [design brief](GLOSSARY.md) for the intended product and [contributing guide](CONTRIBUTING.md) for development checks.

## License

[MIT](LICENSE). OpenMono is bundled under the [SIL Open Font License](assets/fonts/OFL.txt).
