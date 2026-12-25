# Daily-driver acceptance checklist

Goal: replace Termius for personal macOS administration, not reproduce its team or mobile product. Compare with [Termius's current features](https://www.termius.com/) and [desktop workflows](https://termius.com/free-ssh-client-for-windows). Prioritize reliable existing hosts, credentials, shells, file transfer and recovery.

| Area | matrix status | Acceptance before retiring Termius |
| --- | --- | --- |
| Hosts and search | Saved hosts, tags, groups, quick connect, literal local SSH alias import | Import a copy of the user's inventory, including nonstandard ports and multiple aliases; compare endpoints; no automatic connections. |
| SSH and terminal | Embedded PTY, splits, resize, scrollback, paste review, verified auth signal, reconnect | New and changed host keys, password, encrypted key, MFA, agent and jump host on an isolated Mac fixture; repeated close/reopen, tmux/vim, Unicode and IME. |
| Credentials | Keychain, reusable identities, private/public import and key-pair validation | Restore and rotate a key/passphrase, verify used identity, reject mismatched keys; Keychain access denied/revoked must fail safely. |
| SFTP | Dual pane, bounded/cancellable batches, staged file transfers, no-clobber publication | Known-host/password/key auth, folder and large-file transfer, disconnect, conflict, symlink, remote quota and network interruption; persistent session and progress/resume remain missing. |
| Port forwarding | Saved loopback rules, local/remote/dynamic modes | Verify all three modes, local listener conflicts, failed forwarding, restart and cleanup. No downstream-health assumption. |
| Snippets and logs | Saved snippets with paste review; transient session events | Search and use snippets across active panes; privacy-preserving event history, if desired. Known Hosts shows real fingerprints from the default OpenSSH file; editing and effective custom-file discovery remain out of scope. |
| Vault and recovery | SQLite; optional encrypted storage; encrypted iCloud snapshots with addition-only merge | Clean Mac backup/restore test; two-device edit/deletion/conflict handling not implemented. No loss on incorrect passphrase, interrupted writes or Keychain denial. |
| Daily workflow | Keyboard-first search, tabs, splits, native UI | Remember preferred layout, recent hosts and explicit workspace restoration without unrequested reconnection; compare one normal workday against Termius. |
| Distribution | Local DMG/ZIP build | Native macOS build and installed-app smoke test; Developer ID signing/notarization and verified update/rollback before public distribution. |

## Next priorities

1. **P0, before migration:** native macOS build and real disposable SSH/SFTP fixture suite; import preview and verified CSV migration for hosts not already represented in OpenSSH; verify encrypted vault restore.
2. **P0, reliability:** native terminal input/resize and disconnect behavior, known-host custom-file and changed-key verification, persistent authenticated SFTP with progress, cancellation and safe conflict choices.
3. **P1, everyday UX:** editable named workspaces, recent/favorite hosts, tunnel control/status, key generation, explicit per-host jump settings, search and keyboard accessibility.
4. **P1, recovery:** conflict-aware encrypted snapshot edit/delete handling, restore preview, automatic sync only with verified offline and two-device behavior, signed updates.
5. **Not required for the initial personal desktop replacement:** team vault sharing, collaborative terminal, serial/Telnet, and mobile clients. Add only if the workflow actually requires them.

Retain Termius until the first two priorities pass using representative disposable fixtures and a normal workday. A green build or demo does not validate Keychain, a real remote host, iCloud, or a notarized Mac package.


## First workday migration

- Keep Termius installed with its vault untouched. Create an independent backup before editing or migrating credentials.
- Download the latest successful [macOS preview artifact](https://github.com/mohammadhprp/matrix/actions/workflows/macos-preview.yml) on an Apple Silicon Mac running macOS 15 or newer. Unzip the Actions artifact, verify the DMG with `shasum -a 256 -c matrix.dmg.sha256`, and install the app. The preview is ad-hoc signed; it is not notarized. If macOS blocks it, use the local source build described in the README rather than weakening Gatekeeper.
- Import local OpenSSH aliases using the download icon on Hosts. The importer never copies private keys, passwords, or evaluates directives. Check your imported destinations and independently verify unfamiliar host fingerprints.
- Add hosts and credentials that only exist in Termius manually. Do not remove or overwrite anything in Termius during migration. Use a disposable or low-risk host for the first connection, then exercise reconnect, split, a small upload/download, and a loopback tunnel if you use one.
- Enable vault encryption with a unique passphrase, publish an encrypted snapshot, and verify restore separately before relying on it. Encrypted snapshot sync remains addition-only.
- Keep a terminal or Termius fallback during the first workday, especially for large or interrupted SFTP transfers. Move your actual daily workflow once SSH, credentials and recovery pass on your Mac.
