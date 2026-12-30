# TrackBridge Design System — "Stage Glass Top-Bar"

> **Product:** TrackBridge (Windows Desktop, Tauri v2 + React + TypeScript + Tailwind CSS)  
> **Surface Mode:** `Operate` (2nd-monitor dark-only live broadcast cockpit beside OBS Studio & Twitch Chat)  
> **Version Target:** v1.17.1 Tauri v2 Stage Glass
> **Languages:** Russian (RU, primary) & English (EN)

---

## 1. Visual Philosophy & Ergonomics

TrackBridge runs on a dimmed secondary monitor during 3–8 hour Twitch broadcasts. Streamers scan it in **peripheral vision** and interact in **1–2 second glances** between gameplay or conversation.

1. **Zero-Scroll Desktop Geometry:** The shell is viewport-fitted (`h-screen w-screen overflow-hidden flex flex-col`), tuned for the default `1280×840` window (minimum `1020×700`) with fluid Grid/Flexbox redistribution and `clamp()` spacing. No screen (`Эфир`, `Модерация`, `Настройки`, `Мастер настройки`) ever produces a page-level scrollbar. Internal overflow (`min-h-0 flex-1 overflow-y-auto`) is restricted strictly to dynamic lists (the Queue rows in Band 3, Blocked Tracks/Artists textareas, and the Event Log modal).
2. **Nocturnal Listening Room Palette:** Deep Plum-Charcoal grounds (`#0E0D11` → `#16151B` → `#211F28`) paired with Warm Studio Ivory ink (`#F6F3EE`) eliminate cold blue-gray glare and eye strain over multi-hour sessions.
3. **Luminance-Capped Dynamic Cover Aura:** The active Spotify track's album cover subtly tints the upper window backdrop, strictly clamped to `<= 22%` lightness and masked beneath a dark `#0E0D11` veil so even pure-white album artwork never glares on a second monitor.
4. **Zero-Modal Priority Triage:** Ambiguous YouTube/text requests unfold inline directly beneath Now Playing as a 5-candidate Spotify visual card strip (with `[1]–[5]` shortcuts and live auto-refund countdown) and collapse cleanly to zero height when empty.
5. **Desktop Chrome Discipline:** `user-select: none` on all tabs, buttons, pills, badges, and window chrome; `PT Mono` with `font-variant-numeric: tabular-nums` exclusively for timecodes, durations, ETAs, and vote ratios; full `@media (prefers-reduced-motion: reduce)` compliance.

---

## 2. Three-Layer Design Token Architecture

All component styles consume CSS variables defined in `src/styles/tokens.css` (and mapped in `tailwind.config.ts`). Raw hex values are forbidden inside UI components.

### 2.1 Primitive Tokens

| Token | Value | Role |
|---|---|---|
| `--tb-plum-950` | `#0E0D11` | Deepest nocturnal plum-charcoal room |
| `--tb-plum-900` | `#16151B` | Elevated stage & panel surface |
| `--tb-plum-800` | `#211F28` | Raised card / candidate tile / hover surface |
| `--tb-plum-700` | `#2A2733` | Elevated hover / pressed card surface |
| `--tb-plum-600` | `#322F3D` | Strong hairline veil / modal frame |
| `--tb-ivory-50` | `#F6F3EE` | Warm studio ivory primary ink |
| `--tb-silver-300` | `#ABA5B4` | Velvet silver secondary ink |
| `--tb-silver-500` | `#746E7F` | Subtle muted tertiary ink |
| `--tb-emerald-500` | `#22D36F` | Broadcast emerald live / queue CTA |
| `--tb-emerald-950` | `#081810` | Deep forest ink on emerald fill |
| `--tb-gold-400` | `#F6B049` | Warm vinyl gold review / countdown / skip fill |
| `--tb-rose-400` | `#F47285` | Muted coral-rose refund / error / danger |

### 2.2 Semantic Tokens (WCAG 2.1 Contrast Verified)

