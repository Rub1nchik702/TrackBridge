import React, { useEffect, useMemo, useRef, useState } from 'react';
import { ToggleSwitch } from '../components/ToggleSwitch';
import { tauriApi } from '../lib/tauri';
import { useApp } from '../store/appStore';

interface ModDraft {
  blockDuplicates: boolean;
  blockExplicit: boolean;
  maxTrackMinutes: number;
  queueLimitMinutes: number;
  viewerTrackLimit: number;
  viewerWindowMinutes: number;
  blockedTracksText: string;
  blockedArtistsText: string;
}

const MOD_FIELDS: (keyof ModDraft)[] = [
  'blockDuplicates',
  'blockExplicit',
  'maxTrackMinutes',
  'queueLimitMinutes',
  'viewerTrackLimit',
  'viewerWindowMinutes',
  'blockedTracksText',
  'blockedArtistsText',
];

function clampQueueLimit(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.max(0, Math.min(1440, Math.floor(value)));
}

function formatReopenMinutes(limit: number, lang: 'ru' | 'en'): string {
  const reopen = limit - Math.min(5, limit / 2);
  if (Number.isInteger(reopen)) {
    return String(reopen);
  }
  const formatted = reopen.toFixed(1);
  return lang === 'ru' ? formatted.replace('.', ',') : formatted;
}

function fieldEquals(
  key: keyof ModDraft,
  a: ModDraft[keyof ModDraft],
  b: ModDraft[keyof ModDraft]
): boolean {
  if (key === 'blockedTracksText' || key === 'blockedArtistsText') {
    return String(a).trim() === String(b).trim();
  }
  return a === b;
}

function normalizeDraft(value: ModDraft): ModDraft {
  return {
    blockDuplicates: value.blockDuplicates,
    blockExplicit: value.blockExplicit,
    maxTrackMinutes: Math.max(0, Math.min(1440, Math.floor(value.maxTrackMinutes || 0))),
    queueLimitMinutes: clampQueueLimit(value.queueLimitMinutes),
    viewerTrackLimit: Math.max(1, Math.min(100, Math.floor(value.viewerTrackLimit || 1))),
    viewerWindowMinutes: Math.max(1, Math.min(1440, Math.floor(value.viewerWindowMinutes || 1))),
    blockedTracksText: value.blockedTracksText.trim(),
    blockedArtistsText: value.blockedArtistsText.trim(),
  };
}

function countNonEmptyLines(text: string): number {
  return text
    .split(/\r?\n/)
    .map((s) => s.trim())
    .filter(Boolean).length;
}

