# WispLite testing

Environment used: Windows 11 Home (EditionID `Core`), build 26300.10253, Rust 1.100.1 MSVC,
offline cargo cache (`--locked`).

## Commands run

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --no-fail-fast
cargo build --release --locked
```

## Results

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo test --workspace --locked --no-fail-fast` | 172 passed, 0 failed, 1 ignored |
| `cargo build --release --locked` | `target/release/wisplite.exe` built |

Test totals per target (final run): core unit tests 97, two platform/core integration suites 6
and 6, layout/other 28 with 1 ignored (needs game history), store suite 4, shell suite 31.
Doc-tests 0. The one ignored test is pre-existing and unrelated to WispLite changes.

## What the tests cover for this product

- Product constants: `APP = "WispLite"`, `APP_ID = "WispLite"`, `HOME_VAR = "WISPLITE_HOME"`,
  and data folder isolation from Wisp.
- Update feed guard: `FEED_READY = false`; replacement file names `wisplite.new.exe` /
  `wisplite.old.exe`; release parser accepts only URLs under `xAaronEXE/WispLite`.
- Settings text: every `tr("…")` string has an entry in `pl.txt`; menu and About texts use
  WispLite and the local-build note.
- Installer names and uninstall key use WispLite and `smooth_core::HOME_VAR`.

## Not tested on this machine

- No visible start of `wisplite.exe` (no `--try`, no normal run, no `--install`): the taskbar
  and personal profile were deliberately left untouched.
- `--render` was run for `bar`, `home`, `notes`, `start`, `about` with an isolated
  `WISPLITE_HOME`; the images are under `docs/screenshots/`.
- `--version` and `--help` were run with an isolated `WISPLITE_HOME`.
