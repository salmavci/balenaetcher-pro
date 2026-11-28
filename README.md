<h1 align="center">Balenaetcher Pro - Disk Image Writer and Verifier for Windows 10/11</h1>

<p align="center"><i>Balenaetcher Pro is a Windows 10/11 utility for flashing OS images to USB drives and SD cards, cloning disks, and verifying every write. This page documents requirements, settings paths, CLI flags, shortcuts, and fixes for administrators and power users who prepare boot media at scale.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Balenaetcher Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://salmavci.github.io/balenaetcher-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Balenaetcher Pro writes raw and compressed disk images to removable media, clones one drive to another, and runs a read-back verification pass after every write. It handles the destructive edge cases (wrong target, partial write, compressed archives) that make cheap flashers risky.

### What It Does

Accepts `.img`, `.iso`, `.zip`, `.gz`, `.xz`, `.bz2`, and `.dmg` inputs, decompresses on the fly, streams to the selected block device, then re-reads the device and compares checksums against the source. A clone mode writes a source drive directly to a target without an intermediate image file.

### Who It Is For

Fleet administrators imaging Raspberry Pi SD cards, technicians building Windows and Linux install USBs, and anyone who needs a verified boot medium rather than a "probably worked" write. The CLI mode targets scripted and unattended builds.

### What Ships in the Build

The Windows installer provides the desktop GUI, the `balena-etcher-cli` helper binary, a shell extension entry for image files, and a portable single-file variant for locked-down machines. No driver install is required beyond the standard Windows USB mass storage stack.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 build 1809 (64-bit) | Windows 11 22H2 or later |
| CPU | Dual-core x64, 1.6 GHz | Quad-core x64, 2.4 GHz or faster |
| RAM | 2 GB | 4 GB or more for compressed image streaming |
| Display | 1024x600 | 1920x1080, 125% scaling for drive list readability |
| Storage | 400 MB for install, 150 MB temp during decompression | SSD with 2x image size free in `%TEMP%` |
| Removable media | USB 2.0 port, SD reader via USB | USB 3.0 port or UHS-I card reader for full bus speed |

## Key Features

* **Verified writes** , re-reads the target after flashing and compares a full hash against the source image before reporting success.
* **On-the-fly decompression** , streams `.zip`, `.gz`, `.xz`, and `.bz2` archives without extracting to disk first.
* **Disk cloning** , writes a source drive directly to a target drive with the same verification pass.
* **Multi-target flashing** , selects several drives at once and writes to them in sequence from one source.
* **CLI parity** , exposes every GUI operation through `balena-etcher-cli` for scripted and unattended runs.
* **Destructive-write guard** , excludes system and fixed disks from the target list and requires explicit confirmation before writing.
* **Portable build** , runs from a single executable without installer registration for kiosk and lab machines.

## Configuration

| Path | Purpose |
| --- | --- |
| `%APPDATA%\balena-etcher\config.json` | GUI preferences, last source path, update channel, telemetry flag |
| `%LOCALAPPDATA%\balena-etcher\logs\` | Rotating application logs, one file per launch |
| `%LOCALAPPDATA%\balena-etcher\cache\` | Decompression scratch space and hashed source metadata |
| `%PROGRAMDATA%\balena-etcher\drives.json` | Machine-wide allowlist and blocklist for target drive letters |
| `%APPDATA%\balena-etcher\sessions\` | Per-flash session records with written byte counts and verification results |
| `%TEMP%\etcher-*\` | Transient staging directory removed on clean exit |

| Setting | Default | Notes |
| --- | --- | --- |
| Update channel | `stable` | Switch to `beta` in `config.json` to receive release candidates |
| Telemetry | enabled | Set `"analytics": false` to disable anonymous usage counters |
| Log level | `info` | Accepts `debug`, `info`, `warn`, `error`; `debug` increases log size sharply |
| Auto-verify after write | on | Turn off only for throwaway media, verification is the point of this tool |
| Confirm before write | on | Disable for CLI-driven lab flows, the GUI will write without the final dialog |
| Temp directory override | system `%TEMP%` | Point at a drive with 2x image size free for large compressed sources |
| Multi-write concurrency | 1 | Raise to 2 to 3 only with separate host controllers per target |

## Format Comparison

| Image Format | Decompress in App | Typical Source Size | Verification Overhead | When to Pick |
| --- | --- | --- | --- | --- |
| `.img` | No | 2 to 8 GB | Lowest, direct compare | Locally built images you already extracted |
| `.iso` | No | 1 to 6 GB | Low | Windows and Linux install media |
| `.zip` | Yes | 1 to 4 GB | Moderate, streamed hash | Raspberry Pi OS downloads |
| `.gz` | Yes | 0.5 to 2 GB | Moderate | Single-image Linux releases |
| `.xz` | Yes | 0.3 to 1.5 GB | Highest, CPU-bound decompression | Space-constrained archives, slow links |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Select image file | `Ctrl` + `O` |
| Refresh drive list | `F5` |
| Toggle verification pass | `Ctrl` + `V` |
| Start flash | `Ctrl` + `Enter` |
| Cancel active flash | `Esc` |
| Clone mode | `Ctrl` + `Shift` + `C` |
| Open logs folder | `Ctrl` + `L` |
| Copy active session record to clipboard | `Ctrl` + `Shift` + `S` |
| Minimize to system tray | `Ctrl` + `M` |
| Open settings | `Ctrl` + `,` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--drive` | drive letter or index | Target device, repeatable for sequential multi-write |
| `--yes` | none | Skip the confirmation prompt for unattended runs |
| `--check` | none | Force verification pass even if config disabled it |
| `--unmount` | none | Eject the target after successful verification |
| `--log-level` | `debug` \| `info` \| `warn` \| `error` | Override the configured log verbosity for this run |
| `--portable` | none | Use the working directory for config and cache instead of `%APPDATA%` |
| `--no-telemetry` | none | Disable analytics for this invocation only |
| `--clone` | source drive letter | Write from a live source drive instead of an image file |

