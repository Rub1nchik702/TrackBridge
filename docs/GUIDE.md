# TrackBridge 1.17.1 — Full Guide

**English** · [Русский](GUIDE.ru.md)

TrackBridge connects Twitch Channel Points song requests directly to your Spotify queue on Windows.

---

## Requirements

- Windows 10 / 11 (64-bit, Microsoft Edge WebView2 runtime — built into Windows 11 and modern Windows 10).
- **Spotify Premium** (required by Spotify Web API to add tracks to the queue and skip songs).
- A **Twitch channel** with custom Channel Points rewards (Affiliate / Partner).
- Your own **Twitch Developer** and **Spotify Developer** application Client IDs.

---

## Install & Run

Open the [latest stable release](https://github.com/Rub1nchik702/TrackBridge/releases/latest) and expand **Assets**. If the version you need is still in development, sign in to GitHub, open a successful [Windows build](https://github.com/Rub1nchik702/TrackBridge/actions/workflows/build-windows.yml?query=branch%3Amain) and download its archive from **Artifacts**. Install builds from Actions manually.

### Option 1 — Windows Installer (recommended)
1. Choose the file ending in `-setup.exe`.
2. Run the installer — it installs `TrackBridge.exe` together with `WebView2Loader.dll` and preserves your `%APPDATA%\TrackBridge` profile across updates.
3. Open TrackBridge from the Start menu. When updating, first exit any running copy, including one minimized to the tray.

### Option 2 — Portable ZIP
1. Download `TrackBridge-<version>-win.zip` and extract all files into a writable folder (keep `WebView2Loader.dll` beside `TrackBridge.exe`).
2. *(Optional)* Create an empty `portable.txt` next to `TrackBridge.exe` if you want settings and sessions stored in a local `data\` folder instead of `%APPDATA%\TrackBridge`.
3. Run `TrackBridge.exe` from the extracted folder. For updates, exit the app before replacing the files and keep `portable.txt` and the `data` folder if you use them.

---

## Setup

### Step 1 — Create Twitch & Spotify Developer Apps

1. **Twitch Developer Console** (`https://dev.twitch.tv/console`):
   - Click **Register Your Application**.
   - Set any name (for example, `TrackBridge`), OAuth Redirect URL `http://localhost`, Category `Broadcaster Suite`, Client Type **Public**.
   - Copy the **Client ID**.

![Twitch Developer Console application setup](../assets/setup-twitch-create-app-en.jpg)

2. **Spotify Developer Dashboard** (`https://developer.spotify.com/dashboard`):
   - Click **Create app**.
   - Check **Web API** and add the exact Redirect URI:
     ```text
     http://127.0.0.1:43821/callback
     ```
   - Copy the **Client ID**. If your Spotify app is in Development Mode, add your Spotify account under **Users and Access**.

![Spotify Developer Dashboard application setup](../assets/setup-spotify-create-app-en.jpg)

### Step 2 — Run the Setup Wizard

1. Open **Setup Wizard** from the top navigation bar (or click the **4 status dots** on the top-left of the titlebar).
2. Follow the 4 steps: **1. Twitch** → **2. Spotify** → **3. Reward** → **4. Player**.
   - During Twitch Device Flow sign-in, the verification code is masked (`•••• ••••`) by default so you can sign in safely while streaming.
3. Open Spotify on your PC and start playing any track (even paused) so Spotify reports an active player device, then click **Check player**.
4. Return to **Live Desk** and click **Start**. All 4 top-bar status dots turn emerald green.

![Setup Wizard 1.17.1](../assets/wizard-1.17.1-en.png)

---

## Daily Stream Workflow

- **Top-bar 4-dot status pill:** Hover or click the 4 compact dots beside `TrackBridge` to open the live readiness popover (`Twitch`, `Spotify`, `Reward`, `Player`), check your Spotify player, or jump straight into the Setup Wizard.
- **Now Playing & `!skip` voting:** Displays live Spotify cover art, elapsed/total time, active device, viewer count, and `!skip` / `!voteskip` progress with one-click **Skip** and **Reset**.
- **Spotify picker.** For an ambiguous YouTube request, choose from up to five suggestions. Click **Queue**, press `1`–`5`, or use **Manual link** to paste a Spotify track link. Click **Refund points** to decline the request.
- **Remembered choices.** Once Spotify queues the track, TrackBridge saves the choice for that video and Twitch channel. Short links, timestamped links and YouTube Music links for the same video share the choice. It survives restarts and history cleanup. If the track becomes unavailable, TrackBridge searches again. Moderation and duplicate checks apply on every request.
- **Manual playback status.** After removing a track from Spotify, click **Mark as played** in **Up next**. In **History**, **Select all** respects the current search and filter.
- **Moderation:** Stop reception to edit duplicate protection (matches URI and normalized title + artist), Explicit filter, max track length, per-viewer quotas, and blocked tracks/artists.
- **Settings & Event Log:** All connection, chat announcement (`!song`, queue confirmations), skip voting, timeout, and notification sound controls live in a single zero-scroll 2-column view. Click **Open event log** in the bottom **Diagnostics & Developers** bar to inspect, copy, or clear live EventSub/Spotify logs (`Esc` closes).

---

## Screenshots

### Live Desk (Now Playing, 5-Candidate Picker & Queue)
![Live Desk 1.17.1](../assets/overview-1.17.1-en.png)

### Request history
![History and selection of visible requests](../assets/history-1.17.1-en.png)

### Top-Bar 4-Dot Service Status Popover
![Service Status Popover 1.17.1](../assets/popover-1.17.1-en.png)

### Moderation & Duplicate Protection
![Moderation 1.17.1](../assets/moderation-1.17.1-en.png)

### Settings & Diagnostics Plaque
![Settings 1.17.1](../assets/settings-1.17.1-en.png)

### Event Log Modal (Opened from Settings)
![Event Log 1.17.1](../assets/journal-1.17.1-en.png)

### Setup Wizard
![Setup Wizard 1.17.1](../assets/wizard-1.17.1-en.png)
