# Security

Use [private vulnerability reporting](https://github.com/mohammadhprp/matrix/security/advisories/new) to report security issues. Include the commit, OS version, impact, and steps to reproduce with fictional data.

The local SQLite database is unencrypted. Never store passwords, private keys or secret snippets in matrix. Authentication and host key verification happen in macOS Terminal through OpenSSH. Check the destination before connecting. Manual iCloud Drive snapshots use AES-256-GCM and a passphrase; losing the passphrase makes the snapshot unrecoverable. Use demo mode for screenshots and issue reports.
