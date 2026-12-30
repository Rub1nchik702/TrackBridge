**Spotify Premium required. Adding tracks to the Spotify queue requires Premium.**

<p align="center">
  <img src="assets/TrackBridge-icon.png" alt="TrackBridge icon" width="84" height="84" />
</p>

# TrackBridge

**Windows · 1.17.1 · by Rub1nchik** · [GNU GPL 3.0](LICENSE.txt)

**English** · [Русский](README.ru.md)

Twitch Channel Points song requests → your Spotify queue. Viewers submit a link; TrackBridge adds a matching Spotify track without interrupting the current song.

**[Stable Windows release](https://github.com/Rub1nchik702/TrackBridge/releases/latest)** · [Windows builds from main](https://github.com/Rub1nchik702/TrackBridge/actions/workflows/build-windows.yml?query=branch%3Amain) · **[Setup with screenshots](docs/GUIDE.md#setup)** · [Report a problem](https://github.com/Rub1nchik702/TrackBridge/issues/new/choose)

![TrackBridge 1.17.1 Live Desk with Spotify choices for a YouTube request](assets/overview-1.17.1-en.png)

## Choosing a Spotify track for a YouTube request

TrackBridge compares titles, artists, albums and versions across several Spotify searches. If more than one recording matches, choose from up to five suggestions with keys `1`–`5` or paste a Spotify track link.

**Choose once per video.** After Spotify accepts the track, TrackBridge saves the choice locally for your Twitch channel. The next request for that video uses the same track, even from a different viewer or a YouTube Music or short link. Moderation and duplicate protection still apply. If the track becomes unavailable, TrackBridge searches again.

## What's new in 1.17.1

- **Saved choices.** When a viewer requests the same video again, TrackBridge uses your previous pick.
- **Request history.** Mark a track as played manually or select all visible rows. Removing a song from the Spotify queue alone no longer marks it as played.

- **Windows system HTTP proxy support:** Re-reads Windows proxy settings and bypass rules for Spotify, Twitch API, Twitch EventSub, and update checks.
- **Detailed API diagnostics in Event Log:** Logs the failed API request and the service's error message, including Spotify queue failures.
- **GPL-3.0-only license:** Licensed under GNU General Public License v3 only, with updated third-party notices.

## What's new in 1.17.0

- **Manual reward pause:** Pause and reopen the Twitch reward right from **Live** while accepted requests, refunds, and chat commands keep processing. A manual pause stays closed until you reopen it.
- **Optional soft queue limit:** Set a backlog duration limit in **Moderation**. The last track is accepted, then requests pause and reopen automatically once the backlog drops by 5 minutes or half the limit, whichever is smaller (for example, 30 → 25 minutes).
- **Up next & History split:** Separate **Up next** from **History** with estimated wait times, requester details, search, history filters, and bulk hiding.
- **Queue chat commands:** Rate-limited `!queue` and `!position` replies in English and Russian. Times and positions reflect TrackBridge requests and may differ after manual Spotify changes.
- **First-request tracking in Setup wizard:** Follow a first request from Twitch through Spotify and back to Twitch in the Player step. After setup, reopen the wizard from **Settings** or the service status menu.

## What's new in 1.16.0 — Complete Redesign

TrackBridge **1.16.0** is a ground-up interface redesign built on **Tauri v2 + React + TypeScript + Tailwind CSS** on top of the battle-tested Rust backend, crafted specifically for a **second monitor beside OBS Studio and Twitch chat**.

- **Stage Glass Top-Bar UI (zero-scroll layout):** Replaced the legacy `egui` interface and sidebar with a custom frameless dark titlebar (`#0E0D11` / `#16151B` / `#22D36F`), unified top navigation pill (`Live`, `Moderation`, `Settings`, `Setup wizard`), and responsive zero-scroll views (`1280×840` default, scales cleanly down to `1020×700`).
- **4-dot service health indicator with hover popover:** Twitch, Spotify, Reward, and Player readiness live right in the top bar as 4 compact status dots — hover or click to inspect live details, run a quick player check, or jump into the Setup wizard.
- **Spotify album artwork everywhere (0 extra API calls):** Real Spotify album covers in Now Playing (with luminance-capped ambient aura), the live queue, and the inline **5-candidate YouTube → Spotify picker** (`1`–`5` keyboard shortcuts), which auto-collapses when no reviews are pending.
- **Streamer-clean workspace:** Moved the developer Event Log out of the main navigation into **Settings → Open event log** (smoked-glass modal with copy, clear, auto-scroll, and `Esc`), replaced blocking white Windows dialogs with dark in-app confirm modals, and masked the Twitch Device Flow code by default for stream safety.
- **New 4-bar emerald app & tray icon:** Redesigned icon baked into Windows Explorer, Taskbar, System Tray, and the NSIS installer.
- **Compiler & binary verification suite (`tools/check.ps1` + `tools/smoke.py`):** Automated `tsc`, `rustfmt`, `clippy -D warnings`, Rust unit tests, PE32+ / import / icon verification, `--self-test` (60 checks), headless UI layout verification, and release archive integrity checks.

![Service health hover popover](assets/popover-1.17.1-en.png)

| Moderation | Settings & Event Log |
|---|---|
| ![Moderation](assets/moderation-1.17.1-en.png) | ![Settings](assets/settings-1.17.1-en.png) |

![Setup wizard](assets/wizard-1.17.1-en.png)

See the [full guide & screenshots](docs/GUIDE.md#screenshots) for step-by-step setup, the Event Log modal, and demo mode.

## Features

- Spotify links (including `intl-*` locale links) and Spotify matching for YouTube / YouTube Music / Shorts / `/live/` links.
- The Spotify picker remembers successful manual choices across restarts and history cleanup.
- Automatic points refunds for rejected requests, Moderation rules, per-viewer quotas, manual reward pause, optional soft queue duration limit, and duplicate track protection (by URI and normalized title + artist).
- Use **Mark as played** to move a removed request to **History**. **Select all** selects only the visible rows after filtering.
- `!song` / `!nowplaying` for the current track; `!skip` / `!voteskip` for chat skip voting; `!queue` and `!position` for rate-limited backlog and wait estimates; optional Twitch chat queue announcements.
- Custom notification sound: adjustable volume, local MP3/audio import (first 5 seconds converted to WAV), or built-in chime.
- Bilingual **RU / EN** UI & tray menu, offline Demo mode, system tray minimizing, and Windows reduced-motion support.

## Get started

1. **Install.** Choose the `-setup.exe` file from the [stable release](https://github.com/Rub1nchik702/TrackBridge/releases/latest), run it and open TrackBridge from the Start menu. For portable use, extract the entire `-win.zip` archive into a writable folder and open `TrackBridge.exe`.
2. **Connect.** In **Setup wizard**, enter your Twitch Client ID and connect your channel. Enter your Spotify Client ID, copy the Redirect URI from the wizard into your app settings in Spotify Developer Dashboard, and connect Spotify. Select a Channel Points reward with text input, play a track in Spotify on your PC, and check the player.
3. **Try a request.** On **Live**, choose **Start** and wait for **On Air**. Redeem the selected reward with a Spotify link and confirm that the track appears in the queue.

Read the [installation and setup guide](docs/GUIDE.md#install--run) for screenshots and detailed steps.

Requires Windows 10/11 (WebView2), Spotify Premium, and a Twitch channel with custom Channel Points rewards. Each broadcaster uses their own developer app Client IDs.

## Profile, portable mode & updates

Settings, encrypted OAuth sessions (Windows DPAPI), moderation rules, custom sound, and history are stored in `%APPDATA%\TrackBridge` so updating preserves your setup automatically. Place an empty `portable.txt` next to `TrackBridge.exe` to store profile data locally in `data/`. Do not share your profile data.

## Source, tests, rights & support

Built with **Tauri v2**, **Rust**, **React 18.3.1**, **TypeScript**, and **Tailwind CSS** (see [DESIGN.md](DESIGN.md) for the design system).

```powershell
npm ci
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

TrackBridge is free software under the [GNU GPL 3.0](LICENSE.txt), version 3 only (`GPL-3.0-only`). Copyright © 2026 Rub1nchik. See the [TrackBridge trademark notice](TRADEMARKS.md).

TrackBridge controls your Spotify player and grants no music or broadcasting rights. Users must obtain the necessary permissions and follow service terms.

[Full guide](docs/GUIDE.md) · [Changelog](CHANGELOG.md) · [Design system](DESIGN.md) · [Project repository](https://github.com/Rub1nchik702/TrackBridge)

Author: **Rub1nchik**.