| Semantic Token | Resolves To | Contrast Check |
|---|---|---|
| `--bg-room` | `var(--tb-plum-950)` (`#0E0D11`) | Base canvas |
| `--bg-stage` | `var(--tb-plum-900)` (`#16151B`) | Primary cards & panels |
| `--bg-raised` | `var(--tb-plum-800)` (`#211F28`) | Interactive tiles & inputs |
| `--bg-glass` | `rgba(22, 21, 27, 0.82)` | Smoked-glass hero & overlays (`backdrop-filter: blur(18px)`) |
| `--bg-glass-heavy` | `rgba(22, 21, 27, 0.96)` | Popovers, modals, toasts (`backdrop-filter: blur(22px)`) |
| `--border-veil` | `rgba(246, 243, 238, 0.10)` | Whisper 1px panel hairline |
| `--border-strong` | `var(--tb-plum-600)` (`#322F3D`) | Popover/modal frame border |
| `--text-primary` | `var(--tb-ivory-50)` (`#F6F3EE`) | `17.50:1` AAA on room, `16.40:1` AAA on stage |
| `--text-muted` | `var(--tb-silver-300)` (`#ABA5B4`) | `8.09:1` AAA on room, `7.58:1` AAA on stage |
| `--accent` | `var(--tb-emerald-500)` (`#22D36F`) | `9.79:1` AAA on room, `9.17:1` AAA on stage |
| `--on-accent` | `var(--tb-emerald-950)` (`#081810`) | `9.24:1` AAA on `#22D36F` |
| `--state-warn` | `var(--tb-gold-400)` (`#F6B049`) | `10.35:1` AAA on room, `9.70:1` AAA on stage |
| `--state-danger` | `var(--tb-rose-400)` (`#F47285`) | `7.00:1` AAA on room, `6.56:1` AA on stage |

### 2.3 Component Tokens

| Component Token | Value | Usage |
|---|---|---|
| `--titlebar-h` | `44px` | Frameless custom Tauri v2 top bar height |
| `--radius-card` | `14px` | Standard panel / section cards |
| `--radius-tile` | `11px` | Candidate cards, artwork frame, sub-panels |
| `--radius-input` | `9px` | Text/number inputs & selects |
| `--radius-pill` | `9999px` | Action pills, nav tabs, status pills, toasts |
| `--btn-bg` | `rgba(246, 243, 238, 0.07)` | Default secondary button background |
| `--btn-bg-hover` | `rgba(246, 243, 238, 0.13)` | Hover state (pointer-fine gated) |
| `--btn-primary-bg` | `var(--accent)` | Primary CTA background |
| `--btn-danger-bg` | `rgba(244, 114, 133, 0.12)` | Destructive action background |
| `--checkbox-bg` | `rgba(14, 13, 17, 0.72)` | Custom dark checkbox unchecked well |
| `--checkbox-border` | `rgba(246, 243, 238, 0.24)` | Custom dark checkbox border |

---

## 3. Typography (100% Cyrillic + Latin Verified)

- **UI, Headings & Body:** `'Manrope', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif` (`400`, `500`, `600`, `700`)
- **Tabular Numerals & Logs Only:** `'PT Mono', Consolas, monospace` (`400`, `font-variant-numeric: tabular-nums`)

| Role | Size | Weight | Tracking | Font |
|---|---|---|---|---|
| Hero Track Title | `21px` | `700` | `-0.025em` | Manrope |
| Screen Header | `18px` | `700` | `-0.02em` | Manrope |
| Section / Card Title | `13.5px` | `600` | `-0.01em` | Manrope |
| Queue Track Title | `13.5px` | `600` | `0` | Manrope |
| Body / Control Label | `13px` | `500` | `0` | Manrope |
| Nav Tab / Pill Button | `12.5px` | `600` | `0` | Manrope |
| Metadata / Hints | `11.5px` | `400` | `0` | Manrope |
| Timecodes / ETAs / Ratios | `11.5px–12px` | `400` | `0` | PT Mono (`tabular-nums`) |

---

## 4. Motion System (Emil Kowalski Discipline)

- **Curves:**
  - `--ease-out: cubic-bezier(0.23, 1, 0.32, 1)` — entrances, popovers, toggles, button press feedback.
  - `--ease-in-out: cubic-bezier(0.77, 0, 0.175, 1)` — on-screen state transitions.
- **Durations:**
  - Button press / hover color: `120ms–150ms`
  - Popovers, toggles, toasts: `160ms–180ms`
  - Modals: `200ms` (starts from `scale(0.96)` + `opacity: 0`, never `scale(0)`)
  - Cover aura hue crossfade: `280ms`
  - Keyboard shortcuts (`1–5`, `/`, `Esc`): **No animation** (instant response).
- **Properties:** Exclusively `transform`, `opacity`, `background-color`, `border-color`, `color` (zero layout-thrashing animations; never `transition: all`).
- **Pointer Gating:** Hover lifts/highlights are gated inside `@media (hover: hover) and (pointer: fine)`.
- **Reduced Motion:** `@media (prefers-reduced-motion: reduce)` replaces transform transitions with gentle opacity/instant state changes without breaking usability.

---

## 5. Component & Layout Specifications