export const ModerationView: React.FC = () => {
  const { view, lang, t, pushToast } = useApp();
  const locked = view.running;

  const backendDraft = useMemo<ModDraft>(
    () => ({
      blockDuplicates: view.prefs.blockDuplicates ?? true,
      blockExplicit: Boolean(view.prefs.blockExplicit),
      maxTrackMinutes: view.prefs.maxTrackMinutes ?? 0,
      queueLimitMinutes: clampQueueLimit(view.prefs.queueLimitMinutes ?? 0),
      viewerTrackLimit: view.prefs.viewerTrackLimit ?? 3,
      viewerWindowMinutes: view.prefs.viewerWindowMinutes ?? 30,
      blockedTracksText: view.prefs.blockedTracks ?? '',
      blockedArtistsText: view.prefs.blockedArtists ?? '',
    }),
    [
      view.prefs.blockDuplicates,
      view.prefs.blockExplicit,
      view.prefs.maxTrackMinutes,
      view.prefs.queueLimitMinutes,
      view.prefs.viewerTrackLimit,
      view.prefs.viewerWindowMinutes,
      view.prefs.blockedTracks,
      view.prefs.blockedArtists,
    ]
  );

  const [edits, setEdits] = useState<Partial<ModDraft>>({});
  const [saving, setSaving] = useState(false);
  const prevBackendRef = useRef<ModDraft>(backendDraft);

  const draft = useMemo<ModDraft>(
    () => ({
      ...backendDraft,
      ...edits,
    }),
    [backendDraft, edits]
  );

  const isDirty = useMemo(
    () =>
      (Object.keys(edits) as (keyof ModDraft)[]).some((key) => {
        const edited = edits[key];
        return edited !== undefined && !fieldEquals(key, edited, backendDraft[key]);
      }),
    [edits, backendDraft]
  );

  // Drop stale overrides that were not meaningfully dirty relative to the previous backend snapshot
  useEffect(() => {
    const prevBackend = prevBackendRef.current;
    prevBackendRef.current = backendDraft;

    setEdits((prev) => {
      let changed = false;
      const next: Partial<ModDraft> = { ...prev };
      for (const key of MOD_FIELDS) {
        if (!(key in next) || next[key] === undefined) continue;
        const val = next[key]!;
        const backendChanged = !fieldEquals(key, backendDraft[key], prevBackend[key]);
        if (
          (backendChanged && fieldEquals(key, val, prevBackend[key])) ||
          val === backendDraft[key]
        ) {
          delete next[key];
          changed = true;
        }
      }
      return changed ? next : prev;
    });
  }, [backendDraft]);

  const updateField = <K extends keyof ModDraft>(key: K, value: ModDraft[K]) => {
    setEdits((prev) => {
      if (value === backendDraft[key]) {
        if (!(key in prev)) return prev;
        const next = { ...prev };
        delete next[key];
        return next;
      }
      return { ...prev, [key]: value };
    });
  };

  const handleSave = async () => {
    if (locked || saving) return;
    setSaving(true);
    const editSnapshot = edits;
    const payload = normalizeDraft(draft);
    try {
      await tauriApi.setPrefs({
        blockDuplicates: payload.blockDuplicates,
        blockExplicit: payload.blockExplicit,
        maxTrackMinutes: payload.maxTrackMinutes,
        queueLimitMinutes: payload.queueLimitMinutes,
        viewerTrackLimit: payload.viewerTrackLimit,
        viewerWindowMinutes: payload.viewerWindowMinutes,
        blockedTracks: payload.blockedTracksText,
        blockedArtists: payload.blockedArtistsText,
      });
      setEdits((prev) => {
        let changed = false;
        const next: Partial<ModDraft> = { ...prev };
        for (const key of MOD_FIELDS) {
          if (key in editSnapshot && prev[key] === editSnapshot[key]) {
            delete next[key];
            changed = true;
          }
        }
        return changed ? next : prev;
      });
      pushToast(t.moderation.savedToast, 'success');
    } catch (err) {
      pushToast(String(err), 'danger');
    } finally {
      setSaving(false);
    }
  };

  const handleDiscard = () => {
    setEdits({});
  };

  const handleStopToEdit = async () => {
    try {
      await tauriApi.stopReception();
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  return (
    <div className="mx-auto flex w-full max-w-[1160px] flex-1 min-h-0 flex-col gap-3 px-[var(--shell-pad-x)] py-[var(--shell-pad-y)]">
      {/* Header */}
      <div className="shrink-0 flex items-center justify-between gap-3">
        <div>
          <h1 className="text-[18px] font-bold tracking-[-0.02em] text-ink">
            {t.moderation.title}
          </h1>
          <p className="mt-0.5 text-[12.5px] text-ink-muted">{t.moderation.subtitle}</p>
        </div>

        <div className="flex items-center gap-2">
          {isDirty && (
            <button
              type="button"
              disabled={saving}
              onClick={handleDiscard}
              className="tb-btn h-8 px-3.5 text-[12px]"
            >
              {t.moderation.discard}
            </button>
          )}
          <button
            type="button"
            disabled={locked || !isDirty || saving}
            onClick={() => void handleSave()}
            className="tb-btn tb-btn-primary h-8 px-4 text-[12.5px]"
          >
            {t.moderation.save}
          </button>
        </div>
      </div>

      {/* Lock Banner or Dirty Banner */}
      {locked && (
        <div className="shrink-0 flex items-center justify-between gap-3 rounded-card border border-[var(--state-warn-border)] bg-[var(--state-warn-soft)] px-4 py-2 text-[12.5px] text-[#FDE6B8]">
          <span>{t.moderation.lockMsg}</span>
          <button
            type="button"
            onClick={() => void handleStopToEdit()}
            className="tb-btn h-7 px-3 text-[11.5px]"
          >
            {t.moderation.stopToEdit}
          </button>
        </div>
      )}

      {!locked && isDirty && (
        <div className="shrink-0 flex items-center justify-between gap-3 rounded-card border border-[var(--accent-border)] bg-[var(--accent-soft)] px-4 py-2 text-[12.5px] text-ink">
          <span>● {t.moderation.unsavedMsg}</span>
          <div className="flex items-center gap-2">
            <button type="button" onClick={handleDiscard} className="tb-btn h-7 px-3 text-[11.5px]">
              {t.moderation.discard}
            </button>
            <button
              type="button"
              disabled={saving}
              onClick={() => void handleSave()}
              className="tb-btn tb-btn-primary h-7 px-3.5 text-[11.5px]"
            >
              {t.moderation.save}
            </button>
          </div>
        </div>
      )}

      {/* Balanced 2-Column Zero-Scroll Grid */}
      <div className="grid flex-1 min-h-0 grid-cols-2 gap-3.5">
        {/* LEFT COLUMN: Core Limits & Toggles */}
        <section className="tb-scroll flex min-h-0 flex-col gap-3.5 overflow-y-auto rounded-card border border-veil bg-stage p-5">
          <div className="flex items-center justify-between border-b border-veil pb-2.5">
            <h2 className="text-[13.5px] font-semibold text-ink">{t.moderation.coreCard}</h2>
            <span className="text-[11.5px] font-medium text-ink-muted">
              {lang === 'en'
                ? locked
                  ? 'Locked'
                  : 'Editable'
                : locked
                  ? 'Заблокировано'
                  : 'Доступно'}
            </span>
          </div>

          <div className="flex items-center justify-between gap-4">
            <div className="min-w-0">
              <div className="text-[13px] font-medium text-ink">{t.moderation.blockDuplicates}</div>
              <div className="mt-0.5 text-[11.5px] text-ink-muted">
                {t.moderation.blockDuplicatesHint}
              </div>
            </div>
            <ToggleSwitch
              checked={draft.blockDuplicates}
              disabled={locked}
              ariaLabel={t.moderation.blockDuplicates}
              onChange={(v) => updateField('blockDuplicates', v)}
            />
          </div>

          <div className="flex items-center justify-between gap-4">
            <div className="min-w-0">
              <div className="text-[13px] font-medium text-ink">{t.moderation.blockExplicit}</div>
              <div className="mt-0.5 text-[11.5px] text-ink-muted">
                {t.moderation.blockExplicitHint}
              </div>
            </div>
            <ToggleSwitch
              checked={draft.blockExplicit}
              disabled={locked}
              ariaLabel={t.moderation.blockExplicit}
              onChange={(v) => updateField('blockExplicit', v)}
            />
          </div>

          <div className="flex items-center justify-between gap-4 border-t border-[var(--border-subtle)] pt-3">
            <div className="min-w-0">
              <div className="text-[13px] font-medium text-ink">{t.moderation.maxTrackMinutes}</div>
              <div className="mt-0.5 text-[11.5px] text-ink-muted">
                {t.moderation.maxTrackMinutesHint}
              </div>
            </div>
            <div className="flex shrink-0 items-center gap-2">
              <input
                type="number"
                min={0}
                max={1440}
                disabled={locked}
                value={draft.maxTrackMinutes}
                onChange={(e) =>
                  updateField(
                    'maxTrackMinutes',
                    Math.max(0, Math.min(1440, Number(e.target.value) || 0))
                  )
                }
                className="tb-input tabular-nums h-8 w-[76px] text-center text-[12.5px]"
              />
              <span className="text-[12px] text-ink-muted">{t.moderation.minutesUnit}</span>
            </div>
          </div>

          <div className="flex items-center justify-between gap-4 border-t border-[var(--border-subtle)] pt-3">
            <div className="min-w-0">
              <label
                htmlFor="tb-queue-limit-minutes"
                className="block text-[13px] font-medium text-ink"
              >
                {lang === 'en' ? 'Soft queue duration limit' : 'Мягкий лимит очереди'}
              </label>
              <div className="mt-0.5 text-[11.5px] text-ink-muted">
                {draft.queueLimitMinutes > 0
                  ? lang === 'en'
                    ? `Requests reopen at ${formatReopenMinutes(draft.queueLimitMinutes, lang)} min. Set 0 to disable.`
                    : `Приём возобновится на ${formatReopenMinutes(draft.queueLimitMinutes, lang)} мин. Введите 0 для отключения.`
                  : lang === 'en'
                    ? 'Off. Set a limit to pause and resume requests automatically.'
                    : 'Выключен. Задайте лимит, чтобы приём закрывался и открывался автоматически.'}
              </div>
            </div>
            <div className="flex shrink-0 items-center gap-2">
              <input
                id="tb-queue-limit-minutes"
                type="number"
                min={0}
                max={1440}
                step={1}
                disabled={locked}
                value={draft.queueLimitMinutes}
                onChange={(e) =>
                  updateField('queueLimitMinutes', clampQueueLimit(Number(e.target.value)))
                }
                className="tb-input tabular-nums h-8 w-[76px] text-center text-[12.5px]"
              />
              <span className="text-[12px] text-ink-muted">{t.moderation.minutesUnit}</span>
            </div>
          </div>

          <div className="flex items-center justify-between gap-4 border-t border-[var(--border-subtle)] pt-3">
            <div className="min-w-0">
              <div className="text-[13px] font-medium text-ink">{t.moderation.viewerQuota}</div>
              <div className="mt-0.5 text-[11.5px] text-ink-muted">
                {t.moderation.viewerQuotaHint}
              </div>
            </div>
            <div className="flex shrink-0 items-center gap-1.5">
              <input
                type="number"
                min={1}
                max={100}
                disabled={locked}
                value={draft.viewerTrackLimit}
                onChange={(e) =>
                  updateField(
                    'viewerTrackLimit',
                    Math.max(1, Math.min(100, Number(e.target.value) || 1))
                  )
                }
                className="tb-input tabular-nums h-8 w-[60px] text-center text-[12.5px]"
              />
              <span className="text-[11.5px] text-ink-muted">{t.moderation.tracksUnit}</span>
              <input
                type="number"
                min={1}
                max={1440}
                disabled={locked}
                value={draft.viewerWindowMinutes}
                onChange={(e) =>
                  updateField(
                    'viewerWindowMinutes',
                    Math.max(1, Math.min(1440, Number(e.target.value) || 1))
                  )
                }
                className="tb-input tabular-nums h-8 w-[68px] text-center text-[12.5px]"
              />
              <span className="text-[11.5px] text-ink-muted">{t.moderation.minutesUnit}</span>
            </div>
          </div>
        </section>

        {/* RIGHT COLUMN: Blocked Tracks + Blocked Artists (Internal scroll inside textareas ONLY) */}
        <section className="flex min-h-0 flex-col gap-3 rounded-card border border-veil bg-stage p-5">
          <div className="shrink-0 flex items-center justify-between border-b border-veil pb-2.5">
            <h2 className="text-[13.5px] font-semibold text-ink">{t.moderation.listsCard}</h2>
            <span className="text-[12px] font-medium tabular-nums text-ink-muted">
              {countNonEmptyLines(draft.blockedTracksText)} /{' '}
              {countNonEmptyLines(draft.blockedArtistsText)}
            </span>
          </div>

          <div className="flex flex-1 min-h-0 flex-col gap-1.5">
            <div className="flex items-baseline justify-between gap-2">
              <label htmlFor="tb-blocked-tracks" className="text-[12.5px] font-medium text-ink">
                {t.moderation.blockedTracks}
              </label>
              <span className="truncate text-[11.5px] text-ink-muted">
                {t.moderation.blockedTracksHint}
              </span>
            </div>
            <textarea
              id="tb-blocked-tracks"
              disabled={locked}
              value={draft.blockedTracksText}
              onChange={(e) => updateField('blockedTracksText', e.target.value)}
              placeholder={t.moderation.blockedTracksPlaceholder}
              className="tb-input tb-scroll flex-1 min-h-0 resize-none p-2.5 text-[12px] leading-relaxed"
            />
          </div>

          <div className="flex flex-1 min-h-0 flex-col gap-1.5">
            <div className="flex items-baseline justify-between gap-2">
              <label htmlFor="tb-blocked-artists" className="text-[12.5px] font-medium text-ink">
                {t.moderation.blockedArtists}
              </label>
              <span className="truncate text-[11.5px] text-ink-muted">
                {t.moderation.blockedArtistsHint}
              </span>
            </div>
            <textarea
              id="tb-blocked-artists"
              disabled={locked}
              value={draft.blockedArtistsText}
              onChange={(e) => updateField('blockedArtistsText', e.target.value)}
              placeholder={t.moderation.blockedArtistsPlaceholder}
              className="tb-input tb-scroll flex-1 min-h-0 resize-none p-2.5 text-[12px] leading-relaxed"
            />
          </div>
        </section>
      </div>
    </div>
  );
};
