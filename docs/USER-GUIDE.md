# WispLite user guide

## Starting it

| Command | What it does |
| --- | --- |
| `wisplite.exe` | Starts the bar, or opens the settings of the running copy. |
| `wisplite.exe --try` | Preview beside the Windows taskbar. Nothing persistent changes: no recovery record, no startup entry, no hidden taskbar. |
| `wisplite.exe --quit` | Ends the running copy and restores the taskbar if needed. |
| `wisplite.exe --restore` | Brings the Windows taskbar back at once. Safe to run repeatedly. |
| `wisplite.exe --version` / `--help` | Prints version (for example `WispLite 1.0.0`) or options. |
| `wisplite.exe --install` | Copies the program to `%LOCALAPPDATA%\Programs\WispLite`, creates a Start Menu shortcut and an entry in Installed apps. |
| `wisplite.exe --uninstall` | Removes that copy, the shortcut and the startup/Installed apps entries. Asks before deleting settings. |

You can keep the exe anywhere and run it directly; `--install` is optional.

## Where your data lives

`%LOCALAPPDATA%\WispLite`. Set `WISPLITE_HOME` to use a different folder (portable or test).
WispLite never opens `%LOCALAPPDATA%\Wisp`, which belongs to the older Wisp product.

Files you might see: `config.toml` (settings), `notes`, `stash.json`, `screen.json`,
`crash.txt` (only after a crash), and optional feature data. Deleting `config.toml` restores
defaults on the next start.

## Privacy defaults

Everything that reads private data starts switched off:

- clipboard history, screen time, GitHub feed, AI limits (T3 / Codex), notification reading,
  alert codes and screenshots.
- The Claude Code status-line hook is installed only when you press its button in settings.
- No network requests for updates: the update feed is disabled in this build.

See [PRIVACY.md](PRIVACY.md).

## Settings

Open settings by starting `wisplite.exe` again. Pages cover General, Appearance, Bar, Home
panel, Start and search, Notifications, Shortcuts, AI limits, Weather and accounts, Privacy
and About. The About page shows the version and the local-build note.

## If something goes wrong

1. Run `wisplite.exe --restore` (or `--quit`) from a terminal or Task Manager
   (File > Run new task).
2. If the settings file is damaged, rename `%LOCALAPPDATA%\WispLite\config.toml` aside while
   WispLite is not running; defaults are recreated.
3. `crash.txt` in the data folder holds the last panic report.
