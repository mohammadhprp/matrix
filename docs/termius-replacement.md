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
