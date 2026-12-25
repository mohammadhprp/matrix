# Security

Use [private vulnerability reporting](https://github.com/mohammadhprp/matrix/security/advisories/new) to report security issues. Include the commit, OS version, impact, and steps to reproduce with fictional data.

## Credentials and storage

- Passwords and private keys are stored as generic passwords in macOS Keychain under service `com.github.mohammadhprp.matrix.credential`, keyed by credential ID. Only credential metadata (label, username, kind) is stored in the local SQLite vault.
- The local vault file is created with mode `0600` inside an owner-only directory. It is unencrypted unless you set a passphrase in Settings → Vault; setting a passphrase encrypts the vault payload with PBKDF2-HMAC-SHA256 and AES-256-GCM.
- Encrypted iCloud Drive snapshots use PBKDF2-HMAC-SHA256 and AES-256-GCM. Losing the snapshot passphrase makes the snapshot unrecoverable.
- “Sync keys and identities” is on by default for new vaults. When on, publishing a snapshot reads the selected secrets from Keychain and includes them inside the encrypted snapshot. Turn it off to keep secrets local; snapshots then carry only credential metadata. Import restores missing Keychain items only when the local toggle is on and never overwrites an existing Keychain item.
- Key material is validated and zeroized where practical. Temporary per-session `ssh-agent` directories and askpass sockets use mode `0700` under `/private/tmp` and are removed when the session ends. Loaded keys expire from the temporary agent after 120 seconds.

## Connections

- Embedded sessions run the system `/usr/bin/ssh` or `/usr/bin/sftp` in a pseudo-terminal. interactive SSH uses your local host-key verification policy; noninteractive SFTP and OS probes require already trusted host keys. Embedded SSH enables only a fixed local readiness command in an owner-only temporary directory and never treats remote text as proof of authentication.
- Destinations and forwarding operands are validated and passed as argument vectors, not free-form shell commands. Forwarding listeners bind to `127.0.0.1`; agent and X11 forwarding are disabled.
- Terminal output is treated as untrusted: it cannot read the local clipboard or rewrite trusted tab labels. Multiline or control-character paste requires review.
- The previous external Terminal handoff remains available as an explicit fallback. Alias import never executes configuration commands, copies secrets, or connects to a server. Known Hosts is a read-only view of the default ~/.ssh/known_hosts file; it does not reflect every custom OpenSSH trust source.

## Release status

- Maintainer builds are ad-hoc signed and carry a detached ZIP signature. Public binaries are not yet Developer ID signed or notarized.
- Use `--demo` for screenshots and issue reports. Never include real host inventories, addresses, credentials, or terminal output in issues or commits.
