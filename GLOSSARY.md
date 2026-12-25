# matrix

A native, cross-platform SSH client for developers and engineers. The app combines the usability of Termius, the dark surfaces of Raycast, and the digital rain of The Matrix. Write the app name as **matrix** in the interface, documentation, and distribution files.

Fast, private, keyboard-first, and free from mandatory accounts or subscriptions.

## Visual identity

**Logo**

- Minimalist, abstract digital rain inspired by [The Matrix](https://commons.wikimedia.org/wiki/File:The.Matrix.glmatrix.2.png).
- Five vertical streams of fragmented green pixels with varying heights and brightness.
- Pure black background.
- No letters, typography, gradients, or excessive glow.
- Recognizable even at 16×16 pixels.

**Design direction**

Follow the layout and interaction patterns of Termius. Use Termius-style flat, softly rounded cards, compact chrome and a cool charcoal hierarchy. Keep the terminal noticeably darker than the vault and file panes. Keep the existing green digital rain, SF Pro interface, and OpenMono terminal.

The interface should feel like a native macOS developer tool. Clean, compact, quiet, and precise. Avoid exaggerated cyberpunk aesthetics.

## Color palette

| Color | Hex | Usage |
|---|---|---|
| Void Black | `#13161C` | Main canvas |
| Terminal Ink | `#0B0D11` | Terminal canvas |
| Ink | `#191D24` | Title bar, sidebar, cards, and editor drawer |
| Obsidian | `#212631` | Recessed fields, secondary actions, and card hover |
| Graphite | `#292F3B` | Selected navigation, badges, and icon backgrounds |
| Slate | `#323945` | Dividers and secondary button outlines |
| Border | `#3E4756` | Card, tab, and input outlines |
| Iron | `#505764` | Text and icons on light buttons; hovered card outlines |
| Smoke | `#818A99` | Inactive indicators |
| Ash | `#A8B0BF` | Secondary text, inactive labels, and placeholders |
| Mist | `#E0E5ED` | Primary button fill and high-contrast icons |
| Pure White | `#F3F5FA` | Headings, primary text, and active labels |
| Matrix Green | `#00FF66` | Logo and terminal cursor |
| Active Green | `#4ADE80` | Connected states |
| Amber | `#FBBF24` | Warnings |
| Red | `#F87171` | Errors and disconnections |

Green is the only brand accent. Reserve amber and red for warnings and failures. Keep action buttons neutral.

## Spacing and surfaces

- Start with an 8px spacing unit. Use 24px dashboard margins, 16px card insets, 12px grid gaps, and 8px between related controls.
- Give compact grid cards a 60px height, 11px radius, flat charcoal fill and a subtle outline only on hover or selection.
- Use 8px corners for buttons, tabs, navigation rows, list rows, and input fields. Use 6px corners for small count and shortcut badges.
- Use rounded square icon tiles to distinguish operating systems and groups. Keep green connection indicators separate from the icon.
- Use Mist with Iron text for New Host and Save. Use Obsidian with a Slate outline for secondary actions. Lighten the surface or edge on hover.
- Keep navigation integrated into the window. Reserve the full-bleed digital rain artwork for the app icon.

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

A collapsible 188px navigation panel with lightweight outline icons.

- Hosts
- Keychain
- Port Forwarding
- Snippets
- Known Hosts
- Logs

Open Settings from the matrix application menu with ⌘,. Use a separate window with General, Vault, Terminal, SFTP, Logs, Shortcuts, and About sections. Keep vault controls in Vault. About matrix opens the About section directly.

### Hosts dashboard

Follow the attached Termius reference closely.

- Search and quick-connect integrated into the toolbar at regular widths, full-width at compact sizes.
- Compact toolbar with New Host, New Group, and Local Terminal.
- Groups displayed above individual hosts.
- Responsive grid and list views.
- Host cards with operating system icon, display name, username, and connection status.
- Right-side drawer for creating and editing hosts; full content-width editor in narrow windows. Connection fields precede optional metadata.

Allow at least 278px per grid card where space permits. Recalculate the column count when the sidebar or editor changes width. Keep a single column in narrow spaces.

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

The app should be local-first and work entirely offline except when connecting to servers or synchronizing data.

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

**Termius for usability. Raycast for surfaces. The Matrix for identity.**
