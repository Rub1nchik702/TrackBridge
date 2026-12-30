# Changelog

## 1.17.1

- Remember successful manual YouTube matches per Twitch channel and reuse them after restarts, subject to availability, moderation and duplicate checks.
- Rank Spotify results across multiple queries, distinguish recordings and support alternate titles for the NieR soundtrack.
- Match playback by Spotify URI first, allow manual completion of requests, and select all visible history rows.
- Preserve votes and request status when seeking within a track. Check the original Spotify URI when detecting duplicates.
- Reduce copying of search results and profile data during playback.
- Keep chat positions aligned with the visible queue and enforce the queue limit when saved history reaches 500 completed requests.
- Stop accepting requests if a background player poll cannot save the profile.
- Link to the GNU GPL 3.0 license from Settings.
- Show the failed API request and the service's response in the event log, including Spotify queue errors.
- Use the Windows system HTTP proxy and bypass list for API requests and Twitch EventSub.
- License TrackBridge under the GNU General Public License, version 3 only (GPL-3.0-only), and include updated third-party notices.

## 1.17.0

- Pause and reopen the Twitch reward from Live while accepted requests, refunds and chat continue processing. A manual pause stays closed until reopened.
- Set an optional soft queue limit in Moderation. The last track is accepted, then requests pause and reopen after the backlog falls by five minutes or half the limit, whichever is smaller.
- Separate Up next from History, with estimated wait times, requester details, search, history filters and bulk hiding.
- Add rate-limited `!queue` and `!position` replies in English and Russian. Times and positions reflect TrackBridge requests and may differ after manual Spotify changes.
- Follow a first request from Twitch through Spotify and back to Twitch in the setup wizard. Find the wizard in Settings or the service status menu after setup.

## 1.16.1

- Save slider changes across tab switches, window close, and update restarts.
- Keep playback progress and queue estimates in sync after switching tabs.
- Improve setup and clipboard feedback, show selected demo track details, and make settings scroll at smaller window sizes.

## 1.16.0

- **Complete UI redesign (Stage Glass Top-Bar) on Tauri v2 + React 18 + TypeScript + Tailwind CSS**, keeping the battle-tested Rust backend intact.
- **Frameless top navigation without a sidebar:** Unified 4-tab top pill (`Live`, `Moderation`, `Settings`, `Setup wizard`), zero-scroll balanced desktop layout (`1280×840`, scaling cleanly to `1020×700`), and `RU / EN` quick switcher.
- **4-dot service status pill with hover popover:** Compact Twitch / Spotify / Reward / Player indicators directly in the titlebar with an on-hover / click smoked-glass status popover and quick player check.
- **Zero-API-cost Spotify album artwork:** Persists `album.images`, `album.name`, `duration_ms`, and `explicit` from existing Spotify responses so Now Playing (with luminance-capped cover aura), the live queue, and the inline **5-candidate YouTube → Spotify picker** (`1`–`5` shortcuts) show real album covers.
- **Auto-collapsing review strip & cleaner streamer workflow:** Pending reviews appear inline on the Live screen and collapse cleanly when empty; the Event Log is tucked into **Settings → Open event log**; blocking white OS confirmation dialogs are replaced with dark in-app confirm modals; Twitch Device Flow codes stay masked by default.
- **New 4-bar Broadcast Emerald app & system tray icon**, packaged across Windows Explorer, Taskbar, System Tray, and the NSIS installer (`TrackBridge-1.16.0-setup.exe`).
- **Updater & stability fixes:** `update::launch()` copies `WebView2Loader.dll` alongside `UpdateRunner.exe` (preventing `0xC0000135`), portable ZIP updater supports `WebView2Loader.dll` and larger Tauri binaries, dedicated titlebar drag regions prevent button click interception, and `tools/check.ps1` + `tools/smoke.py` enforce full compiler, PE32+, UI, and archive verification.

## 1.15.4

