# Matrix

A native, cross-platform SSH client for developers and engineers. Matrix combines the usability of Termius, the minimalist aesthetic of OpenCode, and the visual identity of The Matrix.

Fast, private, keyboard-first, and free from mandatory accounts or subscriptions.

## Visual identity

**Logo**

- Minimalist, abstract digital rain inspired by [The Matrix](https://commons.wikimedia.org/wiki/File:The.Matrix.glmatrix.2.png).
- Five vertical streams of fragmented green pixels with varying heights and brightness.
- Pure black background.
- No letters, typography, gradients, or excessive glow.
- Recognizable even at 16×16 pixels.

**Design direction**

Follow the layout and interaction patterns of Termius with the monochromatic visual language of [OpenCode](https://opencode.ai/brand).

The interface should feel like a native macOS developer tool. Clean, compact, quiet, and precise. Avoid exaggerated cyberpunk aesthetics.

## Color palette

| Color | Hex | Usage |
|---|---|---|
| Void | `#0A0A0A` | Terminal background |
| Carbon | `#141414` | Main background |
| Graphite | `#1F1F1F` | Sidebar and cards |
| Elevated | `#292929` | Hover states |
| Border | `#343434` | Dividers and outlines |
| Muted | `#4B4B4B` | Inactive elements |
| Silver | `#AEAEAE` | Secondary text |
| White | `#EEEEEE` | Primary text |
| Matrix Green | `#00FF66` | Logo and terminal cursor |
| Active Green | `#4ADE80` | Connected states |
| Amber | `#FBBF24` | Warnings |
| Red | `#F87171` | Errors and disconnections |

Keep the interface predominantly monochrome. Use green sparingly to highlight meaningful states.

## Typography

| Element | Font | Size |
|---|---|---|
| Interface | SF Pro Text | 13px |
| Section headings | SF Pro Display Semibold | 14px |
| Secondary information | SF Pro Text | 12px |
| Terminal | [OpenMono](https://openmono.com/) | 14px |
| IP addresses and commands | OpenMono | 12px |

Use native system font fallbacks outside Apple platforms.

## Application layout

### Top bar

A compact native title bar with integrated tabs.

- Vaults
- SFTP
- Active SSH sessions
- New tab button
- Connection indicators

Support draggable tabs, split terminals, and keyboard navigation.

### Sidebar

A collapsible 200px navigation panel with lightweight outline icons.

- Hosts
- Keychain
- Port Forwarding
- Snippets
- Known Hosts
- Connection History

Place Settings and Lock Vault at the bottom.

### Hosts dashboard

Follow the attached Termius reference closely.

- Full-width search and quick-connect field.
- Compact toolbar with New Host, New Group, and Local Terminal.
- Groups displayed above individual hosts.
- Responsive grid and list views.
- Host cards with operating system icon, display name, username, and connection status.
- Right-side drawer for creating and editing hosts.

Use subtle borders, 8px corner radii, consistent spacing, and restrained hover effects.

### Terminal

A distraction-free terminal experience with OpenMono typography and a near-black background.

- Multiple simultaneous SSH sessions.
- Horizontal and vertical splits.
- Search through scrollback.
- Copy and paste.
- Configurable cursor and font size.
- Automatic reconnection.
- Session-specific color profiles.
- SFTP access alongside the terminal.

## Vault and privacy

Matrix should be local-first and work entirely offline except when connecting to servers or synchronizing data.

Offer two storage modes.

| Local Vault | iCloud Vault |
|---|---|
| Stored on the device | Synchronized through iCloud Drive |
| Master password protection | Master password protection |
| Portable encrypted file | End-to-end encrypted vault file |
| Cross-platform compatibility | Apple ecosystem integration |

The vault should contain hosts, folders, SSH keys, passwords, usernames, snippets, port forwarding rules, and configuration.

Use a versioned, portable encrypted format with Argon2id and XChaCha20-Poly1305. Support optional biometric unlocking through native operating system facilities.

## Technology

- **Languages** — Rust for the native application and [Blood](https://github.com/anomalyco/blood) for core logic
- **Build** — Cargo compiles the Blood core as a static library and links it into the Rust application
- **UI framework** — [Rune](https://github.com/anomalyco/rune)
- **Terminal font** — OpenMono
- **Interface font** — SF Pro
- **Storage** — Encrypted portable vault
- **Synchronization** — Optional iCloud Drive
- **Platforms** — macOS first, followed by Linux and Windows

## Design principles

- Native performance.
- Keyboard-first interactions.
- Minimal visual noise.
- No unnecessary animations.
- No oversized cards or buttons.
- No glassmorphism.
- No mandatory cloud services.
- No telemetry by default.

**Termius for usability. OpenCode for aesthetics. The Matrix for identity.**
