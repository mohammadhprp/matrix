# Changelog

## Unreleased

### Added

- Native macOS layout preview built with Rust and Rune, with a collapsible sidebar and integrated title bar tabs.
- Sample hosts and groups with search, grid and list views, and an in-memory editor.
- Terminal previews with horizontal and vertical splits, a two-pane SFTP placeholder, and keyboard navigation.
- Local macOS app packaging with the Matrix icon and bundled OpenMono font.
- Drag-to-install DMG, ZIP archive, SHA-256 checksums, and a detached ZIP signature for maintainer builds.
- Blood core for responsive grid sizing, linked automatically by Cargo.

The preview uses simulated sessions. It does not open network connections, run commands, or persist vault data.

### Fixed

- The digital rain fills the macOS Dock icon without an inset frame.