- Store settings and OAuth sessions in `%APPDATA%\TrackBridge` by default so updating or moving `TrackBridge.exe` preserves Twitch/Spotify authorization across versions (automatically migrates existing local `data/settings.bin` on first launch; add an empty `portable.txt` next to `TrackBridge.exe` to force portable `data/` mode).

## 1.15.3

- Refresh current Spotify playback before processing pending orders on startup, and match duplicate tracks by normalized title + artist in addition to URI (catches album vs. single releases of the same song).

## 1.15.2

- Fixed false "Needs review" (`invalid number at line 1 column 2`) errors when Spotify returns `200 OK` with a non-JSON body on `POST me/player/queue` or `POST me/player/next`.

## 1.15.1

- Fixed `HTTP 411 Length Required` errors from Spotify on empty-body `POST` requests (`me/player/queue` and `me/player/next`) by always sending `Content-Length: 0`.

## 1.15.0

- Added configurable duplicate track protection in Moderation to block and refund tracks that are already playing or waiting in the active queue.
- Added one-click Spotify candidate selection directly inside the Request review card for unresolved YouTube links (also available in Demo mode).
- Added optional Twitch chat announcements when a viewer's track is added to the Spotify queue.
- Always fetch track titles and artists for request history and include artist names in history search.
- Added human-readable RU/EN messages for Spotify/Twitch API errors (no active device, Premium required, restricted device, expired session).
- Added a pending-review counter badge in the sidebar, an unsaved-changes indicator in Moderation, and debounced slider saving in Settings.
- Hardened Twitch EventSub reconnect with exponential backoff and regional reconnect host support, added `.updates` cleanup on startup, cached regexes, and split the UI into modular submodules with CI `rustfmt` and `clippy` checks.

## 1.14.0

- Added a four-step setup wizard and a readiness card for Twitch, Spotify, the Channel Points reward and the player.
- Added a request review card with the original link, reason, refund countdown and actions for manual track selection or a refund.
- Added viewer and track search and a status filter to request history.
- Added an offline demo for a successful request, points refund and manual track selection.
- Added connection instructions and a configurable per-viewer request limit.

## 1.13.1

- Windows release built from the Rust implementation in `rust/`.
- Keep confirmed refunds final when chat delivery fails and the 500-order history rolls over.
- Configurable timeout for track selection. Uncertain Spotify submissions stay under manual review.

## 1.11.0 — 7 November 2026

- Moved moderation into its own sidebar section with separate track and artist columns.
- Applied dark scrollbars to the queue, log and moderation lists.
- Added short page transitions that respect the Windows animation preference.
- Fixed checkbox background rendering that could show overlapping text.
- Aligned voting and sound settings into dedicated rows.
- Unified dark dropdowns and chevron buttons for numeric settings.

## 1.10.0 — 7 November 2026

- Custom notification import from MP3 and other Windows-supported audio formats, with local conversion of the first five seconds to WAV, a built-in fallback and a reset button.
- Refined rounded cards, request-rule columns, modern checkboxes and aligned version details.
- Made the Spotify Premium requirement prominent and linked the About page to the project repository.
- New installations use Russian on Russian-language Windows and English otherwise; saved language choices are preserved.
- Added persistent request-row checkboxes and manual bulk hiding without changing Spotify or Twitch processing.

- Added a quiet two-note notification after a viewer's track is successfully added to Spotify.
- Added sound enable/disable, volume adjustment and a preview button in Settings. Preferences are saved.

## 1.9.0.2 — 6 November 2026

- Embedded the application icon for the main window, Windows taskbar and system tray.
- Added filled Spotify and Twitch developer app forms to the illustrated setup guide.

## 1.9.0.1 — 6 November 2026

- Published as a regular stable release.
- Added illustrated step-by-step setup instructions in English and Russian.

- Included an English translation of the source code and application license. Existing terms and restrictions remain unchanged.

## 1.9.0-beta.1 — 6 ноября 2026

- Исправлена отдельная страница очереди и добавлено пустое состояние.
- Ручная очистка сыгранных заказов и настройка их автоматического скрытия.
- Основная документация на английском, русский вариант в README.ru.md.
- Поддержаны четырёхкомпонентные номера версий для будущих правок интерфейса.