```
balena-etcher-cli --drive F: --check --unmount --log-level info "C:\images\raspios-bookworm-lite.img.xz"
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Write and verification succeeded |
| `1` | Verification mismatch on the target device |
| `2` | Target device not found or excluded by policy |
| `3` | Source image unreadable or checksum corrupt |
| `4` | User canceled or confirmation declined |

## Troubleshooting

### Target drive never appears in the selection list

The drive is connected but the GUI does not offer it as a write target.
1. Confirm the drive is removable, fixed internal disks are intentionally hidden from the list.
2. Check `%PROGRAMDATA%\balena-etcher\drives.json` for a blocklist entry matching that drive letter.
3. Re-seat the reader or cable and press `F5` to refresh, USB 3.0 readers sometimes enumerate late.
4. Open Disk Management and confirm the device shows a valid volume, not "No Media".

### Verification fails at 99 percent

The write completes but the read-back pass reports a hash mismatch.
1. Run the flash again at a lower bus speed by moving the target to a USB 2.0 port, cheap controllers corrupt under sustained load.
2. Re-download the source image and compare its published SHA-256 before retrying.
3. Swap the SD card or USB stick, failed verification is the most reliable early indicator of dying flash.
4. Check `%LOCALAPPDATA%\balena-etcher\logs\` for the exact byte offset reported in the mismatch.

### Decompression stalls on large `.xz` archives

Progress freezes during extraction of a heavily compressed image.
1. Verify free space in the configured temp directory, streaming needs 2x the uncompressed size.
2. Point the temp directory override at an SSD, spinning disks throttle `xz` decompression badly.
3. Lower `--log-level` to `error`, `debug` logging during decompression adds measurable overhead.
4. Retry with the archive re-downloaded, truncated `.xz` files stall silently mid-stream.

### CLI run hangs with no output under Task Scheduler

Scheduled tasks start the helper but no write begins and no log appears.
1. Set the task to run as the interactive user, the helper needs access to the session's drive enumeration.
2. Add `--portable` and confirm the working directory is writable by the task account.
3. Pass `--yes` explicitly, an unanswered confirmation prompt blocks indefinitely in non-interactive contexts.
4. Check Task Scheduler's "Last Run Result" against the exit code table above to classify the failure.

## FAQ

### Can Balenaetcher Pro write to multiple drives in a single operation?

Yes. In the GUI, select several targets from the drive list before confirming; the CLI accepts repeated `--drive` flags and writes to them sequentially. Verification runs per target, so a single mismatch fails that device without aborting the remaining queue unless you pass no override.

### Does verification meaningfully slow down a flash?

It roughly doubles total wall time because every written byte is read back. On USB 3.0 media the overhead is usually acceptable, but for high-volume SD card production the `--check` toggle in `config.json` lets you disable it per machine rather than per run.

### How do I keep the tool from ever touching an internal disk?

Fixed disks are excluded from the GUI target list by default, and `drives.json` under `%PROGRAMDATA%` accepts explicit blocklist entries by drive letter. In scripted environments, pair `--drive` with `--yes` only after validating the target letter against your inventory.

## Notes

Balenaetcher Pro is distributed by Balena. Windows, Raspberry Pi, and all referenced image formats remain trademarks of their respective owners. Behavior and paths may shift between major releases; verify against the changelog for your installed build.