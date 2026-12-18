// electron-builder afterPack hook (Linux only).
//
// Electron's Chromium sandbox needs either unprivileged user namespaces or a
// setuid-root chrome-sandbox helper. Ubuntu 24.04+ restricts user namespaces
// through AppArmor, and neither the AppImage nor the .tar.gz can ship a
// setuid helper, so Electron would abort on start. This hook renames the real
// executable to `<name>.bin` and puts a small launcher in its place that adds
// --no-sandbox only when the system cannot provide a working sandbox.
const fs = require('fs');
const path = require('path');

exports.default = async function linuxAfterPack(context) {
  if (context.electronPlatformName !== 'linux') return;

  const exeName = context.packager.executableName;
  const exePath = path.join(context.appOutDir, exeName);
  const binPath = `${exePath}.bin`;
  if (!fs.existsSync(exePath)) {
    throw new Error(`linux-after-pack: executable not found at ${exePath}`);
  }
  fs.renameSync(exePath, binPath);

  const launcher = `#!/bin/bash
# Launcher generated at build time (see app/scripts/linux-after-pack.cjs).
HERE="$(dirname "$(readlink -f "\${BASH_SOURCE[0]}")")"
BIN="$HERE/${exeName}.bin"
SANDBOX_ARGS=()

userns_ok=1
if [ -r /proc/sys/kernel/unprivileged_userns_clone ] && [ "$(cat /proc/sys/kernel/unprivileged_userns_clone)" = "0" ]; then
  userns_ok=0
fi
if [ -r /proc/sys/kernel/apparmor_restrict_unprivileged_userns ] && [ "$(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)" = "1" ]; then
  userns_ok=0
fi
suid_ok=0
if [ -u "$HERE/chrome-sandbox" ] && [ "$(stat -c %u "$HERE/chrome-sandbox" 2>/dev/null)" = "0" ]; then
  suid_ok=1
fi
if [ "$userns_ok" = "0" ] && [ "$suid_ok" = "0" ]; then
  SANDBOX_ARGS+=(--no-sandbox)
fi

exec "$BIN" "\${SANDBOX_ARGS[@]}" "$@"
`;
  fs.writeFileSync(exePath, launcher, { mode: 0o755 });
};
