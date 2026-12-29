import React, { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from 'react';
import { listenEvent, tauriApi } from '../lib/tauri';
import { getTranslations, type Translations } from '../lib/i18n';
import type {
  AppTab,
  ConfirmState,
  DemoOpenOrderPayload,
  DevicePrompt,
  Language,
  LogEntry,
  Order,
  OrderActionErrorPayload,
  SetupErrorPayload,
  StateChangedPayload,
  ToastItem,
  UpdateStatus,
  View,
} from '../types/trackbridge';

const EMPTY_VIEW: View = {
  prefs: {
    language: 'ru',
    blockDuplicates: true,
    blockExplicit: false,
    maxTrackMinutes: 0,
    viewerTrackLimit: 3,
    viewerWindowMinutes: 30,
    blockedTracks: '',
    blockedArtists: '',
    votingEnabled: true,
    skipAutomatic: false,
    skipManualVotes: 5,
    trackChoiceMinutes: 15,
    requestSoundEnabled: true,
    requestSoundVolume: 25,
    requestSoundName: '',
    autoHidePlayed: false,
    notifyQueued: false,
  },
  orders: [],
  rewards: [],
  running: false,
  connected: false,
  device: '',
  player: null,
  viewers: null,
  votes: 0,
  threshold: 0,
  account: [false, false],
  readiness: {
    twitch: 'Unchecked',
    spotify: 'Unchecked',
    reward: 'Unchecked',
    player: 'Unchecked',
  },
  demo: false,
};

/**
 * Reviewable statuses ("needs_track" | "uncertain" | "manual") are shown
 * regardless of `historyHidden`, matching Rust backend parity.
 */
export function isOrderReviewable(order: Order): boolean {
  return order.status === 'needs_track' || order.status === 'uncertain' || order.status === 'manual';
}

/**
 * Computes deadline Unix timestamp (in seconds) for `needs_track` auto-refund timer.
 * Returns `null` when timer is disabled (`trackChoiceMinutes === 0`) or `choiceSince` absent.
 */
export function getOrderDeadlineSec(order: Order, trackChoiceMinutes: number | undefined): number | null {
  const mins = trackChoiceMinutes ?? 15;
  if (mins <= 0) return null;
  if (typeof order.choiceSince !== 'number' || !Number.isFinite(order.choiceSince) || order.choiceSince <= 0) {
    return null;
  }
  const sinceSec = order.choiceSince > 1e12 ? Math.floor(order.choiceSince / 1000) : Math.floor(order.choiceSince);
  return sinceSec + mins * 60;
}

interface AppContextValue {
  view: View;
  pendingCount: number;
  hydrated: boolean;
  appVersion: string;
  lang: Language;
  t: Translations;
  activeTab: AppTab;
  setActiveTab: (tab: AppTab) => void;
  logs: LogEntry[];
  clearLogs: () => Promise<void>;
  journalOpen: boolean;
  setJournalOpen: (open: boolean) => void;
  devicePrompt: DevicePrompt | null;
  setupError: string | null;
  clearSetupError: () => void;
  orderErrors: Record<string, string>;
  clearOrderError: (orderId: string) => void;
  focusedReviewOrderId: string | null;
  setFocusedReviewOrderId: (id: string | null) => void;
  updateStatus: UpdateStatus;
  checkUpdates: () => Promise<void>;
  confirm: ConfirmState | null;
  requestConfirm: (cfg: ConfirmState) => void;
  closeConfirm: () => void;
  toasts: ToastItem[];
  pushToast: (message: string, variant?: ToastItem['variant']) => void;
  reviewOrders: Order[];
  nowSec: number;
  interpolatedProgressMs: number;
  toggleLanguage: () => Promise<void>;
}

const AppContext = createContext<AppContextValue | null>(null);

export const AppProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const [view, setView] = useState<View>(EMPTY_VIEW);
  const [pendingCount, setPendingCount] = useState(0);
  const [hydrated, setHydrated] = useState(false);
  const [appVersion, setAppVersion] = useState('1.16.0');
  const [activeTab, setActiveTab] = useState<AppTab>('live');
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [journalOpen, setJournalOpen] = useState(false);
  const [devicePrompt, setDevicePrompt] = useState<DevicePrompt | null>(null);
  const [setupError, setSetupError] = useState<string | null>(null);
  const [orderErrors, setOrderErrors] = useState<Record<string, string>>({});
  const [focusedReviewOrderId, setFocusedReviewOrderId] = useState<string | null>(null);
  const [updateStatus, setUpdateStatus] = useState<UpdateStatus>({
    checking: false,
    ready: false,
    error: null,
  });
  const [confirm, setConfirm] = useState<ConfirmState | null>(null);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const [nowSec, setNowSec] = useState<number>(() => Math.floor(Date.now() / 1000));
  const [interpolatedProgressMs, setInterpolatedProgressMs] = useState<number>(0);

  const playerAnchorRef = useRef<{ baseMs: number; syncedAt: number; playing: boolean; durMs: number }>({
    baseMs: 0,
    syncedAt: Date.now(),
    playing: false,
    durMs: 0,
  });

  const manualUpdateCheckRef = useRef(false);
  const tRef = useRef<Translations>(getTranslations('ru'));

  const lang: Language = view.prefs.language === 'en' ? 'en' : 'ru';
  const t = useMemo(() => getTranslations(lang), [lang]);

  useEffect(() => {
    tRef.current = t;
  }, [t]);

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  const pushToast = useCallback((message: string, variant: ToastItem['variant'] = 'success') => {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    setToasts((prev) => [...prev.slice(-2), { id, message, variant }]);
    window.setTimeout(() => {
      setToasts((prev) => prev.filter((item) => item.id !== id));
    }, 4200);
  }, []);

  // Resync playback progress anchor whenever backend player state updates
  useEffect(() => {
    const baseMs = view.player?.progress_ms ?? 0;
    const playing = Boolean(view.player?.is_playing);
    const durMs = view.player?.item?.duration_ms ?? 0;
    playerAnchorRef.current = { baseMs, syncedAt: Date.now(), playing, durMs };
    setInterpolatedProgressMs(baseMs);
  }, [
    view.player?.progress_ms,
    view.player?.is_playing,
    view.player?.item?.uri,
    view.player?.item?.duration_ms,
  ]);

  // 1s ticker for countdown timers & smooth local playback progress interpolation
  useEffect(() => {
    const timer = window.setInterval(() => {
      setNowSec(Math.floor(Date.now() / 1000));
      const anchor = playerAnchorRef.current;
      if (anchor.playing && anchor.durMs > 0) {
        const elapsed = Date.now() - anchor.syncedAt;
        setInterpolatedProgressMs(Math.min(anchor.durMs, anchor.baseMs + elapsed));
      }
    }, 1000);
    return () => window.clearInterval(timer);
  }, []);

  // Hydrate initial state and subscribe to all 7 Rust events
  useEffect(() => {
    let active = true;
    const unlisteners: Array<() => void> = [];

    const setup = async () => {
      const register = async <T,>(event: string, fn: (payload: T) => void) => {
        const unlisten = await listenEvent<T>(event, (p) => {
          if (active) fn(p);
        });
        if (!active) {
          unlisten();
        } else {
          unlisteners.push(unlisten);
        }
      };

      await Promise.all([
        register<StateChangedPayload>('state:changed', (payload) => {
          const { pendingCount: nextPending, ...nextView } = payload;
          setView(nextView);
          setPendingCount(typeof nextPending === 'number' ? nextPending : 0);
          if (nextView.demo) {
            setActiveTab('live');
          }
        }),
        register<LogEntry>('log:entry', (entry) => {
          setLogs((prev) => [...prev.slice(-1999), entry]);
        }),
        register<SetupErrorPayload>('setup:error', (payload) => {
          setSetupError(payload.message);
          pushToast(payload.message, 'danger');
        }),
        register<OrderActionErrorPayload>('order:action-error', (payload) => {
          setOrderErrors((prev) => ({ ...prev, [payload.orderId]: payload.message }));
          pushToast(payload.message, 'danger');
        }),
        register<DemoOpenOrderPayload>('demo:open-order', (payload) => {
          setActiveTab('live');
          setFocusedReviewOrderId(payload.orderId);
        }),
        register<DevicePrompt | null>('auth:device-prompt', (payload) => {
          setDevicePrompt(payload);
        }),
        register<UpdateStatus>('update:status', (payload) => {
          setUpdateStatus(payload);
          if (!payload.checking && manualUpdateCheckRef.current) {
            manualUpdateCheckRef.current = false;
            if (payload.error) {
              pushToast(payload.error, 'danger');
            } else if (payload.ready) {
              pushToast(tRef.current.toasts.updateReady, 'success');
            } else {
              pushToast(tRef.current.toasts.updateUpToDate, 'info');
            }
          }
        }),
      ]);

      try {
        const snap = await tauriApi.getState();
        if (!active) return;
        setView(snap.view);
        setPendingCount(snap.pendingCount ?? 0);
        setAppVersion(snap.appVersion || '1.16.0');
        setLogs(snap.logs ?? []);
        setDevicePrompt(snap.devicePrompt ?? null);
        setUpdateStatus({
          checking: Boolean(snap.updateChecking),
          ready: Boolean(snap.updateReady),
          error: snap.updateError ?? null,
        });
        setHydrated(true);
      } catch (err) {
        if (active) {
          setHydrated(true);
          pushToast(String(err), 'danger');
        }
      }
    };

    void setup();

    return () => {
      active = false;
      for (const fn of unlisteners) fn();
    };
  }, [pushToast]);

  const reviewOrders = useMemo(() => view.orders.filter(isOrderReviewable), [view.orders]);

  useEffect(() => {
    if (
      focusedReviewOrderId &&
      !reviewOrders.some((o) => o.id === focusedReviewOrderId)
    ) {
      setFocusedReviewOrderId(null);
    }
  }, [focusedReviewOrderId, reviewOrders]);

  const clearLogs = useCallback(async () => {
    try {
      await tauriApi.clearLogs();
      setLogs([]);
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  }, [pushToast]);

  const checkUpdates = useCallback(async () => {
    manualUpdateCheckRef.current = true;
    setUpdateStatus((prev) => ({ ...prev, checking: true, error: null }));
    try {
      const res = await tauriApi.checkUpdates();
      setUpdateStatus(res);
      if (!res.checking && manualUpdateCheckRef.current) {
        manualUpdateCheckRef.current = false;
        if (res.error) {
          pushToast(res.error, 'danger');
        } else if (res.ready) {
          pushToast(tRef.current.toasts.updateReady, 'success');
        } else {
          pushToast(tRef.current.toasts.updateUpToDate, 'info');
        }
      }
    } catch (err) {
      manualUpdateCheckRef.current = false;
      setUpdateStatus((prev) => ({ ...prev, checking: false, error: String(err) }));
      pushToast(String(err), 'danger');
    }
  }, [pushToast]);

  const toggleLanguage = useCallback(async () => {
    const nextLang: Language = lang === 'ru' ? 'en' : 'ru';
    try {
      await tauriApi.setPrefs({ language: nextLang });
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  }, [lang, pushToast]);

  const clearSetupError = useCallback(() => setSetupError(null), []);
  const clearOrderError = useCallback((orderId: string) => {
    setOrderErrors((prev) => {
      if (!(orderId in prev)) return prev;
      const copy = { ...prev };
      delete copy[orderId];
      return copy;
    });
  }, []);

  const requestConfirm = useCallback((cfg: ConfirmState) => setConfirm(cfg), []);
  const closeConfirm = useCallback(() => setConfirm(null), []);

  const value = useMemo<AppContextValue>(
    () => ({
      view,
      pendingCount,
      hydrated,
      appVersion,
      lang,
      t,
      activeTab,
      setActiveTab,
      logs,
      clearLogs,
      journalOpen,
      setJournalOpen,
      devicePrompt,
      setupError,
      clearSetupError,
      orderErrors,
      clearOrderError,
      focusedReviewOrderId,
      setFocusedReviewOrderId,
      updateStatus,
      checkUpdates,
      confirm,
      requestConfirm,
      closeConfirm,
      toasts,
      pushToast,
      reviewOrders,
      nowSec,
      interpolatedProgressMs,
      toggleLanguage,
    }),
    [
      view,
      pendingCount,
      hydrated,
      appVersion,
      lang,
      t,
      activeTab,
      logs,
      clearLogs,
      journalOpen,
      devicePrompt,
      setupError,
      clearSetupError,
      orderErrors,
      clearOrderError,
      focusedReviewOrderId,
      updateStatus,
      checkUpdates,
      confirm,
      requestConfirm,
      closeConfirm,
      toasts,
      pushToast,
      reviewOrders,
      nowSec,
      interpolatedProgressMs,
      toggleLanguage,
    ]
  );

  return <AppContext.Provider value={value}>{children}</AppContext.Provider>;
};

export function useApp(): AppContextValue {
  const ctx = useContext(AppContext);
  if (!ctx) throw new Error('useApp must be used inside AppProvider');
  return ctx;
}
