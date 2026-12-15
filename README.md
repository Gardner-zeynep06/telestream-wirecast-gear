<h1 align="center">Telestream Wirecast Gear - Live Production Appliance Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-06b6d4?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Telestream Wirecast Gear - live streaming appliance, multi-camera production, broadcast encoding, Windows 10/11</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Telestream Wirecast Gear on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Windows Install Guide</h2>

<p align="center">
  <a href="https://gardner-zeynep06.github.io/telestream-wirecast-gear/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added support for four simultaneous NDI inputs in the Inputs panel with per-source latency compensation.
* Fixed an audio drift issue that appeared when mixing embedded SDI audio with USB microphones over sessions longer than three hours.
* Improved hardware encoder initialization on NVIDIA and AMD GPUs, cutting time to first frame by roughly 1.5 seconds.
* Removed the legacy XSplit source import path from the Sources menu; existing sessions referencing it are flagged at load.
* Updated the bundled H.264 and HEVC encoders and refreshed the RTMPS output certificate store.
​
## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Quad NDI inputs, audio drift fix, faster encoder init |
| 2026.1 | 2026-01-14 | RTMPS cert refresh, HEVC quality presets, UI contrast pass |
| 15.4.1 | 2025-11-20 | Multiview layout fix, SDI frame sync patch, log rotation |
| 15.4 | 2025-10-08 | 8K downscale path, new encoder bundle, preset import |
| 15.3.2 | 2025-08-26 | Crash fix on session restore, serial device reconnect |

## Core features
​
* Captures SDI, HDMI, NDI, and IP camera sources into a single switched program output.
* Encodes to RTMP, RTMPS, SRT, and MPEG-TS targets from one production session.
* Switches between inputs with transitions, layering, and per-source chroma key.
* Records program and isolated ISO feeds to local storage while streaming.
* Provides a configurable multiview for monitoring inputs, preview, and program.
* Replays captured segments through the instant replay buffer with slow motion marks.
* Outputs graphics and titles from overlays, text sources, and scoreboard templates.
* Automates stream start, record, and scene switches through the show scheduler.

## Migration from previous versions

Version 15.4 changed the session file format to store per-layer color correction instead of global correction, and settings now live under `%PROGRAMDATA%\Telestream\WirecastGear\Profiles` rather than the older per-user path. The XSplit source import path was removed in 2026.2, and any session still referencing an imported XSplit source will show it as offline until reassigned.

Before upgrading, open **File > Export Session Preset** in your current install to save a backup, and copy your profiles folder to a separate drive. Run the 2026.2 installer, let it complete its configuration migration, then re-import the exported preset through **File > Import Session Preset** and verify your encoder targets in **Output > Output Settings**.

## FAQ

### Can Wirecast Gear run a multi-day show without restarting?

Sessions can run continuously for extended events. Log rotation was adjusted in 15.4.1 and recording segments roll automatically, so you do not need to restart the application between days.

### How does the appliance handle simultaneous recording and streaming?

The bundled hardware encoder handles the program output while the recorder writes to local storage. Isolated ISO feeds record as separate files, and throughput depends on the number of concurrent feeds you enable.

### Does the software license move between Gear hardware units?

A license is bound to the appliance it was activated on. Transferring requires deactivation through the license manager on the original unit before activation on another Gear chassis.

### Where do crash logs and diagnostic bundles go?

The application writes logs to the `Logs` subfolder of its profiles directory. The Help > Collect Diagnostics option builds a zip bundle there for support review.

## Notes

Telestream and Wirecast are trademarks of Telestream, LLC. Windows is a trademark of Microsoft Corporation. Wirecast Gear appliance software is distributed by Telestream; availability, licensing, and hardware pairing are governed by Telestream's terms.

<!-- m:93197793e3 -->
