import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import { listen as tauriListen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { open as openFileDialog } from '@tauri-apps/plugin-dialog';
import { version as packageVersion } from '../../package.json';
import type {
  AppSnapshot,
  DemoScenario,
  DevicePrompt,
  LogEntry,
  Order,
  Prefs,
  StateChangedPayload,
  UpdateStatus,
  View,
} from '../types/trackbridge';

export function isTauriEnv(): boolean {
  return (
    typeof window !== 'undefined' &&
    '__TAURI_INTERNALS__' in (window as unknown as Record<string, unknown>)
  );
}

/* ============================================================================
   BROWSER MOCK ADAPTER (Used ONLY when opened outside Tauri in plain Vite)
   Matches `ipc-contract.md` shapes 1:1.
   ============================================================================ */

type MockListener = (payload: unknown) => void;
const mockListeners = new Map<string, Set<MockListener>>();

function emitMock(event: string, payload: unknown): void {
  const set = mockListeners.get(event);
  if (!set) return;
  for (const fn of set) {
    fn(payload);
  }
}

function nowTimeStr(): string {
  const d = new Date();
  return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}:${String(d.getSeconds()).padStart(2, '0')}`;
}

function createMockSnapshot(): AppSnapshot {
  const nowSec = Math.floor(Date.now() / 1000);
  const view: View = {
    prefs: {
      language: 'ru',
      broadcaster: 'broadcaster-1',
      twitchId: 'demo_twitch_client_id',
      spotifyId: 'demo_spotify_client_id',
      reward: 'rw-1',
      autoHidePlayed: false,
      notifyQueued: true,
      votingEnabled: true,
      skipAutomatic: false,
      skipManualVotes: 5,
      trackChoiceMinutes: 15,
      requestSoundEnabled: true,
      requestSoundVolume: 28,
      requestSoundName: '',
      maxTrackMinutes: 8,
      blockExplicit: false,
      blockDuplicates: true,
      viewerTrackLimit: 3,
      viewerWindowMinutes: 30,
      blockedTracks: '10 hours\nearrape',
      blockedArtists: 'Meme EarRape Collective',
    },
    orders: [
      {
        id: 'ord-rev-1',
        broadcaster: 'broadcaster-1',
        user: '@mira_play',
        input: 'https://youtu.be/dQw4w9WgXcQ',
        status: 'needs_track',
        note: 'Выберите подходящий трек в Spotify / Pick the matching Spotify track',
        trackTitle: 'Daft Punk - Veridis Quo (Official Audio)',
        trackArtist: 'YouTube',
        created: nowSec - 42,
        choiceSince: nowSec - 42,
        choiceTimedOut: false,
        candidates: [
          {
            uri: 'spotify:track:2LD2gT7gwAurzdQDQtILds',
            name: 'Veridis Quo',
            artist: 'Daft Punk',
            album: 'Discovery',
            duration_ms: 345000,
            explicit: false,
            cover: null,
          },
          {
            uri: 'spotify:track:0000000000000000000002',
            name: 'Veridis Quo (Live)',
            artist: 'Daft Punk',
            album: 'Alive 2007',
            duration_ms: 372000,
            explicit: false,
            cover: null,
          },
          {
            uri: 'spotify:track:0000000000000000000003',
            name: 'Veridis Quo (Radio Edit)',
            artist: 'Daft Punk',
            album: 'Discovery Remixes',
            duration_ms: 241000,
            explicit: false,
            cover: null,
          },
          {
            uri: 'spotify:track:0000000000000000000004',
            name: 'Veridis Quo (Slowed + Reverb)',
            artist: 'Synthwave Collective',
            album: 'Late Night',
            duration_ms: 398000,
            explicit: true,
            cover: null,
          },
          {
            uri: 'spotify:track:0000000000000000000005',
            name: 'Veridis Quo (Acoustic Piano)',
            artist: 'Piano Tribute',
            album: 'Electronic Classics',
            duration_ms: 319000,
            explicit: false,
            cover: null,
          },
        ],
      },
      {
        id: 'ord-1',
        broadcaster: 'broadcaster-1',
        user: '@alex_gg',
        input: 'https://open.spotify.com/track/2cGxRwrMyEAp8dEbuZaVv6',
        uri: 'spotify:track:2cGxRwrMyEAp8dEbuZaVv6',
        status: 'done',
        trackTitle: 'Instant Crush',
        trackArtist: 'Daft Punk, Julian Casablancas',
        trackAlbum: 'Random Access Memories',
        trackDurationMs: 337000,
        played: false,
        created: nowSec - 180,
      },
      {
        id: 'ord-2',
        broadcaster: 'broadcaster-1',
        user: '@niko_ru',
        input: 'https://open.spotify.com/track/65r94rVdiMwqjnQFEr3TGB',
        uri: 'spotify:track:65r94rVdiMwqjnQFEr3TGB',
        status: 'done',
        trackTitle: 'Resonance',
        trackArtist: 'HOME',
        trackAlbum: 'Odyssey',
        trackDurationMs: 213000,
        played: false,
        created: nowSec - 120,
      },
      {
        id: 'ord-3',
        broadcaster: 'broadcaster-1',
        user: '@vova_99',
        input: 'https://open.spotify.com/track/4PMmwowVLOjdPdiKSfHu10',
        uri: 'spotify:track:4PMmwowVLOjdPdiKSfHu10',
        status: 'done',
        trackTitle: 'Sunset',
        trackArtist: 'The Midnight',
        trackAlbum: 'Endless Summer',
        trackDurationMs: 250000,
        played: true,
        created: nowSec - 520,
      },
    ],
    rewards: [
      { id: 'rw-1', title: 'Заказать трек', cost: 500, is_enabled: true, is_user_input_required: true },
      { id: 'rw-2', title: 'Song Request VIP', cost: 1500, is_enabled: true, is_user_input_required: true },
    ],
    running: true,
    intake: 'open',
    connected: true,
    device: 'DESKTOP-STUDIO',
    player: {
      is_playing: true,
      progress_ms: 134000,
      device: {
        name: 'DESKTOP-STUDIO',
        type: 'Computer',
        is_active: true,
        is_restricted: false,
      },
      item: {
        uri: 'spotify:track:1eyzqe2QqGZUmfcPZtrIyt',
        name: 'Midnight City',
        artists: [{ name: 'M83' }],
        album: {
          name: "Hurry Up, We're Dreaming",
          images: [],
        },
        duration_ms: 243000,
        explicit: false,
      },
    },
    viewers: 42,
    votes: 2,
    threshold: 5,
    account: [true, true],
    readiness: {
      twitch: 'Ready',
      spotify: 'Ready',
      reward: 'Ready',
      player: 'Ready',
    },
    demo: false,
  };

  return {
    view,
    appVersion: packageVersion,
    updateChecking: false,
    updateReady: false,
    updateError: null,
    logs: [
      { timestamp: nowTimeStr(), message: 'Browser preview mode active (Tauri IPC mocked)' },
      { timestamp: nowTimeStr(), message: 'EventSub connected · receiving channel point requests' },
      { timestamp: nowTimeStr(), message: '@mira_play sent YouTube link — 5 Spotify candidates ready' },
    ],
    pendingCount: 0,
    connecting: false,
    devicePrompt: null,
  };
}

const mockState: AppSnapshot = createMockSnapshot();

function pushMockLog(msg: string): void {
  const entry: LogEntry = { timestamp: nowTimeStr(), message: msg };
  mockState.logs = [...mockState.logs, entry].slice(-500);
  emitMock('log:entry', entry);
}

function broadcastMockView(): void {
  const payload: StateChangedPayload = {
    ...structuredClone(mockState.view),
    pendingCount: mockState.pendingCount,
    connecting: mockState.connecting,
  };
  emitMock('state:changed', payload);
}

async function mockInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  switch (cmd) {
    case 'get_state':
      return structuredClone(mockState) as T;
    case 'set_prefs': {
      const patch = (args?.patch as Partial<Prefs>) ?? {};
      mockState.view.prefs = { ...mockState.view.prefs, ...patch };
      if (typeof patch.skipManualVotes === 'number') {
        mockState.view.threshold = patch.skipManualVotes;
      }
      broadcastMockView();
      return undefined as T;
    }
    case 'start_reception':
      mockState.view.running = true;
      mockState.view.connected = true;
      pushMockLog('Приём заказов запущен / Request reception started');
      broadcastMockView();
      return undefined as T;
    case 'set_intake_paused':
      mockState.view.intake = args?.paused ? 'manual' : 'open';
      broadcastMockView();
      return undefined as T;
    case 'stop_reception':
      mockState.view.running = false;
      mockState.view.connected = false;
      pushMockLog('Приём заказов остановлен / Request reception stopped');
      broadcastMockView();
      return undefined as T;
    case 'skip_track': {
      const queuedIdx = mockState.view.orders.findIndex(
        (o) => o.status === 'done' && !o.played && !o.historyHidden
      );
      if (queuedIdx >= 0) {
        const next = mockState.view.orders[queuedIdx];
        mockState.view.orders[queuedIdx] = { ...next, played: true };
        mockState.view.player = {
          ...mockState.view.player,
          is_playing: true,
          progress_ms: 0,
          item: {
            uri: next.uri,
            name: next.trackTitle || next.input,
            artists: [{ name: next.trackArtist || 'Spotify' }],
            album: { name: next.trackAlbum || '', images: [] },
            duration_ms: next.trackDurationMs || 210000,
          },
        };
      }
      mockState.view.votes = 0;
      pushMockLog('Трек пропущен / Track skipped');
      broadcastMockView();
      return undefined as T;
    }
    case 'reset_votes':
      mockState.view.votes = 0;
      pushMockLog('Голоса !skip сброшены / !skip votes reset');
      broadcastMockView();
      return undefined as T;
    case 'hide_orders': {
      const ids = new Set((args?.ids as string[]) ?? []);
      mockState.view.orders = mockState.view.orders.map((o) =>
        ids.has(o.id) ? { ...o, historyHidden: true } : o
      );
      broadcastMockView();
      return undefined as T;
    }
    case 'mark_played': {
      const orderId = String(args?.orderId ?? '');
      mockState.view.orders = mockState.view.orders.map((o) =>
        o.id === orderId ? { ...o, played: true } : o
      );
      broadcastMockView();
      return undefined as T;
    }
    case 'clear_played':
      mockState.view.orders = mockState.view.orders.map((o) =>
        o.played ? { ...o, historyHidden: true } : o
      );
      broadcastMockView();
      return undefined as T;
    case 'choose_track': {
      const orderId = String(args?.orderId ?? '');
      const trackInput = String(args?.trackInput ?? '');
      mockState.view.orders = mockState.view.orders.map((o) => {
        if (o.id !== orderId) return o;
        const cand = o.candidates?.find((c) => c.uri === trackInput);
        return {
          ...o,
          status: 'done',
          uri: trackInput,
          trackTitle: cand ? cand.name : 'Selected Spotify Track',
          trackArtist: cand ? cand.artist : 'Spotify',
          trackAlbum: cand?.album ?? '',
          trackDurationMs: cand?.duration_ms ?? 220000,
          trackCover: cand?.cover ?? undefined,
          candidates: [],
          played: false,
        };
      });
      pushMockLog(`Трек выбран и добавлен в очередь / Track selected & queued (${orderId})`);
      broadcastMockView();
      return undefined as T;
    }
    case 'resolve_order': {
      const orderId = String(args?.orderId ?? '');
      const added = Boolean(args?.added);
      mockState.view.orders = mockState.view.orders.map((o) =>
        o.id === orderId
          ? {
              ...o,
              status: added ? 'done' : 'canceled',
              candidates: [],
            }
          : o
      );
      pushMockLog(
        added
          ? `Заказ ${orderId} подтверждён как добавленный`
          : `Баллы возвращены по заказу ${orderId}`
      );
      broadcastMockView();
      return undefined as T;
    }
    case 'enter_demo':
      mockState.view.demo = true;
      mockState.view.running = false;
      broadcastMockView();
      return undefined as T;
    case 'exit_demo':
      mockState.view.demo = false;
      broadcastMockView();
      return undefined as T;
    case 'run_demo': {
      const scenario = String(args?.scenario ?? 'success');
      const nowSec = Math.floor(Date.now() / 1000);
      const id = `demo-${Date.now()}`;
      let order: Order;
      if (scenario === 'choose_track') {
        order = {
          id,
          broadcaster: mockState.view.prefs.broadcaster,
          user: '@demo_viewer',
          input: 'https://youtu.be/MV_3Dpw-BRY',
          status: 'needs_track',
          trackTitle: 'Kavinsky - Nightcall (Drive OST)',
          trackArtist: 'YouTube',
          created: nowSec,
          choiceSince: nowSec,
          choiceTimedOut: false,
          candidates: [
            {
              uri: 'spotify:track:0U0ldCRmgCqhVvD6ksG63j',
              name: 'Nightcall',
              artist: 'Kavinsky',
              album: 'OutRun',
              duration_ms: 258000,
              explicit: false,
            },
            {
              uri: 'spotify:track:0000000000000000000012',
              name: 'Nightcall (Live Session)',
              artist: 'Kavinsky',
              album: 'Reborn',
              duration_ms: 284000,
              explicit: false,
            },
          ],
        };
        mockState.view.orders = [order, ...mockState.view.orders];
        broadcastMockView();
        emitMock('demo:open-order', { orderId: id });
      } else if (scenario === 'refund') {
        order = {
          id,
          broadcaster: mockState.view.prefs.broadcaster,
          user: '@demo_viewer',
          input: 'https://open.spotify.com/track/blocked',
          status: 'canceled',
          note: 'Трек в чёрном списке / Blocked by moderation',
          trackTitle: '10 Hours Bass Boosted',
          trackArtist: 'Meme Channel',
          trackDurationMs: 600000,
          created: nowSec,
        };
        mockState.view.orders = [order, ...mockState.view.orders];
        broadcastMockView();
      } else {
        order = {
          id,
          broadcaster: mockState.view.prefs.broadcaster,
          user: '@demo_viewer',
          input: 'https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT',
          uri: 'spotify:track:4cOdK2wGLETKBW3PvgPWqT',
          status: 'done',
          trackTitle: 'Blinding Lights',
          trackArtist: 'The Weeknd',
          trackAlbum: 'After Hours',
          trackDurationMs: 200000,
          created: nowSec,
        };
        mockState.view.orders = [order, ...mockState.view.orders];
        broadcastMockView();
      }
      return undefined as T;
    }
    case 'connect_provider': {
      const provider = String(args?.provider ?? '');
      if (provider === 'twitch') {
        const prompt: DevicePrompt = {
          code: 'TB7K-9M2P',
          expiresAt: Math.floor(Date.now() / 1000) + 600,
        };
        mockState.devicePrompt = prompt;
        mockState.connecting = true;
        broadcastMockView();
        emitMock('auth:device-prompt', prompt);
      } else {
        mockState.view.readiness.spotify = 'Ready';
        mockState.view.account = [mockState.view.account[0], true];
        broadcastMockView();
      }
      return undefined as T;
    }
    case 'cancel_connection':
      mockState.devicePrompt = null;
      if (mockState.connecting) {
        mockState.connecting = false;
        broadcastMockView();
      }
      emitMock('auth:device-prompt', null);
      return undefined as T;
    case 'create_reward': {
      const title = String(args?.title ?? 'Song Request');
      const cost = Number(args?.cost ?? 500);
      const id = `rw-${Date.now()}`;
      mockState.view.rewards = [
        ...mockState.view.rewards,
        { id, title, cost, is_enabled: true, is_user_input_required: true },
      ];
      mockState.view.prefs.reward = id;
      broadcastMockView();
      return undefined as T;
    }
    case 'check_player':
    case 'check_reward':
    case 'check_setup':
    case 'refresh_rewards':
      pushMockLog(`Проверка завершена: ${cmd}`);
      broadcastMockView();
      return undefined as T;
    case 'preview_sound':
      pushMockLog('Воспроизведён тестовый сигнал / Preview chime played');
      return undefined as T;
    case 'check_updates': {
      const status: UpdateStatus = { checking: false, ready: false, error: null };
      emitMock('update:status', status);
      return status as T;
    }
    case 'clear_logs':
      mockState.logs = [];
      return undefined as T;
    default:
      return undefined as T;
  }
}

/* ============================================================================
   PUBLIC IPC CLIENT (27 Commands 1:1 with `src-tauri/src/bridge.rs`)
   ============================================================================ */

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauriEnv()) {
    return tauriInvoke<T>(cmd, args);
  }
  return mockInvoke<T>(cmd, args);
}

export async function listenEvent<T>(
  event: string,
  handler: (payload: T) => void
): Promise<UnlistenFn> {
  if (isTauriEnv()) {
    return tauriListen<T>(event, (ev) => handler(ev.payload));
  }
  let set = mockListeners.get(event);
  if (!set) {
    set = new Set();
    mockListeners.set(event, set);
  }
  const wrapped: MockListener = (payload) => handler(payload as T);
  set.add(wrapped);
  return () => {
    set?.delete(wrapped);
  };
}

export const tauriApi = {
  getState: () => call<AppSnapshot>('get_state'),
  setPrefs: (patch: Partial<Prefs>) => call<void>('set_prefs', { patch }),
  startReception: () => call<void>('start_reception'),
  setIntakePaused: (paused: boolean) => call<void>('set_intake_paused', { paused }),
  stopReception: () => call<void>('stop_reception'),
  connectProvider: (
    provider: 'twitch' | 'spotify',
    opts?: { twitchId?: string | null; spotifyId?: string | null }
  ) =>
    call<void>('connect_provider', {
      provider,
      twitchId: opts?.twitchId ?? null,
      spotifyId: opts?.spotifyId ?? null,
    }),
  cancelConnection: () => call<void>('cancel_connection'),
  refreshRewards: (opts?: { twitchId?: string | null; spotifyId?: string | null }) =>
    call<void>('refresh_rewards', {
      twitchId: opts?.twitchId ?? null,
      spotifyId: opts?.spotifyId ?? null,
    }),
  createReward: (title: string, cost: number) => call<void>('create_reward', { title, cost }),
  checkPlayer: () => call<void>('check_player'),
  checkReward: () => call<void>('check_reward'),
  checkSetup: () => call<void>('check_setup'),
  skipTrack: () => call<void>('skip_track'),
  resetVotes: () => call<void>('reset_votes'),
  hideOrders: (ids: string[]) => call<void>('hide_orders', { ids }),
  markPlayed: (orderId: string) => call<void>('mark_played', { orderId }),
  clearPlayed: () => call<void>('clear_played'),
  chooseTrack: (orderId: string, trackInput: string) =>
    call<void>('choose_track', { orderId, trackInput }),
  resolveOrder: (orderId: string, added: boolean) =>
    call<void>('resolve_order', { orderId, added }),
  previewSound: () => call<void>('preview_sound'),
  importSound: (path: string) => call<void>('import_sound', { path }),
  enterDemo: () => call<void>('enter_demo'),
  exitDemo: () => call<void>('exit_demo'),
  runDemo: (scenario: DemoScenario) => call<void>('run_demo', { scenario }),
  checkUpdates: () => call<UpdateStatus>('check_updates'),
  installUpdate: () => call<void>('install_update'),
  openExternalUrl: (url: string) => {
    if (!isTauriEnv()) {
      window.open(url, '_blank', 'noopener,noreferrer');
      return Promise.resolve();
    }
    return call<void>('open_external_url', { url });
  },
  minimizeToTray: () => call<void>('minimize_to_tray'),
  clearLogs: () => call<void>('clear_logs'),
  async writeClipboard(text: string): Promise<void> {
    if (isTauriEnv()) {
      await tauriInvoke<void>('plugin:clipboard-manager|write_text', { text });
    } else {
      await navigator.clipboard.writeText(text);
    }
  },

  async pickAudioFile(): Promise<string | null> {
    if (!isTauriEnv()) {
      return null;
    }
    const selected = await openFileDialog({
      multiple: false,
      directory: false,
      filters: [{ name: 'Audio', extensions: ['wav', 'mp3', 'ogg', 'flac', 'm4a', 'wma', 'aac'] }],
    });
    if (typeof selected === 'string') return selected;
    return null;
  },

  async windowMinimize(): Promise<void> {
    if (!isTauriEnv()) return;
    await getCurrentWindow().minimize();
  },

  async windowToggleMaximize(): Promise<void> {
    if (!isTauriEnv()) return;
    await getCurrentWindow().toggleMaximize();
  },

  async windowClose(): Promise<void> {
    if (!isTauriEnv()) return;
    await getCurrentWindow().close();
  },
  async windowReveal(): Promise<void> {
    if (!isTauriEnv()) return;
    const window = getCurrentWindow();
    await window.unminimize();
    await window.show();
    await window.setFocus();
  },
  async windowDestroy(): Promise<void> {
    if (!isTauriEnv()) return;
    await getCurrentWindow().destroy();
  },
  async beforeWindowClose(close: () => Promise<void>): Promise<UnlistenFn> {
    if (!isTauriEnv()) return () => {};
    return getCurrentWindow().onCloseRequested(async (event) => {
      event.preventDefault();
      await close();
    });
  },
};
