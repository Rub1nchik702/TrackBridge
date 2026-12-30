/**
 * TrackBridge Tauri v2 IPC TypeScript contract.
 * 1:1 match with `src-tauri/src/bridge.rs`, `runtime.rs`, `orders.rs`, and `ipc-contract.md`.
 */

export type Language = 'ru' | 'en';

export type CheckState =
  | 'Unchecked'
  | 'Ready'
  | 'Reconnect'
  | 'AccessDenied'
  | 'Retry'
  | 'Storage'
  | 'MissingPermissions'
  | 'RewardUnavailable'
  | 'RewardSettings'
  | 'NoActivePlayer'
  | 'RestrictedPlayer';

export interface Readiness {
  twitch: CheckState;
  spotify: CheckState;
  reward: CheckState;
  player: CheckState;
}

export type OrderStatusRaw =
  | 'pending'
  | 'sending'
  | 'queued'
  | 'done'
  | 'reject'
  | 'canceled'
  | 'needs_track'
  | 'uncertain'
  | 'manual';

export interface Candidate {
  uri: string;
  name: string;
  artist: string;
  duration_ms: number;
  cover?: string | null;
  album?: string;
  explicit?: boolean;
}

export interface Order {
  id: string;
  reward?: string;
  broadcaster?: string;
  user: string;
  userId?: string;
  input: string;
  uri?: string;
  trackTitle?: string;
  trackArtist?: string;
  /** Zero-API-cost artwork & metadata persisted by orders::prepare() */
  trackCover?: string;
  trackAlbum?: string;
  trackDurationMs?: number;
  trackExplicit?: boolean;
  status: OrderStatusRaw;
  note?: string;
  time?: string;
  created?: number;
  redeemedAt?: string;
  queuedAt?: number;
  played?: boolean;
  historyHidden?: boolean;
  notify?: boolean;
  notificationAttempted?: boolean;
  viewerQuotaRejected?: boolean;
  refundPending?: boolean;
  choiceSince?: number;
  choiceTimedOut?: boolean;
  attempts?: number;
  nextAttempt?: number;
  spotifyRetryAt?: number;
  candidates?: Candidate[];
}

export interface TwitchReward {
  id: string;
  title: string;
  cost: number;
  prompt?: string;
  is_enabled?: boolean;
  is_user_input_required?: boolean;
  should_redemptions_skip_request_queue?: boolean;
  [key: string]: unknown;
}

export interface SpotifyImage {
  url: string;
  height?: number | null;
  width?: number | null;
}

export interface SpotifyArtist {
  name: string;
  id?: string;
  uri?: string;
}

export interface SpotifyTrackItem {
  type?: string;
  uri?: string;
  name?: string;
  duration_ms?: number;
  explicit?: boolean;
  artists?: SpotifyArtist[];
  album?: {
    name?: string;
    images?: SpotifyImage[];
  };
  external_urls?: {
    spotify?: string;
  };
}

export interface SpotifyDevice {
  id?: string | null;
  name?: string;
  type?: string;
  is_active?: boolean;
  is_restricted?: boolean;
  volume_percent?: number | null;
}

/** Raw Spotify `GET me/player` JSON (or `null` / `{}` when idle) */
export interface SpotifyPlayerData {
  is_playing?: boolean;
  progress_ms?: number | null;
  item?: SpotifyTrackItem | null;
  device?: SpotifyDevice | null;
}

/**
 * `View.prefs` — NEVER contains `twitch`, `spotify`, `orders`, `recentReceipts`, or `quotaArchive`.
 * In Demo mode (`view.demo === true`), `prefs` contains only `{ language, broadcaster, trackChoiceMinutes }`.
 */
export interface Prefs {
  language: Language;
  broadcaster?: string;
  twitchId?: string;
  spotifyId?: string;
  reward?: string;
  chatAllowed?: boolean;
  chatReadAllowed?: boolean;
  autoHidePlayed?: boolean;
  notifyQueued?: boolean;
  votingEnabled?: boolean;
  skipAutomatic?: boolean;
  skipManualVotes?: number;
  requestSoundEnabled?: boolean;
  requestSoundVolume?: number;
  requestSoundName?: string;
  maxTrackMinutes?: number;
  queueLimitMinutes?: number;
  blockExplicit?: boolean;
  blockDuplicates?: boolean;
  viewerTrackLimit?: number;
  viewerWindowMinutes?: number;
  trackChoiceMinutes?: number;
  blockedTracks?: string;
  blockedArtists?: string;
}

export interface View {
  intake: 'open' | 'limit' | 'manual' | 'unknown' | 'disabled';
  queue?: {
    currentId: string;
    waitingIds: string[];
    totalMs: number;
  };
  prefs: Prefs;
  orders: Order[];
  rewards: TwitchReward[];
  running: boolean;
  connected: boolean;
  device: string;
  player: SpotifyPlayerData | null;
  viewers: number | null;
  votes: number;
  threshold: number;
  /** `[twitchConnected, spotifyConnected]` */
  account: [boolean, boolean];
  readiness: Readiness;
  demo: boolean;
}

export interface LogEntry {
  timestamp: string;
  message: string;
}

export interface DevicePrompt {
  code: string;
  /** Unix timestamp in seconds */
  expiresAt: number;
}

export interface UpdateStatus {
  checking: boolean;
  ready: boolean;
  error: string | null;
}

/** Returned by `invoke("get_state")` */
export interface AppSnapshot {
  view: View;
  appVersion: string;
  updateChecking: boolean;
  updateReady: boolean;
  updateError: string | null;
  logs: LogEntry[];
  pendingCount: number;
  connecting: boolean;
  devicePrompt: DevicePrompt | null;
}

/** Payload emitted by `"state:changed"` (`#[serde(flatten)] view` + `pendingCount`) */
export interface StateChangedPayload extends View {
  pendingCount: number;
  connecting: boolean;
}

export interface SetupErrorPayload {
  message: string;
}

export interface OrderActionErrorPayload {
  orderId: string;
  message: string;
}

export interface DemoOpenOrderPayload {
  orderId: string;
}

export type AppTab = 'live' | 'moderation' | 'settings' | 'wizard';

export type DemoScenario = 'success' | 'refund' | 'choose_track';

export interface ToastItem {
  id: string;
  message: string;
  variant: 'success' | 'warn' | 'danger' | 'info';
}

export interface ConfirmState {
  title: string;
  body: string;
  confirmLabel: string;
  variant: 'danger' | 'primary' | 'warn';
  onConfirm: () => void | Promise<void>;
}
