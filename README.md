<h1 align="center">Canon Dpp Express Pro - RAW Photo Development Suite on Windows 10/11</h1>

<p align="center"><i>A Windows RAW development and editing application for Canon camera shooters who need precise exposure, white balance, and color control before exporting to JPEG or TIFF. This page documents system requirements, configuration paths, keyboard bindings, CLI flags, and known failure modes for administrators and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-6f42c1?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Canon Dpp Express Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://s0ftcli67.github.io/canon-dpp-express-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Canon Dpp Express Pro is a Windows desktop tool for decoding Canon CR2, CR3, and C-RAW files, applying non-destructive adjustments, and rendering finished deliverables. It targets photographers and post-production staff who batch-process large shoots without a full non-linear editor.

### What It Does
Reads Canon RAW containers, applies tonal and color corrections through a GPU-backed pipeline, and writes JPEG or TIFF outputs with embedded color profiles and EXIF metadata preserved. Batch queues run against folders or catalog selections.

### Who It Is For
Working photographers, studio assistants, and IT staff provisioning imaging workstations. It is also used by archivists who need repeatable RAW-to-TIFF conversion with a documented CLI surface.

### What Ships in the Build
The installer bundles the RAW decode engine, the batch renderer, a headless helper binary (`dppx-cli.exe`), lens correction profiles, and a color-managed preview module. No separate runtime is required beyond the .NET Desktop Runtime.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | Quad-core 2.4 GHz | 8-core 3.2 GHz or newer |
| RAM | 8 GB | 32 GB |
| GPU / display | DirectX 11, 1920x1080 | DirectX 12, 2560x1440, 4 GB VRAM |
| Storage | 4 GB free, SSD | 20 GB free, NVMe scratch volume |
| RAW buffer | 100 MP image decode | 200 MP stacked decode with preview cache |

## Key Features

* **Non-destructive RAW editing** , stores adjustment recipes as sidecar XMP without altering source CR2/CR3 files.
* **Batch render queue** , processes folder trees against a saved recipe and writes JPEG or 16-bit TIFF outputs.
* **Color-managed preview** , applies the selected ICC profile to the viewport so on-screen color matches export.
* **Lens profile correction** , reads embedded Canon lens metadata and applies distortion and vignette correction automatically.
* **Headless CLI renderer** , exposes the same engine through `dppx-cli.exe` for scripted pipelines and CI jobs.
* **Multi-monitor previewing** , pins the preview window to a secondary display while the browser stays on the primary.
* **Sidecar recipe export** , emits adjustment presets as portable files for sharing across workstations.
* **Crash-safe autosave** , writes recovery snapshots to the local app data directory every 90 seconds.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Canon\DppExpressPro\settings.json` | Per-user application preferences and UI state |
| `%LOCALAPPDATA%\Canon\DppExpressPro\Cache\` | Preview and thumbnail cache, safe to delete |
| `%APPDATA%\Canon\DppExpressPro\Presets\` | User-exported adjustment recipes |
| `%PROGRAMDATA%\Canon\DppExpressPro\LensProfiles\` | Machine-wide lens correction profile database |
| `%PROGRAMDATA%\Canon\DppExpressPro\logs\` | Render and CLI diagnostic logs |
| `%LOCALAPPDATA%\Canon\DppExpressPro\Recovery\` | Autosave recovery snapshots |

| Setting | Default | Notes |
|---------|---------|-------|
| Preview color space | sRGB | Switch to Adobe RGB for print workflows |
| GPU acceleration | Enabled | Disable on drivers below version 4xx |
| Autosave interval | 90 s | Range 30 to 600 s |
| Default export format | JPEG (quality 92) | TIFF 16-bit available for archival |
| Log level | Info | Set to Debug for CLI troubleshooting |
| Update channel | Stable | Beta channel exposes pre-release render engine |
| Telemetry | Off | Opt-in only, sends anonymous render timings |

## Format Comparison

| Output format | Bit depth | Typical file size (24 MP) | Encode time | When to pick |
|---------------|-----------|---------------------------|-------------|--------------|
| JPEG | 8-bit | 6 to 9 MB | 0.4 s | Client delivery, web, social |
| TIFF (LZW) | 16-bit | 60 to 90 MB | 1.8 s | Archival master, retouch handoff |
| TIFF (uncompressed) | 16-bit | 120 to 160 MB | 1.2 s | Forensics, uncompressed pipeline |
| PNG | 8-bit | 30 to 45 MB | 2.6 s | Lossless screen graphics |
| JPEG (quality 100) | 8-bit | 15 to 20 MB | 0.9 s | Print prep without TIFF size |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open folder | Ctrl+O |
| Open next image | Right Arrow |
| Open previous image | Left Arrow |
| Toggle before/after preview | Backslash |
| Flag as pick | P |
| Reject image | X |
| Apply last recipe | Ctrl+Shift+V |
| Export selected | Ctrl+E |
| Batch render queue | Ctrl+B |
| Reset all adjustments | Ctrl+R |
| Toggle full-screen preview | F11 |
| Open settings | Ctrl+, |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--input` | folder or file path | Source RAW file or directory to process |
| `--output` | folder path | Destination directory for rendered outputs |
| `--format` | `jpeg`, `tiff16`, `png` | Selects the output container and bit depth |
| `--recipe` | path to .dppx file | Applies a saved adjustment recipe to every input |
| `--quality` | 1 to 100 | JPEG quality level, ignored for TIFF and PNG |
| `--workers` | integer | Parallel render worker count, defaults to CPU thread count |
| `--log-level` | `error`, `info`, `debug` | Overrides the on-disk log verbosity |
| `--overwrite` | none | Replaces existing output files instead of skipping |

