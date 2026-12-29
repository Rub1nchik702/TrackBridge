import React, { useEffect, useMemo, useState } from 'react';
import { ToggleSwitch } from '../components/ToggleSwitch';
import { tauriApi } from '../lib/tauri';
import { useApp } from '../store/appStore';

interface ModDraft {
  blockDuplicates: boolean;
  blockExplicit: boolean;
  maxTrackMinutes: number;
  viewerTrackLimit: number;
  viewerWindowMinutes: number;
  blockedTracksText: string;
  blockedArtistsText: string;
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
      viewerTrackLimit: view.prefs.viewerTrackLimit ?? 3,
      viewerWindowMinutes: view.prefs.viewerWindowMinutes ?? 30,
      blockedTracksText: view.prefs.blockedTracks ?? '',
      blockedArtistsText: view.prefs.blockedArtists ?? '',
    }),
    [
      view.prefs.blockDuplicates,
      view.prefs.blockExplicit,
      view.prefs.maxTrackMinutes,
      view.prefs.viewerTrackLimit,
      view.prefs.viewerWindowMinutes,
      view.prefs.blockedTracks,
      view.prefs.blockedArtists,
    ]
  );

  const [draft, setDraft] = useState<ModDraft>(backendDraft);
  const [saving, setSaving] = useState(false);

  const isDirty = useMemo(
    () =>
      draft.blockDuplicates !== backendDraft.blockDuplicates ||
      draft.blockExplicit !== backendDraft.blockExplicit ||
      draft.maxTrackMinutes !== backendDraft.maxTrackMinutes ||
      draft.viewerTrackLimit !== backendDraft.viewerTrackLimit ||
      draft.viewerWindowMinutes !== backendDraft.viewerWindowMinutes ||
      draft.blockedTracksText.trim() !== backendDraft.blockedTracksText.trim() ||
      draft.blockedArtistsText.trim() !== backendDraft.blockedArtistsText.trim(),
    [draft, backendDraft]
  );

  // Sync draft when backend changes and user has no unsaved edits
  useEffect(() => {
    if (!isDirty) {
      setDraft(backendDraft);
    }
  }, [backendDraft, isDirty]);

  const handleSave = async () => {
    if (locked || saving) return;
    setSaving(true);
    try {
      await tauriApi.setPrefs({
        blockDuplicates: draft.blockDuplicates,
        blockExplicit: draft.blockExplicit,
        maxTrackMinutes: Math.max(0, Math.min(1440, Math.floor(draft.maxTrackMinutes || 0))),
        viewerTrackLimit: Math.max(1, Math.min(100, Math.floor(draft.viewerTrackLimit || 1))),
        viewerWindowMinutes: Math.max(1, Math.min(1440, Math.floor(draft.viewerWindowMinutes || 1))),
        blockedTracks: draft.blockedTracksText,
        blockedArtists: draft.blockedArtistsText,
      });
      pushToast(t.moderation.savedToast, 'success');
    } catch (err) {
      pushToast(String(err), 'danger');
    } finally {
      setSaving(false);
    }
  };

  const handleDiscard = () => {
    setDraft(backendDraft);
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
        <section className="flex flex-col gap-4 rounded-card border border-veil bg-stage p-5">
          <div className="flex items-center justify-between border-b border-veil pb-2.5">
            <h2 className="text-[13.5px] font-semibold text-ink">{t.moderation.coreCard}</h2>
            <span className="text-[11px] font-medium text-ink-muted">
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
              onChange={(v) => setDraft((prev) => ({ ...prev, blockDuplicates: v }))}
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
              onChange={(v) => setDraft((prev) => ({ ...prev, blockExplicit: v }))}
            />
          </div>

          <div className="flex items-center justify-between gap-4 border-t border-[var(--border-subtle)] pt-3.5">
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
                  setDraft((prev) => ({
                    ...prev,
                    maxTrackMinutes: Math.max(0, Math.min(1440, Number(e.target.value) || 0)),
                  }))
                }
                className="tb-input tb-mono h-8 w-[76px] text-center text-[12.5px]"
              />
              <span className="text-[12px] text-ink-muted">{t.moderation.minutesUnit}</span>
            </div>
          </div>

          <div className="flex items-center justify-between gap-4 border-t border-[var(--border-subtle)] pt-3.5">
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
                  setDraft((prev) => ({
                    ...prev,
                    viewerTrackLimit: Math.max(1, Math.min(100, Number(e.target.value) || 1)),
                  }))
                }
                className="tb-input tb-mono h-8 w-[60px] text-center text-[12.5px]"
              />
              <span className="text-[11.5px] text-ink-muted">{t.moderation.tracksUnit}</span>
              <input
                type="number"
                min={1}
                max={1440}
                disabled={locked}
                value={draft.viewerWindowMinutes}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    viewerWindowMinutes: Math.max(1, Math.min(1440, Number(e.target.value) || 1)),
                  }))
                }
                className="tb-input tb-mono h-8 w-[68px] text-center text-[12.5px]"
              />
              <span className="text-[11.5px] text-ink-muted">{t.moderation.minutesUnit}</span>
            </div>
          </div>
        </section>

        {/* RIGHT COLUMN: Blocked Tracks + Blocked Artists (Internal scroll inside textareas ONLY) */}
        <section className="flex min-h-0 flex-col gap-3 rounded-card border border-veil bg-stage p-5">
          <div className="shrink-0 flex items-center justify-between border-b border-veil pb-2.5">
            <h2 className="text-[13.5px] font-semibold text-ink">{t.moderation.listsCard}</h2>
            <span className="tb-mono text-[11px] text-ink-muted">
              {countNonEmptyLines(draft.blockedTracksText)} /{' '}
              {countNonEmptyLines(draft.blockedArtistsText)}
            </span>
          </div>

          <div className="flex flex-1 min-h-0 flex-col gap-1.5">
            <div className="flex items-baseline justify-between gap-2">
              <label htmlFor="tb-blocked-tracks" className="text-[12.5px] font-medium text-ink">
                {t.moderation.blockedTracks}
              </label>
              <span className="truncate text-[11px] text-ink-muted">
                {t.moderation.blockedTracksHint}
              </span>
            </div>
            <textarea
              id="tb-blocked-tracks"
              disabled={locked}
              value={draft.blockedTracksText}
              onChange={(e) => setDraft((prev) => ({ ...prev, blockedTracksText: e.target.value }))}
              placeholder={t.moderation.blockedTracksPlaceholder}
              className="tb-input tb-scroll flex-1 min-h-0 resize-none p-2.5 text-[12px] leading-relaxed"
            />
          </div>

          <div className="flex flex-1 min-h-0 flex-col gap-1.5">
            <div className="flex items-baseline justify-between gap-2">
              <label htmlFor="tb-blocked-artists" className="text-[12.5px] font-medium text-ink">
                {t.moderation.blockedArtists}
              </label>
              <span className="truncate text-[11px] text-ink-muted">
                {t.moderation.blockedArtistsHint}
              </span>
            </div>
            <textarea
              id="tb-blocked-artists"
              disabled={locked}
              value={draft.blockedArtistsText}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, blockedArtistsText: e.target.value }))
              }
              placeholder={t.moderation.blockedArtistsPlaceholder}
              className="tb-input tb-scroll flex-1 min-h-0 resize-none p-2.5 text-[12px] leading-relaxed"
            />
          </div>
        </section>
      </div>
    </div>
  );
};
