# WispLite changes from the reconstructed baseline

- Renamed product identity: visible name `WispLite`, binary `wisplite.exe`, version `1.0.0`,
  data folder `%LOCALAPPDATA%\WispLite`, portable variable `WISPLITE_HOME`, own icon
  (`crates/shell/res/wisplite.ico`).
- Removed any sharing with Wisp: uninstall key `Uninstall\WispLite`, programs folder
  `Programs\WispLite`, shortcut `WispLite.lnk`, window classes `WispLiteShell*`, guard mutex
  `Local\WispLiteShell-`, Claude hook flag `--wisplite-statusline` and backup
  `settings.json.before-wisplite`.
- Release: `REPO = "xAaronEXE/WispLite"`, `FEED_READY = false`; About page shows the
  local-build note and hides update controls; `update::look` and `app::look_for_update` stop
  immediately; updated-file names `wisplite.new.exe` / `wisplite.old.exe`.
- Diagnostic env names: `WISPLITE_SCREEN`, `WISPLITE_TEST`.
- Clear-all notifications: confirmation step, error reporting when Windows does not clear
  them, Polish strings and translations.
- Disabled GitHub workflows (`ci.yml.disabled`, `release.yml.disabled`).
- Added documentation (`docs/`) and rendered previews (`docs/screenshots/`).