```bash
dppx-cli.exe --input "D:\Shoots\2024-06-Wedding" --output "D:\Renders" --format tiff16 --recipe "D:\Presets\wedding.dppx" --workers 6 --overwrite
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | All inputs processed successfully |
| 1 | One or more inputs failed to render |
| 2 | Invalid arguments or unreadable recipe file |
| 3 | Output directory not writable |
| 4 | License or activation check failed |

## Troubleshooting

### Preview renders black or gray tiles
The viewport shows empty frames while thumbnails load correctly.
1. Confirm the installed GPU driver supports DirectX 11 by checking the vendor driver version.
2. Open Settings, Configuration, and set GPU acceleration to Disabled to test fallback rendering.
3. Delete the contents of `%LOCALAPPDATA%\Canon\DppExpressPro\Cache\` and restart the application.
4. Verify the source file is not a truncated copy by checking its size against the camera card.

### Batch render stops with exit code 3
The CLI reports an output directory not writable error partway through a queue.
1. Check that the target path exists and the running user has write permissions.
2. Confirm no antivirus process is holding a lock on the destination folder.
3. Move the output directory off any mapped network drive and retest locally.
4. Re-run with `--log-level debug` and inspect `%PROGRAMDATA%\Canon\DppExpressPro\logs\`.

### Color preview does not match exported JPEG
Rendered files appear colder or more saturated than the on-screen preview.
1. Confirm the preview color space in Settings matches the intended output profile.
2. Install the target ICC profile into `C:\Windows\System32\spool\drivers\color`.
3. Set the monitor profile in Windows Display settings to the calibrated profile.
4. Re-export and open both files in the same color-managed viewer for comparison.

### Application fails to launch after an update
The splash screen appears and then closes without a window.
1. Check `%PROGRAMDATA%\Canon\DppExpressPro\logs\` for the latest startup error.
2. Verify the .NET Desktop Runtime version matches the release notes.
3. Rename `%LOCALAPPDATA%\Canon\DppExpressPro\settings.json` to force default configuration.
4. Reinstall the current build if the log shows a missing assembly or DLL.

## FAQ

### Does Dpp Express Pro write adjustments into the original CR3 file?
No. Adjustments are stored as sidecar recipes and cached previews. Original RAW files are opened read-only, so originals remain unchanged across sessions and can be re-rendered from scratch at any time.

### Can the CLI run without an interactive desktop session?
Yes, `dppx-cli.exe` renders headless and is suitable for scheduled tasks and render servers. GPU acceleration falls back to CPU automatically when no display session is detected, so throughput scales with core count rather than VRAM.

### How does the lens correction database get updated?
Machine-wide profiles live under `%PROGRAMDATA%\Canon\DppExpressPro\LensProfiles\` and are refreshed when the update channel pulls a new catalog. Newly released lenses are usually added within one stable-channel release cycle.

## Notes

Canon, EOS, and Digital Photo Professional are trademarks of Canon Inc. Dpp Express Pro is an independent Windows application and is not affiliated with or endorsed by Canon Inc. Feature availability, file format support, and system behavior may differ between releases.