## 1.8.9-beta.1 — 6 ноября 2026

- Журнал событий вынесен на отдельный экран с переносом строк, автопрокруткой, копированием и очисткой.
- Сообщения журнала добавляются пакетами; чтение истории не прерывается автопрокруткой при её отключении.
- Выровнены кнопки, поля настроек и размеры карточек.
- Убраны чёрные края кнопок на прозрачных контейнерах.


## 1.8.8-beta.1 — 6 ноября 2026

- Раздел «О программе» с текущей версией, автором и упоминанием помощи OpenAI Codex.
- Ссылка на добровольную поддержку автора через DonateX.


## 1.8.7-beta.1 — 6 ноября 2026

- Официальная сборка без обфускации из опубликованных исходников.
- Лицензия с доступными исходниками и условия использования названия и логотипа.
- Подписанный пакет для автоматического обновления с предыдущих версий.


## Доступные исходники

- Исходники опубликованы для изучения и личного использования по ограничительной лицензии.
- Сборка Windows без обфускации через GitHub Actions.
- Уточнены условия использования названия и логотипа.


## 1.8.6-beta.1 — 6 ноября 2026

- Новый тёмный интерфейс с боковым меню, карточками плеера и голосования.
- Обложки Spotify и прогресс текущего трека.
- Подключения и параметры перенесены на отдельный экран настроек.
- Новый логотип и иконка окна, панели задач и трея.


## 1.8.5-beta.1 — 6 ноября 2026

- Панель текущего трека, зрителей и прогресса голосования.
- Ручной пропуск, сброс голосов и отключение голосования.
- Настраиваемый лимит длительности заказа.
- Модерация: запрещённые треки и исполнители, фильтр Explicit с возвратом баллов.


## 1.8.4-beta.1 — 6 ноября 2026

- Автоматический порог голосования: 50% зрителей с округлением вверх.
- Ручной порог для аудитории меньше 100 зрителей; настройки сохраняются.
- Команды `!skip` и `!nowplaying` как синонимы `!voteskip` и `!song`.
- Порог фиксируется при первом голосе до конца трека.


## 1.8.3-beta.1 — 6 ноября 2026

- Команда `!song` сообщает текущий трек и ссылку Spotify.
- `!voteskip`: пять разных зрителей могут пропустить трек; повторные голоса игнорируются, после смены трека счётчик сбрасывается.
- Для команд чата требуется повторное подключение Twitch с разрешением чтения сообщений.

## 1.8.2-beta.1 — 6 ноября 2026

- Ограничены активная очередь, история и журнал дедупликации.
- Добавлены лимит заказов на зрителя, отложенные попытки и ограничение повторов.
- Ограничены размер и время чтения OAuth-запроса.
- Будущие обновления требуют подпись издателя с закреплённым публичным ключом.
- Сохранены русский и английский интерфейсы.


## 1.8.1-beta.1 — 6 ноября 2026

- Русский и английский интерфейс с переключателем языка и сохранением выбора.
- Перевод меню, статусов, ошибок, новых сообщений и уведомлений.


## 1.8.0-beta.1 — 5 ноября 2026

- Автопроверка GitHub Releases при запуске и каждые шесть часов, включая beta-релизы.
- Автозагрузка Windows-архива с проверкой SHA-256; установка с подтверждённым перезапуском, сохранением data и откатом при ошибке замены.
- Эта версия устанавливается вручную один раз поверх 1.7.


## 1.7.0-beta.1 — 5 ноября 2026

- Первая сборка, подготовленная для публичного распространения с закрытыми исходниками.
- Обфускация имён типов и методов и скрытие строковых констант с сохранением схемы настроек и полей API.
- Автор приложения: Rub1nchik; иконка встроена в исполняемый файл.
- Добавлены инструкция, лицензия готового приложения, описание обработки данных и ограничения beta-версии.
