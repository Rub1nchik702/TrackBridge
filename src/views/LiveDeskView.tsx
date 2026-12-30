import React, { useMemo, useRef, useState } from 'react';
import { Check, MonitorSpeaker, Play, RotateCcw, SkipForward, Square, Users } from 'lucide-react';
import { ReviewStrip } from '../components/ReviewStrip';
import { PlaybackProgress } from '../components/PlaybackProgress';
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

type FilterOption = 'all' | 'played' | 'reject' | 'canceled';

export const LiveDeskView: React.FC = () => {
  const {
    view,
    lang,
    t,
    nowSec,
    pendingCount,
    playbackAnchor,
    interpolatedProgressMs,
    setFocusedReviewOrderId,
    pushToast,
  } = useApp();

  const [history, setHistory] = useState(false);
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

  const currentId = view.queue?.currentId;
  const currentRequester = view.orders.find((order) => order.id === currentId)?.user;
  const activeDeviceLabel = view.player?.device?.name || view.device || t.live.noDevice;
  const limit = view.prefs.queueLimitMinutes ?? 0;

  const queueMetrics = useMemo(() => {
    const waiting = view.queue?.waitingIds ?? view.orders
      .filter((o) => !o.historyHidden && !o.played && ['done', 'queued'].includes(o.status))
      .map((o) => o.id);
    const positions = new Map(waiting.map((id, i) => [id, i + 1]));
    const orders = view.orders.filter((order) => {
      if (isOrderReviewable(order)) return !history;
      if (order.historyHidden || order.id === currentId) return false;
      const archived = order.played || order.status === 'reject' || order.status === 'canceled';
      if (history) return archived;
      return !archived && (positions.has(order.id) || order.status === 'pending' || order.status === 'sending');
    });
    if (history) {
      orders.reverse();
    } else {
      orders.sort((a, b) => (positions.get(a.id) ?? Infinity) - (positions.get(b.id) ?? Infinity));
    }
    const query = search.trim().toLowerCase();
    const remaining = Math.max(0, durationMs - interpolatedProgressMs);
    let offset = remaining;
    const rows = orders.map((order) => {
      const position = positions.get(order.id);
      const eta = position ? `≈${formatMs(offset)}` : '—';
      if (position) offset += order.trackDurationMs || 210000;
      return { order, position, eta };
    }).filter(({ order }) => {
      if (history && statusFilter === 'played' && !order.played) return false;
      if (history && statusFilter !== 'all' && statusFilter !== 'played' && order.status !== statusFilter) {
        return false;
      }
      return !query || [order.user, order.trackTitle, order.trackArtist, order.input]
        .some((value) => value?.toLowerCase().includes(query));
    });
    const elapsed = currentId ? Math.max(0, interpolatedProgressMs - (view.player?.progress_ms ?? 0)) : 0;
    const total = view.queue ? Math.max(0, view.queue.totalMs - elapsed) : offset - remaining;
    return { rows, total, count: waiting.length, empty: orders.length === 0 };
  }, [view, currentId, durationMs, interpolatedProgressMs, history, statusFilter, search]);

  const switchList = (next: boolean) => {
    if (history === next) return;
    setHistory(next);
    setSearch('');
    setStatusFilter('all');
    setSelectedIds([]);
  };

  const changeIntake = (paused: boolean) => {
    void tauriApi.setIntakePaused(paused).catch((err) => pushToast(String(err), 'danger'));
  };

  const selectedSet = useMemo(() => new Set(selectedIds), [selectedIds]);
  const validSelectedIds = useMemo(
    () => queueMetrics.rows.filter((r) => selectedSet.has(r.order.id)).map((r) => r.order.id),
    [queueMetrics.rows, selectedSet]
  );
  const visibleHistoryIds = useMemo(
    () => (history ? queueMetrics.rows.map((r) => r.order.id) : []),
    [history, queueMetrics.rows]
  );
  const allHistorySelected =
    visibleHistoryIds.length > 0 && validSelectedIds.length === visibleHistoryIds.length;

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

  const handleMarkPlayed = async (orderId: string) => {
    try {
      await tauriApi.markPlayed(orderId);
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const handleToggleSelectAll = () => {
    setSelectedIds(allHistorySelected ? [] : visibleHistoryIds);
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
              <span className="inline-flex h-[21px] max-w-[180px] items-center gap-1.5 truncate rounded-full border border-veil bg-[rgba(14,13,17,0.55)] px-2.5 text-[11.5px] text-ink-muted">
                <MonitorSpeaker className="h-3 w-3 shrink-0 text-accent" />
                <span className="truncate">{activeDeviceLabel}</span>
              </span>
            </div>

            <div className="flex shrink-0 items-center gap-2">
              {view.running && !view.demo && (
                <>
                  {view.intake === 'disabled' && (
                    <span className="text-[12px] text-warn">{t.live.intakeDisabled}</span>
                  )}
                  {view.intake === 'unknown' && (
                    <button type="button" disabled={pendingCount > 0}
                      onClick={() => void tauriApi.checkReward().catch((err) => pushToast(String(err), 'danger'))}
                      className="tb-btn tb-btn-warn h-7 px-3 text-[12px]">
                      {t.live.intakeUnknown}
                    </button>
                  )}
                  {view.intake === 'limit' && (
                    <>
                      <span className="text-[12px] text-warn">{t.live.intakeLimit}</span>
                      <button type="button" disabled={pendingCount > 0} onClick={() => changeIntake(true)}
                        className="tb-btn h-7 px-3 text-[12px]">
                        {t.live.keepClosed}
                      </button>
                    </>
                  )}
                  {view.intake === 'manual' && (
                    <span className="text-[12px] text-warn">{t.live.intakeManual}</span>
                  )}
                  {(view.intake === 'open' || view.intake === 'manual') && (
                    <button type="button" disabled={pendingCount > 0}
                      onClick={() => changeIntake(view.intake === 'open')}
                      className="tb-btn h-7 px-3 text-[12px]">
                      {view.intake === 'open' ? t.live.closeRequests : t.live.openRequests}
                    </button>
                  )}
                </>
              )}
              {!view.running && !view.demo && (
                <button type="button" onClick={() => void handleEnterDemo()}
                  className="tb-btn h-7 px-3 text-[12px]">
                  {t.live.demo}
                </button>
              )}
              {!view.demo && (
                <button
                  type="button"
                  disabled={pendingCount > 0}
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

          <PlaybackProgress
            key={playerItem?.uri ?? playerItem?.name}
            anchor={playbackAnchor}
            label={t.live.nowPlaying}
          />

          {/* Bottom row: !skip meter + viewers + transport buttons */}
          <div className="flex items-center justify-between gap-3">
            <div className="flex items-center gap-2">
              <div className="inline-flex h-[28px] items-center gap-2 rounded-full border border-veil bg-[rgba(14,13,17,0.65)] px-3 text-[12px]">
                <span className="font-medium text-ink-muted">!skip</span>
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
                <span className="inline-flex h-[28px] tabular-nums items-center gap-1.5 rounded-full border border-veil bg-[rgba(14,13,17,0.5)] px-2.5 text-[11.5px] text-ink-muted">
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
            <div className="flex items-center rounded-full border border-veil bg-room p-0.5">
              {[false, true].map((archived) => (
                <button key={String(archived)} type="button" aria-pressed={history === archived}
                  onClick={() => switchList(archived)}
                  className={`h-7 rounded-full px-3 text-[12px] font-semibold transition-colors focus-visible:outline-accent ${
                    history === archived ? 'bg-[rgba(246,243,238,0.12)] text-ink' : 'text-ink-muted hover:text-ink'
                  }`}>
                  {archived ? t.live.history : `${t.live.upNext} · ${queueMetrics.count}`}
                </button>
              ))}
            </div>
            {!history && (
              <span title={t.live.timeEstimate}
                className={`text-[12px] font-medium tabular-nums ${view.intake === 'limit' ? 'text-warn' : 'text-ink-muted'}`}>
                ≈{formatMs(queueMetrics.total)}
                {limit > 0 && ` / ${limit} ${t.moderation.minutesUnit}`}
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

            {history && (
              <select value={statusFilter} onChange={(e) => setStatusFilter(e.target.value as FilterOption)}
                aria-label={t.live.filterAll} className="tb-input h-7 cursor-pointer rounded-full px-2 text-[12px]">
                <option value="all">{t.live.filterAll}</option>
                <option value="played">{t.orderStatus.played}</option>
                <option value="reject">{t.orderStatus.reject}</option>
                <option value="canceled">{t.orderStatus.canceled}</option>
              </select>
            )}

            {history && visibleHistoryIds.length > 0 && (
              <button
                type="button"
                onClick={handleToggleSelectAll}
                className="tb-btn h-7 px-2.5 text-[11.5px]"
              >
                {allHistorySelected ? t.live.clearSelection : t.live.selectAll}
              </button>
            )}

            {validSelectedIds.length > 0 && (
              <button
                type="button"
                onClick={() => void handleHideSelected()}
                className="tb-btn tb-btn-danger h-7 px-2.5 text-[11.5px]"
              >
                {t.live.hideSelected} ({validSelectedIds.length})
              </button>
            )}

            {history && !view.demo && validSelectedIds.length === 0 && (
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
        <div key={String(history)} className="tb-scroll flex-1 min-h-0 overflow-y-auto">
          {queueMetrics.rows.length === 0 ? (
            <div className="flex h-full min-h-[110px] items-center justify-center px-5 text-center text-[12.5px] text-ink-muted">
              {queueMetrics.empty ? (history ? t.live.emptyHistory : t.live.emptyQueue) : t.live.emptyFilter}
            </div>
          ) : (
            queueMetrics.rows.map(({ order, eta, position }) => {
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
                    'tb-queue-row grid items-center gap-3 border-b border-[var(--border-subtle)] px-4 py-2 last:border-b-0',
                    history
                      ? 'grid-cols-[20px_38px_minmax(0,1fr)_auto_108px_60px_48px]'
                      : 'grid-cols-[24px_38px_minmax(0,1fr)_auto_108px_64px_48px_28px]',
                    'transition-colors duration-150 ease-ui-out',
                    order.played ? 'opacity-55' : '',
                    reviewable ? 'cursor-pointer' : '',
                  ].join(' ')}
                >
                  {history ? (
                    <input type="checkbox" checked={checked} onChange={() => toggleRowSelect(order.id)}
                      aria-label={titleText} className="tb-checkbox" />
                  ) : (
                    <span className="text-[11.5px] font-medium tabular-nums text-ink-subtle">{position ?? '·'}</span>
                  )}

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
                      <span className="truncate text-[13.5px] font-semibold text-ink" title={titleText}>
                        {titleText}
                      </span>
                      {order.trackExplicit && (
                        <span className="inline-flex h-[15px] shrink-0 items-center rounded-[3px] bg-[rgba(246,243,238,0.14)] px-1 text-[10px] font-bold text-ink">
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
                    className={`inline-flex h-[22px] items-center rounded-[6px] px-2 text-[11.5px] font-semibold tabular-nums ${pill.cls}`}
                  >
                    {pill.label}
                  </span>

                  <span
                    className="inline-flex h-[22px] max-w-[108px] items-center truncate rounded-full bg-[rgba(246,243,238,0.07)] px-2.5 text-[11.5px] text-ink"
                    title={order.user}
                  >
                    {order.user}
                  </span>

                  <span className="tb-mono text-right text-[11.5px] text-ink">
                    {history ? formatOrderTime(order.time ?? order.created) : eta}
                  </span>
                  <span className="tb-mono text-right text-[11.5px] text-ink-muted">
                    {order.trackDurationMs ? formatMs(order.trackDurationMs) : '—'}
                  </span>
                  {!history && (
                    <div className="flex justify-end">
                      {order.status === 'done' && !order.played && (
                        <button
                          type="button"
                          title={t.live.markPlayed}
                          aria-label={`${t.live.markPlayed}: ${titleText}`}
                          onClick={(e) => {
                            e.stopPropagation();
                            void handleMarkPlayed(order.id);
                          }}
                          className="tb-btn h-6 w-6 p-0 text-ink-muted hover:text-ink"
                        >
                          <Check className="h-3.5 w-3.5" />
                        </button>
                      )}
                    </div>
                  )}
                </div>
              );
            })
          )}
        </div>
      </section>
    </div>
  );
};
