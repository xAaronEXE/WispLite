# WispLite status

Version: **1.0.0** · Date: 2026-12-26 · Target: Windows 11 x64

## What is in this build

- Product identity split from Wisp: visible name `WispLite`, binary `wisplite.exe`, data
  folder `%LOCALAPPDATA%\WispLite`, portable variable `WISPLITE_HOME`, own icon.
- Explorer companion bar with the preserved Smooth layout contract: bottom edge, four main
  islands, top row of eight, pill height 46, navy / white / teal look.
- Preview contract: `--try` starts beside the taskbar and changes nothing persistent;
  `--quit`, `--restore`, `--version`, `--help`, `--render`, `--install`, `--uninstall`.
- Clear-all notifications asks for confirmation and reports failures instead of silently
  emptying the list.
- Update checking is off: `release::FEED_READY = false`, the About page shows
  "Local build: update checks are off until a release feed exists", and the settings toggle
  is hidden. `update::look` returns "nothing" without network access.
- Hosted GitHub workflows are inactive (renamed to `*.yml.disabled`): no CI, no releases.
- No telemetry, accounts, ads or update nagging. Private features default off.

## What is not in this build

- A full desktop shell, file manager or taskbar replacement. That is the separate `Wisp`
  project.
- A public update feed. None exists; the code path stays guarded and tested.
- Validation on a live desktop from this build session: the bar was **not** launched
  visibly and no taskbar takeover was run on the host PC, by design. Rendering (`--render`)
  and all automated tests were run instead.
- Code signing (no certificate was used).

## Requirements

Windows 11 x64 (developed on Windows 11 Home / EditionID `Core`, build 26300), WebView2
runtime, no administrator rights needed for preview or per-user install.

## Known limits

- The Electron-style limitations of the shared code base apply: notifications come from
  Windows' own notification store; some widgets depend on local sources (Claude Code status
  line, T3/Codex files) and stay off until switched on.
- One existing test is ignored because it needs game history on the machine.

## Blockers

None for the companion bar scope. The reconstruction gaps are listed in
[RECONSTRUCTION.md](RECONSTRUCTION.md).
