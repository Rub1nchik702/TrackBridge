import React, { useCallback, useEffect, useState } from 'react';
import { ChevronLeft, ChevronRight, Copy, Link2, Sparkles } from 'lucide-react';
import {
  extractDomainBadge,
  FALLBACK_COVER_URI,
  formatMs,
  formatSec,
  isValidSpotifyTrackInput,
  localizeNote,
} from '../lib/format';
import { tauriApi } from '../lib/tauri';
import { getOrderDeadlineSec, useApp } from '../store/appStore';

const DEMO_SAMPLE_SPOTIFY_LINK = 'https://open.spotify.com/track/0000000000000000000001';

export const ReviewStrip: React.FC = () => {
  const {
    view,
    lang,
    reviewOrders,
    focusedReviewOrderId,
    setFocusedReviewOrderId,
    orderErrors,
    clearOrderError,
    requestConfirm,
    pushToast,
    copyText,
    nowSec,
    journalOpen,
    devicePrompt,
    confirm,
    t,
  } = useApp();

  const [manualOpen, setManualOpen] = useState(false);
  const [manualInput, setManualInput] = useState('');
  const [submitting, setSubmitting] = useState(false);

  const activeIdx = focusedReviewOrderId
    ? Math.max(
        0,
        reviewOrders.findIndex((o) => o.id === focusedReviewOrderId)
      )
    : 0;
  const activeOrder = reviewOrders[activeIdx] ?? reviewOrders[0] ?? null;

  const wrongChannel =
    Boolean(activeOrder?.broadcaster) &&
    Boolean(view.prefs.broadcaster) &&
    activeOrder?.broadcaster !== view.prefs.broadcaster &&
    !view.demo;

  const handleChooseTrack = useCallback(
    async (orderId: string, trackInput: string) => {
      if (submitting || wrongChannel) return;
      setSubmitting(true);
      clearOrderError(orderId);
      try {
        await tauriApi.chooseTrack(orderId, trackInput);
      } catch (err) {
        pushToast(String(err), 'danger');
      } finally {
        setSubmitting(false);
      }
    },
    [submitting, wrongChannel, clearOrderError, pushToast]
  );

  useEffect(() => {
    setManualOpen(false);
    setManualInput('');
  }, [activeOrder?.id]);

  const isNeedsTrack = activeOrder?.status === 'needs_track';
  const deadlineSec = activeOrder
    ? getOrderDeadlineSec(activeOrder, view.prefs.trackChoiceMinutes)
    : null;
  const remainingSec = deadlineSec != null ? Math.max(0, deadlineSec - nowSec) : null;
  const isExpired =
    Boolean(activeOrder?.choiceTimedOut) || (deadlineSec != null && remainingSec === 0);

  // Keyboard shortcuts [1]-[5] for instant 1-click candidate resolution
  useEffect(() => {
    if (!activeOrder || !isNeedsTrack || journalOpen || devicePrompt || confirm || isExpired) return;
    const candidates = activeOrder.candidates ?? [];
    if (candidates.length === 0) return;

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === 'INPUT' ||
          target.tagName === 'TEXTAREA' ||
          target.tagName === 'SELECT' ||
          target.isContentEditable)
      ) {
        return;
      }
      const n = Number(e.key);
      if (Number.isInteger(n) && n >= 1 && n <= Math.min(5, candidates.length)) {
        e.preventDefault();
        const cand = candidates[n - 1];
        if (cand && !submitting) {
          void handleChooseTrack(activeOrder.id, cand.uri);
        }
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [activeOrder, isNeedsTrack, journalOpen, devicePrompt, confirm, isExpired, submitting, handleChooseTrack]);

  if (!activeOrder) return null;

  const candidates = isNeedsTrack ? (activeOrder.candidates ?? []).slice(0, 5) : [];
  const isUrgent = remainingSec != null && remainingSec <= 120;
  const localizedNote = localizeNote(activeOrder.note, lang);

  const canMarkAlreadyAdded =
    (activeOrder.status === 'uncertain' || activeOrder.status === 'manual') &&
    !activeOrder.choiceTimedOut &&
    !wrongChannel;

  const inlineError = orderErrors[activeOrder.id];

  const handleRefundClick = () => {
    if (submitting) return;
    requestConfirm({
      title: t.modals.confirmRefundTitle,
      body: `${activeOrder.user} · ${activeOrder.trackTitle || activeOrder.input}\n${t.modals.confirmRefundBody}`,
      confirmLabel: t.modals.confirmRefundAction,
      variant: 'danger',
      onConfirm: async () => {
        clearOrderError(activeOrder.id);
        await tauriApi.resolveOrder(activeOrder.id, false);
      },
    });
  };

  const handleAlreadyAddedClick = () => {
    if (submitting || !canMarkAlreadyAdded) return;
    requestConfirm({
      title: t.modals.confirmAddedTitle,
      body: `${activeOrder.user} · ${activeOrder.trackTitle || activeOrder.input}\n${t.modals.confirmAddedBody}`,
      confirmLabel: t.modals.confirmAddedAction,
      variant: 'primary',
      onConfirm: async () => {
        clearOrderError(activeOrder.id);
        await tauriApi.resolveOrder(activeOrder.id, true);
      },
    });
  };

  const handleCopySource = () => {
    void copyText(activeOrder.input);
  };

  const handleStepOrder = (delta: number) => {
    if (reviewOrders.length <= 1) return;
    const nextIdx = (activeIdx + delta + reviewOrders.length) % reviewOrders.length;
    setFocusedReviewOrderId(reviewOrders[nextIdx].id);
  };

  const manualValid = isValidSpotifyTrackInput(manualInput);

  return (
    <section
      aria-label="Priority 5-Candidate Review Strip"
      className="shrink-0 flex flex-col gap-2.5 rounded-card border border-veil border-l-[3px] border-l-warn bg-stage px-4 py-3"
    >
      {/* Top Bar: Requester, Query, Source Link, Timer, Actions */}
      <div className="flex items-center justify-between gap-3">
        <div className="min-w-0 flex-1 flex flex-col gap-0.5">
          <div className="flex flex-wrap items-center gap-2 text-[12px] text-ink-muted">
            <span className="font-bold text-warn">
              {isNeedsTrack ? t.live.pickTitle : t.orderStatus.uncertain} ({activeIdx + 1} /{' '}
              {reviewOrders.length})
            </span>

            {reviewOrders.length > 1 && (
              <span className="inline-flex items-center gap-0.5">
                <button
                  type="button"
                  onClick={() => handleStepOrder(-1)}
                  className="tb-btn h-5 w-5 p-0 text-ink-muted"
                  aria-label="Previous review"
                >
                  <ChevronLeft className="h-3.5 w-3.5" />
                </button>
                <button
                  type="button"
                  onClick={() => handleStepOrder(1)}
                  className="tb-btn h-5 w-5 p-0 text-ink-muted"
                  aria-label="Next review"
                >
                  <ChevronRight className="h-3.5 w-3.5" />
                </button>
              </span>
            )}

            <span>·</span>
            <span className="font-semibold text-ink">{activeOrder.user}</span>

            <button
              type="button"
              onClick={handleCopySource}
              title={activeOrder.input}
              className="tb-btn h-[21px] gap-1 px-2 text-[11.5px] text-ink-muted"
            >
              <Copy className="h-3 w-3" />
              <span>{extractDomainBadge(activeOrder.input) || t.live.sourceLink}</span>
            </button>

            {isNeedsTrack && (
              <button
                type="button"
                onClick={() => setManualOpen((prev) => !prev)}
                className={[
                  'tb-btn h-[21px] gap-1 px-2 text-[11.5px]',
                  manualOpen ? 'border-accent text-accent' : 'text-ink-muted',
                ].join(' ')}
              >
                <Link2 className="h-3 w-3" />
                <span>{t.live.manualLinkToggle}</span>
              </button>
            )}
          </div>

          <div className="flex items-baseline gap-3">
            <span
              className="truncate text-[14px] font-semibold text-ink"
              title={activeOrder.trackTitle || activeOrder.input}
            >
              {activeOrder.trackTitle || activeOrder.input}
            </span>
            {isNeedsTrack && !view.demo && (
              <span className="shrink-0 text-[11.5px] text-ink-muted">{t.live.rememberChoiceHint}</span>
            )}
          </div>
        </div>

        <div className="flex shrink-0 items-center gap-2">
          {/* Auto-Refund Countdown Pill */}
          {(isNeedsTrack || deadlineSec != null || activeOrder.choiceTimedOut) && (
            <span
              className={[
                'inline-flex h-[28px] items-center rounded-full border px-2.5 text-[12px] font-medium tabular-nums',
                isExpired || isUrgent
                  ? 'border-[var(--state-danger-border)] bg-[var(--state-danger-soft)] text-danger'
                  : 'border-[var(--state-warn-border)] bg-[var(--state-warn-soft)] text-warn',
              ].join(' ')}
            >
              {deadlineSec == null
                ? activeOrder.choiceTimedOut
                  ? t.live.timerExpired
                  : t.live.timerOff
                : isExpired
                  ? t.live.timerExpired
                  : `${t.live.autoRefund} ${formatSec(remainingSec ?? 0)}`}
            </span>
          )}

          {canMarkAlreadyAdded && (
            <button
              type="button"
              disabled={submitting}
              onClick={handleAlreadyAddedClick}
              className="tb-btn h-[28px] px-3 text-[12px]"
            >
              {t.live.alreadyAddedBtn}
            </button>
          )}

          <button
            type="button"
            disabled={submitting || wrongChannel}
            onClick={handleRefundClick}
            className="tb-btn tb-btn-danger h-[28px] px-3 text-[12px]"
          >
            {t.live.refundBtn}
          </button>
        </div>
      </div>

      {/* Wrong-channel or inline backend error notice */}
      {wrongChannel && (
        <div className="rounded-[9px] border border-[var(--state-warn-border)] bg-[var(--state-warn-soft)] px-3 py-1.5 text-[12px] text-warn">
          {t.live.wrongChannel}
        </div>
      )}
      {inlineError && (
        <div className="rounded-[9px] border border-[var(--state-danger-border)] bg-[var(--state-danger-soft)] px-3 py-1.5 text-[12px] text-danger">
          {inlineError}
        </div>
      )}

      {/* Optional Manual Spotify Link Row (needs_track ONLY) */}
      {isNeedsTrack && (manualOpen || candidates.length === 0) && (
        <div className="flex items-center gap-2">
          <input
            type="text"
            value={manualInput}
            disabled={submitting || wrongChannel || isExpired}
            onChange={(e) => setManualInput(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter' && manualValid && !submitting && !isExpired) {
                void handleChooseTrack(activeOrder.id, manualInput.trim());
              }
            }}
            placeholder={t.live.manualLinkPlaceholder}
            className="tb-input h-8 flex-1 px-3 text-[12px]"
          />
          {view.demo && (
            <button
              type="button"
              onClick={() => setManualInput(DEMO_SAMPLE_SPOTIFY_LINK)}
              className="tb-btn h-8 px-3 text-[11.5px]"
            >
              <Sparkles className="h-3.5 w-3.5 text-warn" />
              <span>{t.live.manualSample}</span>
            </button>
          )}
          <button
            type="button"
            disabled={!manualValid || submitting || wrongChannel || isExpired}
            onClick={() => void handleChooseTrack(activeOrder.id, manualInput.trim())}
            className="tb-btn tb-btn-primary h-8 px-3.5 text-[12px]"
          >
            {t.live.manualSubmit}
          </button>
        </div>
      )}

      {/* 5-Candidate Visual Spotify Cards (needs_track) or Localized Review Note (uncertain/manual) */}
      {isNeedsTrack ? (
        candidates.length > 0 ? (
          <div className="grid grid-cols-5 gap-2.5">
            {candidates.map((cand, idx) => (
              <div
                key={`${cand.uri}-${idx}`}
                className="tb-cand-card flex flex-col justify-between gap-2 rounded-tile border border-veil bg-raised p-2.5 transition-[border-color,background-color] duration-150 ease-ui-out"
              >
                <div className="flex items-start gap-2.5">
                  <img
                    src={cand.cover || FALLBACK_COVER_URI}
                    alt=""
                    onError={(e) => {
                      e.currentTarget.src = FALLBACK_COVER_URI;
                    }}
                    className="h-10 w-10 shrink-0 rounded-[7px] border border-[rgba(255,255,255,0.08)] object-cover"
                  />
                  <div className="min-w-0 flex-1 flex flex-col gap-0.5">
                    <div
                      className="tb-clamp-2 text-[12px] font-semibold leading-[1.25] text-ink"
                      title={`${cand.name} — ${cand.artist}${cand.album ? ` (${cand.album})` : ''}`}
                    >
                      {cand.name}
                    </div>
                    <div
                      className="flex items-center gap-1 text-[11.5px] text-ink-muted"
                      title={cand.artist}
                    >
                      {cand.explicit && (
                        <span className="inline-flex h-[15px] shrink-0 items-center rounded-[3px] bg-[rgba(246,243,238,0.14)] px-1 text-[10px] font-bold text-ink">
                          {t.live.explicitTag}
                        </span>
                      )}
                      <span className="truncate">{cand.artist}</span>
                    </div>
                  </div>
                </div>

                <div className="flex items-center justify-between gap-1.5">
                  <span className="whitespace-nowrap text-[11.5px] tabular-nums text-ink-muted">
                    [{idx + 1}] · {formatMs(cand.duration_ms)}
                  </span>
                  <button
                    type="button"
                    disabled={submitting || wrongChannel || isExpired}
                    onClick={() => void handleChooseTrack(activeOrder.id, cand.uri)}
                    className="tb-btn tb-btn-primary h-[23px] px-2.5 text-[11.5px]"
                  >
                    {t.live.pickBtn}
                  </button>
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div className="text-[12px] text-ink-muted">{t.live.noCandidates}</div>
        )
      ) : (
        localizedNote && <div className="text-[12.5px] text-ink-muted">{localizedNote}</div>
      )}
    </section>
  );
};
