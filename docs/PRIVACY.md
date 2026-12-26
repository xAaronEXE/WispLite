# WispLite privacy

WispLite is local-first free software. It collects no telemetry, creates no account, shows no
ads and does not nag for updates.

## Network

Update checking is compiled off (`smooth_core::release::FEED_READY = false`). No version
check runs, no GitHub release request is made, and nothing is downloaded or installed.
Optional features that can use the network (weather, GitHub feed, AI accounts) are off by
default and only contact services after you configure and enable them.

## Local data that is off by default

| Feature | Default | What it reads when enabled |
| --- | --- | --- |
| Clipboard history | off | clipboard text and pictures, stored in the profile |
| Screen time | off | active window titles / app use, stored locally |
| GitHub feed | off | GitHub activity for the account you enter |
| AI limits (T3 / Codex) | off | local app data files you configure |
| Alert codes / screenshots | off | notifications and screenshots while enabled |
| Claude Code status line | off | JSON sent to the status-line command; stored locally |

## What WispLite never does

- It does not read or write `%LOCALAPPDATA%\Wisp`, the legacy Wisp profile.
- It does not send your notes, clipboard, notifications or screen time anywhere.
- It does not create startup entries unless you switch autostart on or run `--install`.
- It never asks for administrator rights for preview or per-user install.

## Removing data

`--uninstall` removes the program and startup entries and asks separately before deleting the
profile. You can also delete `%LOCALAPPDATA%\WispLite` (or your `WISPLITE_HOME` folder)
yourself at any time.
