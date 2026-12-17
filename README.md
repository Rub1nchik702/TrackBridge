**Spotify Premium required. Adding tracks to the Spotify queue requires Premium.**

# TrackBridge

**Windows · 1.15.4 · by Rub1nchik**

**English** · [Русский](README.ru.md)

Twitch Channel Points song requests → your Spotify queue. Viewers submit a link; TrackBridge adds a matching Spotify track without interrupting the current song.

**[Download TrackBridge.exe](https://github.com/Rub1nchik702/TrackBridge/releases/latest/download/TrackBridge.exe)** · **[Setup with screenshots](https://github.com/Rub1nchik702/TrackBridge/blob/main/docs/GUIDE.md#setup)** · [Report a problem](https://github.com/Rub1nchik702/TrackBridge/issues/new/choose)

![Overview with request readiness](assets/overview-1.14.0-en.png)

## What's new in 1.15.0

- **Duplicate track protection** in Moderation automatically rejects and refunds tracks that are already playing or queued.
- **One-click track selection** shows up to 5 matching Spotify candidates right inside the Request review card for ambiguous YouTube links.
- **Chat queue announcements** (optional in Settings) notify viewers in Twitch chat when their track is added.
- **Always-on track metadata & artist search** populate track titles and artists even when moderation rules are off, and history search now matches artist names too.
- **Clearer error messages & stability** with human-readable Spotify/Twitch errors, a sidebar review badge, exponential backoff for EventSub reconnects, and automatic cleanup of old update staging folders.

![Setup wizard](assets/wizard-1.14.0-en.png)

See the [latest screenshots](docs/GUIDE.md#screenshots) for history, request review, the demo and Settings.

## Features

- Spotify links and Spotify matching for YouTube / YouTube Music links.
- Refunds for rejected requests, moderation rules and duplicate prevention.
- `!song` / `!nowplaying` for the current track; `!skip` / `!voteskip` for skip voting.
- Quiet notification sound: adjustable volume, your own audio file, or the built-in chime.
- Request checkboxes, bulk history hiding, played-history cleanup, RU/EN UI and updates.
- Moderation in the sidebar, dark scrollbars and short page transitions that follow Windows animation preferences.

## Get started

1. Download `TrackBridge.exe`, save it to a writable folder, and run it.
2. On **Overview**, open **Setup wizard** from the readiness card. Connect Twitch and Spotify, select or create a reward, and check your Spotify player. See the [setup guide](docs/GUIDE.md#setup) for the developer app fields.
3. Return to **Overview** and choose **Start**. Wait for **Receiving requests**.

Requires Windows 10/11, Spotify Premium and a Twitch channel with custom Channel Points rewards. Each broadcaster uses their own developer app Client IDs.

## Sound and history

**Settings → Choose audio…** selects a custom MP3 or another format supported by Windows; up to 50 MB. The first five seconds are converted locally to WAV. **Default sound** restores the built-in chime. The chosen file is copied into `data` and the volume setting applies to it.

Check request rows, then click **Hide selected** to hide them from the list. This does not cancel requests or remove Spotify songs. **Clear played tracks** only clears entries whose playback TrackBridge observed.

## Updates

Settings and account access are stored in `%APPDATA%\TrackBridge` so replacing or moving `TrackBridge.exe` keeps your Twitch/Spotify sign-in across updates (an existing local `data` folder is migrated automatically; place an empty `portable.txt` next to `TrackBridge.exe` for portable mode). Do not share your profile data. Automatic updates verify the publisher signature and SHA-256.


## Source, rights and support

The current [Rust source](rust) builds on Windows with stable Rust and the Windows SDK. Run `cargo build --release --locked --manifest-path rust/Cargo.toml`. The previous C# implementation is in [src](src).

[License](LICENSE.txt): personal use and study are allowed; sale and redistribution of modified code or builds need the author's written permission. The TrackBridge name and logo identify official releases. This is source-available, not OSI open source.

TrackBridge controls your Spotify player and grants no music or broadcasting rights. Users must obtain the necessary permissions and follow service terms.

[Full guide](https://github.com/Rub1nchik702/TrackBridge/blob/main/docs/GUIDE.md) · [Changelog](CHANGELOG.md) · [Project repository](https://github.com/Rub1nchik702/TrackBridge)

Author: **Rub1nchik**. Development assistance: **OpenAI Codex**.
