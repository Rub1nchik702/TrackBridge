import React, { useMemo, useRef, useState } from 'react';
import { MonitorSpeaker, Play, RotateCcw, SkipForward, Square, Users } from 'lucide-react';
import { ReviewStrip } from '../components/ReviewStrip';
import {
  FALLBACK_COVER_URI,
  formatMs,
  formatOrderTime,
  formatSec,
  localizeNote,
} from '../lib/format';
import { tauriApi } from '../lib/tauri';
import { getOrderDeadlineSec, isOrderReviewable, useApp } from '../store/appStore';
import type { Order } from '../types/trackbridge';

type FilterOption =
  | 'all'
  | 'needs_review'
  | 'done'
  | 'played'
  | 'pending'
  | 'sending'
  | 'queued'
  | 'reject'
  | 'canceled';

export const LiveDeskView: React.FC = () => {
  const {
    view,
    lang,
    t,
    nowSec,
    interpolatedProgressMs,
    setFocusedReviewOrderId,
    pushToast,
  } = useApp();

  const [search, setSearch] = useState('');
  const [statusFilter, setStatusFilter] = useState<FilterOption>('all');
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const searchRef = useRef<HTMLInputElement | null>(null);

  const playerItem = view.player?.item ?? null;
  const coverUrl =
    playerItem?.album?.images?.[0]?.url ||
    playerItem?.album?.images?.[1]?.url ||
    FALLBACK_COVER_URI;
  const trackName = playerItem?.name || t.live.idleTitle;
  const trackArtist =
    playerItem?.artists?.map((a) => a.name).join(', ') || '';
  const trackAlbum = playerItem?.album?.name || '';
  const durationMs = playerItem?.duration_ms ?? 0;
  const progressPct =
    durationMs > 0 ? Math.min(100, (interpolatedProgressMs / durationMs) * 100) : 0;

  // Match active Spotify track to its viewer requester if present in orders
  const currentRequester = useMemo(() => {
    const activeUri = playerItem?.uri;
    if (!activeUri) return null;
    const match = view.orders.find(
      (o) =>
        !o.historyHidden &&
        (o.uri === activeUri || o.input.includes(activeUri.replace('spotify:track:', '')))
    );
    return match?.user ?? null;
  }, [playerItem?.uri, view.orders]);

  const activeDeviceLabel =
    view.player?.device?.name || view.device || t.live.noDevice;

  // Compute visible queue/history rows + cumulative ETA (reviewable orders always visible!)
  const visibleOrders = useMemo(
    () => view.orders.filter((o) => !o.historyHidden || isOrderReviewable(o)),
    [view.orders]
  );

  const queueMetrics = useMemo(() => {
    const remainingNowMs = Math.max(0, durationMs - interpolatedProgressMs);
    let offsetMs = remainingNowMs;
    let totalQueuedMs = 0;
    let activeCount = 0;

    const withEta = visibleOrders.map((order) => {
      const isQueued = order.status === 'done' && !order.played;
      const isPending =
        order.status === 'pending' ||
        order.status === 'sending' ||
        order.status === 'queued';
      let eta = '—';
      if (isQueued || isPending) {
        activeCount += 1;
        eta = `+${formatMs(offsetMs)}`;
        const dur = order.trackDurationMs ?? 210000;
        offsetMs += dur;
        totalQueuedMs += dur;
      }
      return { order, eta };
    });

    const q = search.trim().toLowerCase();
    const filtered = withEta.filter(({ order }) => {
      if (statusFilter !== 'all') {
        if (statusFilter === 'needs_review') {
          if (!isOrderReviewable(order)) return false;
        } else if (statusFilter === 'played') {
          if (!order.played) return false;
        } else if (statusFilter === 'done') {
          if (order.status !== 'done' || order.played) return false;
        } else if (order.status !== statusFilter) {
          return false;
        }
      }
      if (!q) return true;
      return (
        (order.user || '').toLowerCase().includes(q) ||
        (order.trackTitle || '').toLowerCase().includes(q) ||
        (order.trackArtist || '').toLowerCase().includes(q) ||
        (order.input || '').toLowerCase().includes(q)
      );
    });

    return { rows: filtered, totalQueuedMs, activeCount };
  }, [visibleOrders, durationMs, interpolatedProgressMs, search, statusFilter]);

  const selectedSet = useMemo(() => new Set(selectedIds), [selectedIds]);
  const validSelectedIds = useMemo(
    () => queueMetrics.rows.filter((r) => selectedSet.has(r.order.id)).map((r) => r.order.id),
    [queueMetrics.rows, selectedSet]
  );

  const handleToggleReception = async () => {
    try {
      if (view.running) {
        await tauriApi.stopReception();
      } else {
        await tauriApi.startReception();
      }
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const handleEnterDemo = async () => {
    try {
      await tauriApi.enterDemo();
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const handleHideSelected = async () => {
    if (validSelectedIds.length === 0) return;
    try {
      await tauriApi.hideOrders(validSelectedIds);
      setSelectedIds([]);
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const handleClearPlayed = async () => {
    try {
      await tauriApi.clearPlayed();
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const toggleRowSelect = (id: string) => {
    setSelectedIds((prev) =>
      prev.includes(id) ? prev.filter((item) => item !== id) : [...prev, id]
    );
  };

  const getOrderPill = (order: Order): { label: string; cls: string } => {
    if (order.played) {
      return {
        label: t.orderStatus.played,
        cls: 'bg-[rgba(246,243,238,0.07)] text-ink-muted',
      };
    }
    switch (order.status) {
      case 'done':
        return {
          label: t.orderStatus.done,
          cls: 'bg-[rgba(34,211,111,0.13)] text-accent',
        };
      case 'needs_track': {
        const dl = getOrderDeadlineSec(order, view.prefs.trackChoiceMinutes);
        const rem = dl != null ? Math.max(0, dl - nowSec) : null;
        return {
          label:
            rem != null
              ? `${t.orderStatus.needs_track} · ${formatSec(rem)}`
              : t.orderStatus.needs_track,
          cls: 'bg-[var(--state-warn-soft)] text-warn',
        };
      }
      case 'uncertain':
      case 'manual':
        return {
          label: t.orderStatus.uncertain,
          cls: 'bg-[var(--state-warn-soft)] text-warn',
        };
      case 'reject':
      case 'canceled':
        return {
          label: order.status === 'reject' ? t.orderStatus.reject : t.orderStatus.canceled,
          cls: 'bg-[var(--state-danger-soft)] text-danger',
        };
      default:
        return {
          label: t.orderStatus[order.status] || order.status,
          cls: 'bg-[rgba(246,243,238,0.08)] text-ink-muted',
        };
    }
  };

  const votingEnabled = Boolean(view.prefs.votingEnabled);
  const voteThreshold = view.threshold > 0 ? view.threshold : (view.prefs.skipManualVotes ?? 5);
  const votePct =
    voteThreshold > 0 ? Math.min(100, Math.round((view.votes / voteThreshold) * 100)) : 0;

  return (
    <div className="mx-auto flex w-full max-w-[1160px] flex-1 min-h-0 flex-col gap-[var(--band-gap)] px-[var(--shell-pad-x)] py-[var(--shell-pad-y)]">
      {/* DEMO MODE SANDBOX BAR */}
      {view.demo && (
        <div className="shrink-0 flex flex-wrap items-center justify-between gap-2 rounded-card border border-[var(--state-warn-border)] bg-[var(--state-warn-soft)] px-3.5 py-2 text-[12px] text-[#FDE6B8]">
          <span className="truncate">
            <strong className="mr-1.5 text-warn">DEMO</strong>
            {t.live.demoBanner}
          </span>
          <div className="flex shrink-0 items-center gap-1.5">
            <button
              type="button"
              onClick={() => void tauriApi.runDemo('success')}
              className="tb-btn h-6 px-2.5 text-[11.5px]"
            >
              + {t.live.demoSuccess}
            </button>
            <button
              type="button"
              onClick={() => void tauriApi.runDemo('refund')}
              className="tb-btn h-6 px-2.5 text-[11.5px]"
            >
              + {t.live.demoRefund}
            </button>
            <button
              type="button"
              onClick={() => void tauriApi.runDemo('choose_track')}
              className="tb-btn tb-btn-warn h-6 px-2.5 text-[11.5px]"
            >
              + {t.live.demoChoose}
            </button>
          </div>
        </div>
      )}

      {/* BAND 1 — HERO NOW PLAYING STAGE */}
      <section
        aria-label={t.live.nowPlaying}
        className="tb-glass shrink-0 flex items-center gap-5 rounded-card border border-veil px-5 py-3.5"
      >
        <img
          src={coverUrl}
          alt={trackName}
          onError={(e) => {
            e.currentTarget.src = FALLBACK_COVER_URI;
          }}
          className="h-[116px] w-[116px] shrink-0 rounded-tile border border-[rgba(255,255,255,0.12)] object-cover shadow-[0_14px_36px_rgba(0,0,0,0.56)]"
        />

        <div className="min-w-0 flex-1 flex flex-col gap-2">
          {/* Top metadata + Primary Live Control */}
          <div className="flex items-center justify-between gap-3">
            <div className="flex min-w-0 items-center gap-2 text-[12px] text-ink-muted">
              <span className="shrink-0 font-medium">{t.live.nowPlaying}</span>
              {currentRequester && (
                <>
                  <span>·</span>
                  <span className="shrink-0">{t.live.requestedBy}</span>
                  <span className="inline-flex h-[21px] max-w-[140px] items-center truncate rounded-full bg-[rgba(246,243,238,0.09)] px-2.5 text-[11.5px] font-medium text-ink">
                    {currentRequester}
                  </span>
                </>
              )}
              <span className="inline-flex h-[21px] max-w-[180px] items-center gap-1.5 truncate rounded-full border border-veil bg-[rgba(14,13,17,0.55)] px-2.5 text-[11px] text-ink-muted">
                <MonitorSpeaker className="h-3 w-3 shrink-0 text-accent" />
                <span className="truncate">{activeDeviceLabel}</span>
              </span>
            </div>

            <div className="flex shrink-0 items-center gap-2">
              {!view.running && !view.demo && (
                <button
                  type="button"
                  onClick={() => void handleEnterDemo()}
                  className="tb-btn h-7 px-3 text-[12px]"
                >
                  {t.live.demo}
                </button>
              )}
              {!view.demo && (
                <button
                  type="button"
                  onClick={() => void handleToggleReception()}
                  className={[
                    'tb-btn h-7 px-3.5 text-[12px]',
                    view.running ? 'tb-btn-primary' : '',
                  ].join(' ')}
                >
                  {view.running ? (
                    <>
                      <Square className="h-3 w-3 fill-current" />
                      <span>
                        {view.connected ? t.live.liveOnAir : t.live.connecting} · {t.live.stop}
                      </span>
                    </>
                  ) : (
                    <>
                      <Play className="h-3 w-3 fill-current text-accent" />
                      <span>{t.live.start}</span>
                    </>
                  )}
                </button>
              )}
            </div>
          </div>

          {/* Track Title + Artist · Album */}
          <div className="min-w-0">
            <h1 className="truncate text-[21px] font-bold leading-tight tracking-[-0.025em] text-ink">
              {trackName}
            </h1>
            <p className="mt-0.5 truncate text-[13px] text-ink-muted">
              {playerItem
                ? `${trackArtist}${trackAlbum ? ` · ${trackAlbum}` : ''}`
                : t.live.idleSubtitle}
            </p>
          </div>

          {/* Locally-interpolated 1s progress bar */}
          <div className="flex items-center gap-2.5">
            <span className="tb-mono text-[11.5px] text-ink-muted">
              {formatMs(interpolatedProgressMs)}
            </span>
            <div className="h-[5px] flex-1 overflow-hidden rounded-full bg-[rgba(246,243,238,0.14)]">
              <div
                className="h-full rounded-full bg-ink transition-[width] duration-300 ease-linear motion-reduce:transition-none"
                style={{ width: `${progressPct.toFixed(2)}%` }}
              />
            </div>
            <span className="tb-mono text-[11.5px] text-ink-muted">{formatMs(durationMs)}</span>
          </div>

          {/* Bottom row: !skip meter + viewers + transport buttons */}
          <div className="flex items-center justify-between gap-3">
            <div className="flex items-center gap-2">
              <div className="inline-flex h-[28px] items-center gap-2 rounded-full border border-veil bg-[rgba(14,13,17,0.65)] px-3 text-[12px]">
                <span className="tb-mono text-ink-muted">!skip</span>
                {votingEnabled ? (
                  view.threshold === 0 && view.prefs.skipAutomatic && view.votes === 0 ? (
                    <span className="text-[11.5px] text-ink-muted">{t.live.firstVoteSets}</span>
                  ) : (
                    <>
                      <span className="tb-mono font-bold text-ink">
                        {view.votes} / {voteThreshold}
                      </span>
                      <div className="h-[5px] w-16 overflow-hidden rounded-full bg-[rgba(246,243,238,0.14)]">
                        <div
                          className="h-full rounded-full bg-warn transition-[width] duration-150 ease-ui-out"
                          style={{ width: `${votePct}%` }}
                        />
                      </div>
                    </>
                  )
                ) : (
                  <span className="text-[11.5px] text-ink-muted">{t.live.votingDisabled}</span>
                )}
              </div>

              {view.viewers != null && (
                <span className="tb-mono inline-flex h-[28px] items-center gap-1.5 rounded-full border border-veil bg-[rgba(14,13,17,0.5)] px-2.5 text-[11.5px] text-ink-muted">
                  <Users className="h-3 w-3" />
                  <span>{view.viewers}</span>
                </span>
              )}
            </div>

            <div className="flex items-center gap-2">
              <button
                type="button"
                disabled={!view.running || view.demo}
                onClick={() =>
                  void tauriApi.skipTrack().catch((err) => pushToast(String(err), 'danger'))
                }
                className="tb-btn h-7 px-3 text-[12px]"
              >
                <SkipForward className="h-3.5 w-3.5" />
                <span>{t.live.skip}</span>
              </button>
              <button
                type="button"
                disabled={!view.running || view.demo || view.votes === 0}
                onClick={() =>
                  void tauriApi.resetVotes().catch((err) => pushToast(String(err), 'danger'))
                }
                className="tb-btn h-7 px-3 text-[12px]"
              >
                <RotateCcw className="h-3.5 w-3.5" />
                <span>{t.live.resetVotes}</span>
              </button>
            </div>
          </div>
        </div>
      </section>

      {/* BAND 2 — AUTO-COLLAPSING 5-CANDIDATE REVIEW STRIP */}
      <ReviewStrip />

      {/* BAND 3 — UP NEXT / QUEUE & HISTORY (Internal list scroll ONLY!) */}
      <section
        aria-label={t.live.upNext}
        className="flex flex-1 min-h-0 flex-col overflow-hidden rounded-card border border-veil bg-stage"
      >
        <div className="shrink-0 flex flex-wrap items-center justify-between gap-2.5 border-b border-veil px-4 py-2.5">
          <div className="flex items-center gap-2.5">
            <h2 className="text-[13.5px] font-semibold text-ink">{t.live.upNext}</h2>
            <span className="tb-mono text-[12px] text-ink-muted">
              {queueMetrics.activeCount} · {formatMs(queueMetrics.totalQueuedMs)}
            </span>
            {view.prefs.blockDuplicates && (
              <span className="inline-flex h-[21px] items-center rounded-[6px] bg-[rgba(34,211,111,0.12)] px-2 text-[11px] font-semibold text-accent">
                {t.live.dupGuardOn}
              </span>
            )}
          </div>

          <div className="flex items-center gap-2">
            <input
              ref={searchRef}
              id="tb-queue-search"
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder={t.live.searchPlaceholder}
              className="tb-input h-7 w-[236px] rounded-full px-3 text-[12px]"
            />

            <select
              value={statusFilter}
              onChange={(e) => setStatusFilter(e.target.value as FilterOption)}
              aria-label="Status filter"
              className="tb-input h-7 cursor-pointer rounded-full px-2.5 text-[12px]"
            >
              <option value="all">{t.live.filterAll}</option>
              <option value="needs_review">{t.orderStatus.uncertain}</option>
              <option value="done">{t.orderStatus.done}</option>
              <option value="played">{t.orderStatus.played}</option>
              <option value="pending">{t.orderStatus.pending}</option>
              <option value="sending">{t.orderStatus.sending}</option>
              <option value="queued">{t.orderStatus.queued}</option>
              <option value="reject">{t.orderStatus.reject}</option>
              <option value="canceled">{t.orderStatus.canceled}</option>
            </select>

            {validSelectedIds.length > 0 && (
              <button
                type="button"
                onClick={() => void handleHideSelected()}
                className="tb-btn tb-btn-danger h-7 px-2.5 text-[11.5px]"
              >
                {t.live.hideSelected} ({validSelectedIds.length})
              </button>
            )}

            {!view.demo && (
              <button
                type="button"
                onClick={() => void handleClearPlayed()}
                className="tb-btn h-7 px-2.5 text-[11.5px]"
              >
                {t.live.clearPlayed}
              </button>
            )}
          </div>
        </div>

        {/* Scrollable Queue Rows Container (ONLY internal overflow on Live Desk) */}
        <div className="tb-scroll flex-1 min-h-0 overflow-y-auto">
          {queueMetrics.rows.length === 0 ? (
            <div className="flex h-full min-h-[110px] items-center justify-center px-5 text-center text-[12.5px] text-ink-muted">
              {visibleOrders.length === 0 ? t.live.emptyQueue : t.live.emptyFilter}
            </div>
          ) : (
            queueMetrics.rows.map(({ order, eta }, idx) => {
              const reviewable = isOrderReviewable(order);
              const pill = getOrderPill(order);
              const checked = selectedSet.has(order.id);
              const titleText = order.trackTitle || order.input;
              const subText = [order.trackArtist, order.trackAlbum].filter(Boolean).join(' · ');
              const localizedNote = localizeNote(order.note, lang);

              return (
                <div
                  key={order.id}
                  onClick={() => {
                    if (reviewable) setFocusedReviewOrderId(order.id);
                  }}
                  className={[
                    'tb-queue-row grid grid-cols-[20px_22px_38px_minmax(0,1fr)_auto_108px_58px_48px] items-center gap-3 border-b border-[var(--border-subtle)] px-4 py-2 last:border-b-0',
                    'transition-colors duration-150 ease-ui-out',
                    order.played ? 'opacity-55' : '',
                    reviewable ? 'cursor-pointer' : '',
                  ].join(' ')}
                >
                  <input
                    type="checkbox"
                    checked={checked}
                    onClick={(e) => e.stopPropagation()}
                    onChange={() => toggleRowSelect(order.id)}
                    aria-label={`Select ${titleText}`}
                    className="tb-checkbox"
                  />

                  <span className="tb-mono text-[11.5px] text-ink-subtle">{idx + 1}</span>

                  <img
                    src={order.trackCover || FALLBACK_COVER_URI}
                    alt=""
                    onError={(e) => {
                      e.currentTarget.src = FALLBACK_COVER_URI;
                    }}
                    className="h-[38px] w-[38px] rounded-[7px] border border-[rgba(255,255,255,0.07)] object-cover"
                  />

                  <div className="min-w-0 flex flex-col">
                    <div className="flex items-center gap-1.5">
                      <span className="truncate text-[13px] font-semibold text-ink" title={titleText}>
                        {titleText}
                      </span>
                      {order.trackExplicit && (
                        <span className="tb-mono inline-flex h-[15px] shrink-0 items-center rounded-[3px] bg-[rgba(246,243,238,0.14)] px-1 text-[9.5px] font-bold text-ink">
                          {t.live.explicitTag}
                        </span>
                      )}
                    </div>
                    <span
                      className="truncate text-[11.5px] text-ink-muted"
                      title={localizedNote || subText}
                    >
                      {subText || localizedNote || formatOrderTime(order.time ?? order.created)}
                    </span>
                  </div>

                  <span
                    title={localizedNote || pill.label}
                    className={`tb-mono inline-flex h-[22px] items-center rounded-[6px] px-2 text-[11px] font-semibold ${pill.cls}`}
                  >
                    {pill.label}
                  </span>

                  <span
                    className="inline-flex h-[22px] max-w-[108px] items-center truncate rounded-full bg-[rgba(246,243,238,0.07)] px-2.5 text-[11.5px] text-ink"
                    title={order.user}
                  >
                    {order.user}
                  </span>

                  <span className="tb-mono text-right text-[11.5px] text-ink">{eta}</span>

                  <span className="tb-mono text-right text-[11.5px] text-ink-muted">
                    {order.trackDurationMs
                      ? formatMs(order.trackDurationMs)
                      : formatOrderTime(order.time ?? order.created)}
                  </span>
                </div>
              );
            })
          )}
        </div>
      </section>
    </div>
  );
};
