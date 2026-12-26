# Reconstruction note

The original working checkout and its snapshot of the customized Wisp source were deleted
from this computer by an external process during the previous session. No copy survived. To
keep the work moving, the baseline was **reconstructed**, not recovered.

## What the baseline is

- Upstream project: [fursonek/smooth](https://github.com/fursonek/smooth), tag `v0.5.0`,
  commit `42bcc18a8b64c7e0c5b82c5d0191aff53a04daea`, full history (71 commits) cloned.
- On top of that commit, a single baseline commit `91a67e6` ("Wisp 0.5.0 customized baseline
  (reconstructed)") reapplies the local customizations that had been observed before the loss:
  product name Wisp, Polish strings, settings toggles, notification clear-all confirmation,
  screen-time and privacy defaults off, release/repository placeholders, tests and docs.
- Icons were redrawn from the described look (navy rounded tile, white islands, teal pill;
  WispLite adds a white "L" mark) with a small Python/PIL script. The original `.ico` bytes
  were not recovered.

## What is known to differ or is missing

- Exact original source lines, commit history and any changes not observed before the loss.
- The original executable (`3,585,024` bytes, SHA-256 starting `e665e5f0…`) and its icon.
- The original `Preview Wisp.lnk` and the `%LOCALAPPDATA%\Wisp` profile on this PC no longer
  exist; neither was recreated on the host.

## Durable baseline copies

`C:\Users\desse\WispBaselineBackup` holds:

- `Wisp-baseline.exe`, `Wisp-baseline-source.zip`, `Wisp-baseline.bundle`, `LICENSE`,
  `MANIFEST.sha256`, `RECONSTRUCTION.md`.

The WispLite and Wisp repositories descend from that baseline commit, so this file stays in
both histories. If you have the original source or icon elsewhere, compare it against commit
`91a67e6` and reapply product-specific changes on top.
