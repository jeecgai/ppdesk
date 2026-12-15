/* 英文词典：被控端发给控制端的提示代码（peer::<code>，见 ppdesk-host / ssh_pair.rs 里的 code 字段；中文显示原 msg）。 */
(function (L) {
  L.en = Object.assign(L.en || {}, {
    // ---- toast（ctrl 通道 {t:'toast', msg, code, args}）----
    'peer::capture-encode-failed': 'Screen capture or encoding failed on the remote computer. This session has ended. Please reconnect.',
    'peer::capture-stopped': 'Screen capture on the remote computer has stopped.',
    'peer::display-not-found': 'Display not found.',
    'peer::display-switch-failed': 'Failed to switch displays: {detail}',
    'peer::clip-folders-skipped': 'Skipped {count} folder(s) on the remote clipboard. Folders aren’t synced yet.',
    'peer::clip-text-too-big': 'The remote clipboard text is over {size}, so it wasn’t synced.',
    'peer::clip-image-too-big': 'The remote clipboard image is over {size}, so it wasn’t synced.',
    'peer::clip-files-too-big': 'The remote clipboard files are over {size} in total, so they weren’t synced.',
    'peer::clip-too-many-files': 'Up to {max} files can be synced at once. They weren’t synced.',
    'peer::clip-only-folders': 'The remote clipboard only has folders. Folder sync isn’t supported yet.',
    'peer::clip-read-failed': 'Failed to read the remote clipboard {kind}: {detail}',
    'peer::clip-encode-failed': 'Failed to encode the remote clipboard image: {detail}',
    'peer::clip-send-failed': 'Failed to send the clipboard content: {detail}',
    'peer::clip-write-failed': 'Failed to write to the clipboard: {detail}',
    'peer::clip-recv-failed': 'Failed to receive the remote clipboard content: {detail}',
    'peer::ctrl-alt-del-blocked': 'Windows doesn’t allow Ctrl+Alt+Del to be sent remotely.',
    // ---- 文件传输（file 通道 file-done 的 error）----
    'peer::file-too-long': 'The received data is longer than the declared file size.',
    'peer::file-incomplete': 'The file is incomplete.',
    'peer::file-create-failed': 'The remote computer couldn’t create the file.',
    'peer::file-aborted': 'The transfer was interrupted.',
    'peer::file-overflow': 'The receiver couldn’t write data fast enough, so the transfer was stopped.',
    'peer::file-write-error': 'The remote computer failed to write the file.',
    'peer::file-write-failed': 'The remote computer failed to write the file: {detail}',
    'peer::file-save-failed': 'Failed to save the file: {detail}',
    'peer::file-failed': 'The file transfer failed: {detail}',
    // ---- 分辨率（res-result 的 msg）----
    'peer::res-rdp': 'The resolution can’t be changed over Remote Desktop.',
    'peer::res-unsupported': 'Changing the resolution isn’t supported on the remote computer.',
    'peer::res-no-device': 'Couldn’t find the remote display.',
    'peer::res-bad-mode': 'That resolution isn’t available on the remote display.',
    'peer::res-failed': 'Couldn’t change the resolution. {detail}',
    'peer::res-restore-invalid': 'The saved original resolution is invalid, so it was removed.',
    'peer::res-restore-failed': 'Couldn’t restore the original resolution. {detail}',
    // ---- SSH 配对（ssh-pair-result）----
    'peer::ssh-denied': 'The user on the remote computer denied the SSH pairing.',
    'peer::ssh-trust-failed': 'Failed to save the pairing information: {detail}',
    'peer::ssh-auth-failed': 'Failed to write the SSH authorized_keys file: {detail}',
  });
})(window.__PPDESK_LOCALES__ = window.__PPDESK_LOCALES__ || {});
