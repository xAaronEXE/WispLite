# WispLite architecture

WispLite keeps the upstream crate split so code can be compared with Smooth and with Wisp:

- `smooth-shapes` — colours, geometry, primitive drawing.
- `smooth-core` — pure logic and data: config, layout, edits, search, notifications,
  release parsing, translations (`pl.txt`), store. `APP`, `APP_ID` and `HOME_VAR` live in
  `lib.rs` and are the only place product names are defined.
- `smooth-platform` — Windows wrappers: registry, taskbar appbar, notifications, tray, apps.
  `util::data_dir()` returns `%LOCALAPPDATA%\WispLite` or `WISPLITE_HOME`.
- `smooth-compose` — rendering back end (Direct2D / DirectWrite / Win2D-compatible helpers).
- `smooth-shell` (`crates/shell`) — the bar, panels, settings, installer, updater, guard and
  render harness.

## Product split

WispLite is the Explorer companion. It has no shell replacement, no legacy profile import and
no recovery service. The two stateful guarantees are:

1. **Preview contract**: `--try` sets `app::Run { trial: true }`, hides nothing and claims no
   keys.
2. **Taskbar restore**: compatible runs write a taskbar note (`%LOCALAPPDATA%\WispLite\
   taskbar.txt`) before hiding the taskbar; `--restore`, `--quit`, startup and the guard
   process bring it back. `--restore` is idempotent.

## Updating

The updater code is present and tested but inert: `release::FEED_READY` is `false`. The
About page hides fetch controls and shows a local-build note; `app::look_for_update` returns
immediately and `update::look` reports "nothing" without network access. When an
authenticated WispLite release feed exists, setting the constant to `true` re-enables the
tested path (validate under `xAaronEXE/WispLite`, SHA-256 check, `.new.exe` / `.old.exe`
handover).

## Install and uninstall

`--install` copies to `%LOCALAPPDATA%\Programs\WispLite`, writes a Start Menu shortcut and
per-user registry entries (`Run\WispLite`, `Uninstall\WispLite`). `--uninstall` removes them,
restores the taskbar, removes the Claude hook only if it was installed by WispLite, and asks
before deleting the profile folder (never when `WISPLITE_HOME` is set).
