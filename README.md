# WispLite

A floating bar for Windows 11 that sits beside the Explorer taskbar and leaves it in place.

WispLite is free software under the **GNU General Public License version 3 only** (`GPL-3.0-only`).
It has no telemetry, no accounts, no ads and no update nagging. Private features (clipboard
history, screen time, AI limits, GitHub feed) are off by default. Update checks are disabled:
`release::FEED_READY` is `false` and the About page says so.

WispLite is an independent project, not connected with Microsoft. It is derived from
[Smooth](https://github.com/fursonek/smooth) by its contributors (GPL-3.0); the original
baseline was reconstructed from that upstream tag and is documented in
[docs/RECONSTRUCTION.md](docs/RECONSTRUCTION.md).

![WispLite bar](docs/screenshots/bar.png)

## What it is

- Visible name **WispLite**, binary `wisplite.exe`, version `1.0.0`.
- Compatible companion mode: a bar with the existing layout (bottom edge, four main islands,
  top row of eight, pill height 46) and the familiar navy / white / teal icon.
- Runs beside the Windows taskbar. It never replaces Explorer, never registers a shell, and
  never claims to be a full desktop environment.
- Full Wisp desktop features (standalone shell, protected-profile handover) belong to the
  separate project `xAaronEXE/Wisp`.

## Data and namespaces

| Item | WispLite value |
| --- | --- |
| Data folder | `%LOCALAPPDATA%\WispLite` |
| Portable override | `WISPLITE_HOME` |
| Startup / Install key names | `WispLite` |
| Uninstall key | `Software\Microsoft\Windows\CurrentVersion\Uninstall\WispLite` |
| Programs folder | `%LOCALAPPDATA%\Programs\WispLite` |
| Start Menu shortcut | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\WispLite.lnk` |
| Claude status-line hook | `wisplite.exe --wisplite-statusline` |

WispLite never reads or writes `%LOCALAPPDATA%\Wisp`, the old Wisp profile.

## Use it

```powershell
.\wisplite.exe --try          # preview beside the taskbar; nothing persistent changes
.\wisplite.exe                # normal compatible run
.\wisplite.exe --version
.\wisplite.exe --help
.\wisplite.exe --restore      # bring the Windows taskbar back at once
.\wisplite.exe --quit
.\wisplite.exe --install      # copy to Programs, add shortcut and Installed apps entry
.\wisplite.exe --uninstall
```

`--try` hides nothing, claims no keys and writes no recovery or startup changes; it only
reads the profile you point it at (`WISPLITE_HOME` or `%LOCALAPPDATA%\WispLite`).

More in [docs/USER-GUIDE.md](docs/USER-GUIDE.md), status and limits in
[docs/STATUS.md](docs/STATUS.md).

## Build and test

Requirements: Windows 11 x64, Rust 1.100.1 (MSVC toolchain), WebView2 runtime present.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --no-fail-fast
cargo build --release --locked
```

The release binary is `target/release/wisplite.exe`. Tests: **172 passed, 0 failed,
1 ignored** (the ignored test needs game history and is unrelated to the shell). Details in
[docs/TESTING.md](docs/TESTING.md).

Rendered previews (no desktop takeover) can be produced without starting the bar:

```powershell
.\target\release\wisplite.exe --render bar out-bar.png
```

## Repository layout

- `crates/core` — logic that decides without Windows (config, layout, edits, store, release).
- `crates/shell` — the window, bar, panels, settings, installer and updater code.
- `crates/platform` — thin wrappers around Windows APIs.
- `docs/` — user guide, status, privacy, testing, reconstruction notes.

## License

GPL-3.0-only. See [LICENSE](LICENSE). Copyright belongs to the Smooth contributors and WispLite
contributors.