### 5.1 Custom 44px Frameless Top Bar (`Titlebar.tsx`)
- Full-width `44px` 3-column grid (`1fr auto 1fr`), `data-tauri-drag-region` on empty drag space.
- **Left:** TrackBridge SVG equalizer-bridge mark + `TrackBridge` wordmark + **Compact 4-Dot Status Pill `[ • • • • ]` ONLY** (zero text label inside the pill — strictly the 4 status dots for Twitch, Spotify, Reward, Player). Hovering or clicking opens the smoked-glass **Status Mini-Popover** displaying exact `Readiness` status + actionable hint for each of the 4 services, plus `Проверить плеер` and `Мастер настройки` buttons.
- **Center:** Unified rounded pill nav strip with a sliding active indicator (`Эфир` + gold review badge when `reviewCount > 0`, `Модерация`, `Настройки`; `Мастер настройки` appears automatically while setup is incomplete or when opened from Settings / the status popover) — zero dividers, no `Журнал` tab. In Demo mode, displays `Эфир` + `Выйти из демо`.
- **Right:** `DEMO` pill (when active), `RU / EN` language switch, and Windows caption buttons (`minimize`, `toggleMaximize`, `close`).

### 5.2 Live Desk (`LiveDeskView.tsx` — Single Unified Fluid Column)
- Centered fluid column (`max-w-[1160px] mx-auto px-5 py-3 flex-1 min-h-0 flex flex-col gap-3`).
- **Band 1 — Hero Now Playing Stage:** `116×116px` album cover with real Spotify CDN URL (`https://i.scdn.co/...`) and offline SVG fallback, luminance-capped cover aura, track title, artist · album, requester pill, active device chip, smooth Web Animations progress bar (`mm:ss / mm:ss`), `!skip X / Y` meter + live viewers pill + `Пропустить` / `Сброс`, manual Twitch reward intake pause/reopen controls (`Закрыть заказы` / `Открыть заказы` / `Оставить закрытыми`), and primary `• В эфире · Остановить` / `Запустить` toggle pill (+ `Демо` pill when stopped).
- **Band 2 — Auto-Collapsing 5-Candidate Review Strip:** Renders only when `reviewOrders.length > 0`. Displays requester, original link + copy, live ticking `Автовозврат MM:SS`, `Вернуть баллы` (in-app `ConfirmDialog`), optional `Уже добавлен` (in-app `ConfirmDialog`), toggleable manual Spotify link input, and a 5-column visual Spotify candidate grid with cover art, 2-line title clamp + tooltip, `Explicit` pill, duration, `[1]–[5]` shortcuts, and 1-click emerald `Поставить` button. A hint explains that a successful manual pick is saved for future requests for the same video.
- **Band 3 — Up Next / History (`flex-1 min-h-0 flex flex-col`):** Segmented toggle between **«Следом · N»** (with estimated total duration `≈MM:SS` and optional soft limit indicator) and **«История»** (with status filter, row checkboxes, `Скрыть выбранные`, and `Очистить сыгранные`), plus search (`Поиск: зритель, трек, артист`, `/` shortcut). Scrollable internal list displays position/checkbox, artwork, stacked title/artist/album, semantic status pills, requester pill, ETA/timestamp, and duration.

### 5.3 Zero-Scroll Secondary Views & Overlays
- **Moderation (`ModerationView.tsx`):** Balanced 2-column zero-scroll grid (left: core toggles, max duration, optional soft queue duration limit with auto-reopen hint, per-viewer quota; right: blocked tracks textarea + blocked artists textarea + save bar).
- **Settings (`SettingsView.tsx`):** Crisp 2-column zero-scroll card grid (left: Connections, first-run guide, Wizard button & Reward + inline Create Reward; right: Chat/Voting/Timeout + Notification Sound) anchored above the bottom **«Диагностика и разработчикам»** plaque (current version badge, GPL 3.0 link, `Проверить обновления`, `Свернуть в трей`, and **«Открыть журнал»**).
- **Setup Wizard (`SetupWizardView.tsx`):** Centered 4-step zero-scroll card (`Twitch → Spotify → Награда → Плеер`) with copyable Redirect URI, OAuth controls, reward picker/creator, inline setup error jump-back, and a live **First Request** 4-stage tracker on the Player step.
- **Modals & Toasts:** `EventLogModal` (smoked-glass log viewer with auto-scroll, copy, clear), `DeviceAuthModal` (stream-safe masked Twitch Device Flow code `•••• ••••` with reveal/copy/expiry/cancel), `ConfirmDialog` (dark in-app confirmation replacing OS popups), and `ToastHost` (centered bottom toast stack).
