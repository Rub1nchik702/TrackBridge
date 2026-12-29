/**
 * Formatting, offline cover artwork fallback, and luminance-capped cover aura helpers.
 */

export function formatSec(sec: number): string {
  const safe = Math.max(0, Math.floor(sec));
  const m = Math.floor(safe / 60);
  const s = safe % 60;
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

export function formatMs(ms: number | undefined | null): string {
  if (typeof ms !== 'number' || !Number.isFinite(ms) || ms <= 0) return '00:00';
  return formatSec(Math.floor(ms / 1000));
}

export interface PlaybackAnchor {
  baseMs: number;
  durationMs: number;
  playing: boolean;
  syncedAt: number;
}

export function playbackPosition(anchor: PlaybackAnchor, now: number): number {
  const elapsed = anchor.playing ? Math.max(0, now - anchor.syncedAt) : 0;
  return Math.min(anchor.durationMs, anchor.baseMs + elapsed);
}

export function formatOrderTime(ts: string | number | undefined): string {
  if (ts == null) return '';
  if (typeof ts === 'number') {
    const ms = ts > 1e12 ? ts : ts * 1000;
    const d = new Date(ms);
    if (Number.isNaN(d.getTime())) return '';
    return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
  }
  // ISO or "YYYY-MM-DD HH:MM:SS"
  const m = ts.match(/(\d{2}:\d{2})/);
  return m ? m[1] : ts;
}

/**
 * Compute deterministic luminance-capped (L <= 22%) ambient aura colors from track identity.
 * Ensures even bright/white Spotify covers never glare on a dark second monitor and avoids CORS canvas reads.
 */
export function computeCappedAura(seed: string | undefined | null): {
  primary: string;
  secondary: string;
} {
  if (!seed || !seed.trim()) {
    return {
      primary: 'hsl(268 38% 18% / 0.85)',
      secondary: 'hsl(312 34% 16% / 0.55)',
    };
  }

  let hash = 2166136261;
  for (let i = 0; i < seed.length; i += 1) {
    hash ^= seed.charCodeAt(i);
    hash = Math.imul(hash, 16777619);
  }
  const h1 = Math.abs(hash) % 360;
  const h2 = (h1 + 38) % 360;
  // Strictly capped lightness <= 22% (18% and 15%) and saturation <= 44%
  return {
    primary: `hsl(${h1} 42% 19% / 0.86)`,
    secondary: `hsl(${h2} 36% 16% / 0.58)`,
  };
}

/**
 * Crisp dark studio vinyl/waveform SVG cover fallback (offline-safe data URI).
 */
export const FALLBACK_COVER_URI =
  'data:image/svg+xml;utf8,' +
  encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">
      <defs>
        <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stop-color="#252130"/>
          <stop offset="100%" stop-color="#141319"/>
        </linearGradient>
      </defs>
      <rect width="120" height="120" rx="12" fill="url(#g)"/>
      <circle cx="60" cy="60" r="36" fill="none" stroke="rgba(246,243,238,0.12)" stroke-width="1.5"/>
      <circle cx="60" cy="60" r="24" fill="none" stroke="rgba(246,243,238,0.08)" stroke-width="1.2"/>
      <rect x="44" y="64" width="5" height="14" rx="2" fill="#22D36F" opacity="0.65"/>
      <rect x="53" y="54" width="5" height="24" rx="2" fill="#22D36F" opacity="0.88"/>
      <rect x="62" y="44" width="5" height="34" rx="2" fill="#22D36F"/>
      <rect x="71" y="58" width="5" height="20" rx="2" fill="#22D36F" opacity="0.78"/>
    </svg>`
  );

const SPOTIFY_TRACK_RE =
  /^(?:spotify:track:[A-Za-z0-9]{22}|https?:\/\/open\.spotify\.com\/(?:intl-[A-Za-z0-9-]+\/)?track\/[A-Za-z0-9]{22}(?:\?.*)?)$/i;

export function isValidSpotifyTrackInput(raw: string): boolean {
  return SPOTIFY_TRACK_RE.test(raw.trim());
}

export function extractDomainBadge(url: string | undefined): string {
  if (!url) return '';
  const low = url.toLowerCase();
  if (low.includes('youtu.be') || low.includes('youtube.com')) return 'YouTube';
  if (low.includes('spotify.com') || low.startsWith('spotify:')) return 'Spotify';
  return 'Link';
}

const CYRILLIC_RE = /[А-Яа-яЁё]/;
const ASCII_PRINTABLE_RE = /^[\x20-\x7E]+$/;

/**
 * Splits bilingual Rust backend notes formatted as `"RU / EN"` (mirroring `language.rs::message`).
 */
export function localizeNote(note: string | undefined, lang: 'ru' | 'en'): string {
  if (!note) return '';
  const trimmed = note.trim();
  const sep = trimmed.indexOf(' / ');
  if (sep > 0) {
    const left = trimmed.slice(0, sep).trim();
    const right = trimmed.slice(sep + 3).trim();
    if (CYRILLIC_RE.test(left) && right.length > 0 && ASCII_PRINTABLE_RE.test(right)) {
      return lang === 'en' ? right : left;
    }
  }
  return trimmed;
}

export const SPOTIFY_REDIRECT_URI = 'http://127.0.0.1:43821/callback';
export const TWITCH_DEV_CONSOLE_URL = 'https://dev.twitch.tv/console/apps';
export const SPOTIFY_DEV_DASHBOARD_URL = 'https://developer.spotify.com/dashboard';
export const TRACKBRIDGE_REPO_URL = 'https://github.com/Rub1nchik702/TrackBridge';
export const TRACKBRIDGE_GUIDE_RU_URL =
  'https://github.com/Rub1nchik702/TrackBridge/blob/main/docs/GUIDE.ru.md';
export const TRACKBRIDGE_GUIDE_EN_URL =
  'https://github.com/Rub1nchik702/TrackBridge/blob/main/docs/GUIDE.md';
