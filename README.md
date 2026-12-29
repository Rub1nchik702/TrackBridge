**Spotify Premium required. Adding tracks to the Spotify queue requires Premium.**

<p align="center">
  <img src="assets/TrackBridge-icon.png" alt="TrackBridge icon" width="84" height="84" />
</p>

# TrackBridge

**Windows · 1.16.0 · by Rub1nchik**

**English** · [Русский](README.ru.md)

Twitch Channel Points song requests → your Spotify queue. Viewers submit a link; TrackBridge adds a matching Spotify track without interrupting the current song.

**[Download Installer (1.16.0)](https://github.com/Rub1nchik702/TrackBridge/releases/latest/download/TrackBridge-1.16.0-setup.exe)** · **[Download Portable ZIP](https://github.com/Rub1nchik702/TrackBridge/releases/latest/download/TrackBridge-1.16.0-win.zip)** · **[Setup with screenshots](docs/GUIDE.md#setup)** · [Report a problem](https://github.com/Rub1nchik702/TrackBridge/issues/new/choose)

![TrackBridge 1.16.0 Live Desk with inline 5-candidate Spotify picker](assets/overview-1.16.0-en.png)

## What's new in 1.16.0 — Complete Redesign

TrackBridge **1.16.0** is a ground-up interface redesign built on **Tauri v2 + React + TypeScript + Tailwind CSS** on top of the battle-tested Rust backend, crafted specifically for a **second monitor beside OBS Studio and Twitch chat**.

- **Stage Glass Top-Bar UI (zero-scroll layout):** Replaced the legacy `egui` interface and sidebar with a custom frameless dark titlebar (`#0E0D11` / `#16151B` / `#22D36F`), unified top navigation pill (`Live`, `Moderation`, `Settings`, `Setup wizard`), and responsive zero-scroll views (`1280×840` default, scales cleanly down to `1020×700`).
- **4-dot service health indicator with hover popover:** Twitch, Spotify, Reward, and Player readiness live right in the top bar as 4 compact status dots — hover or click to inspect live details, run a quick player check, or jump into the Setup wizard.
- **Spotify album artwork everywhere (0 extra API calls):** Real Spotify album covers in Now Playing (with luminance-capped ambient aura), the live queue, and the inline **5-candidate YouTube → Spotify picker** (`1`–`5` keyboard shortcuts), which auto-collapses when no reviews are pending.
- **Streamer-clean workspace:** Moved the developer Event Log out of the main navigation into **Settings → Open event log** (smoked-glass modal with copy, clear, auto-scroll, and `Esc`), replaced blocking white Windows dialogs with dark in-app confirm modals, and masked the Twitch Device Flow code by default for stream safety.
- **New 4-bar emerald app & tray icon:** Redesigned icon baked into Windows Explorer, Taskbar, System Tray, and the NSIS installer.
- **Compiler & binary verification suite (`tools/check.ps1` + `tools/smoke.py`):** Automated `tsc`, `rustfmt`, `clippy -D warnings`, Rust unit tests, PE32+ / import / icon verification, `--self-test` (60 checks), headless UI layout verification, and release archive integrity checks.

![Service health hover popover](assets/popover-1.16.0-en.png)

| Moderation | Settings & Event Log |
|---|---|
| ![Moderation](assets/moderation-1.16.0-en.png) | ![Settings](assets/settings-1.16.0-en.png) |

![Setup wizard](assets/wizard-1.16.0-en.png)

See the [full guide & screenshots](docs/GUIDE.md#screenshots) for step-by-step setup, the Event Log modal, and demo mode.

## Features

- Spotify links (including `intl-*` locale links) and Spotify matching for YouTube / YouTube Music / Shorts / `/live/` links.
- Inline 1-click 5-candidate Spotify disambiguation with album art, live auto-refund countdown, and `1`–`5` keyboard shortcuts.
- Automatic points refunds for rejected requests, Moderation rules, per-viewer quotas, and duplicate track protection (by URI and normalized title + artist).
- `!song` / `!nowplaying` for the current track; `!skip` / `!voteskip` for chat skip voting; optional Twitch chat queue announcements.
- Custom notification sound: adjustable volume, local MP3/audio import (first 5 seconds converted to WAV), or built-in chime.
- Bilingual **RU / EN** UI & tray menu, offline Demo mode, system tray minimizing, and Windows reduced-motion support.

## Get started

1. Download and run **[TrackBridge-1.16.0-setup.exe](https://github.com/Rub1nchik702/TrackBridge/releases/latest/download/TrackBridge-1.16.0-setup.exe)** (or extract **[TrackBridge-1.16.0-win.zip](https://github.com/Rub1nchik702/TrackBridge/releases/latest/download/TrackBridge-1.16.0-win.zip)** keeping `WebView2Loader.dll` next to `TrackBridge.exe`).
2. Open **Setup wizard** in the top navigation bar (or click the 4 status dots on the left). Connect Twitch and Spotify, select or create a Channel Points reward, and check your Spotify player. See the [setup guide](docs/GUIDE.md#setup) for Developer Console fields.
3. Return to **Live** and click **Start**. Wait for the green **On Air** indicator.

Requires Windows 10/11 (WebView2), Spotify Premium, and a Twitch channel with custom Channel Points rewards. Each broadcaster uses their own developer app Client IDs.

## Profile, portable mode & updates

Settings, encrypted OAuth sessions (Windows DPAPI), moderation rules, custom sound, and history are stored in `%APPDATA%\TrackBridge` so updating preserves your setup automatically. Place an empty `portable.txt` next to `TrackBridge.exe` to store profile data locally in `data/`. Do not share your profile data.

## Source, tests, rights & support

Built with **Tauri v2**, **Rust**, **React 19**, **TypeScript**, and **Tailwind CSS** (see [DESIGN.md](DESIGN.md) for the design system).

```powershell
npm install
powershell -ExecutionPolicy Bypass -File .\tools\check.ps1
npm run tauri -- build
python .\tools\smoke.py --release-dir .\dist-release
```

[License](LICENSE.txt): personal use and study are allowed; sale and redistribution of modified code or builds need the author's written permission. The TrackBridge name and logo identify official releases. This is source-available, not OSI open source.

TrackBridge controls your Spotify player and grants no music or broadcasting rights. Users must obtain the necessary permissions and follow service terms.

[Full guide](docs/GUIDE.md) · [Changelog](CHANGELOG.md) · [Design system](DESIGN.md) · [Project repository](https://github.com/Rub1nchik702/TrackBridge)

Author: **Rub1nchik**.
