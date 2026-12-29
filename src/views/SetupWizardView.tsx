import React, { useEffect, useState } from 'react';
import { Check, Copy, ExternalLink, RefreshCw } from 'lucide-react';
import {
  SPOTIFY_DEV_DASHBOARD_URL,
  SPOTIFY_REDIRECT_URI,
  TWITCH_DEV_CONSOLE_URL,
  TRACKBRIDGE_GUIDE_EN_URL,
  TRACKBRIDGE_GUIDE_RU_URL,
} from '../lib/format';
import { tauriApi } from '../lib/tauri';
import { useApp } from '../store/appStore';

const STEPS = ['twitch', 'spotify', 'reward', 'player'] as const;
type StepKey = (typeof STEPS)[number];

export const SetupWizardView: React.FC = () => {
  const { view, pendingCount, exitPending, t, lang, setActiveTab, setupError, clearSetupError, pushToast, copyText } = useApp();
  const [stepIdx, setStepIdx] = useState(0);
  const [twitchId, setTwitchId] = useState(view.prefs.twitchId ?? '');
  const [spotifyId, setSpotifyId] = useState(view.prefs.spotifyId ?? '');
  const [rewardTitle, setRewardTitle] = useState('');
  const [rewardCost, setRewardCost] = useState(500);

  useEffect(() => {
    setTwitchId(view.prefs.twitchId ?? '');
  }, [view.prefs.twitchId]);

  useEffect(() => {
    setSpotifyId(view.prefs.spotifyId ?? '');
  }, [view.prefs.spotifyId]);

  const activeKey: StepKey = STEPS[stepIdx] ?? 'twitch';
  const activeState = view.readiness[activeKey];
  const isStepReady = activeState === 'Ready';
  const stateMeta = t.services.states[activeState] ?? t.services.states.Unchecked;
  const busy = pendingCount > 0 || view.running || exitPending;

  const firstUnreadyIdx = STEPS.findIndex((k) => view.readiness[k] !== 'Ready');
  const currentIdPatch = activeKey === 'twitch' && twitchId.trim() !== (view.prefs.twitchId ?? '')
    ? { twitchId: twitchId.trim() }
    : activeKey === 'spotify' && spotifyId.trim() !== (view.prefs.spotifyId ?? '')
      ? { spotifyId: spotifyId.trim() }
      : null;

  const handleNext = async () => {
    try {
      if (currentIdPatch) await tauriApi.setPrefs(currentIdPatch);
      setStepIdx(Math.min(STEPS.length - 1, stepIdx + 1));
    } catch (error) {
      pushToast(String(error), 'danger');
    }
  };

  const handleConnect = async (provider: 'twitch' | 'spotify') => {
    clearSetupError();
    try {
      await tauriApi.connectProvider(provider, provider === 'twitch'
        ? { twitchId: twitchId.trim() }
        : { spotifyId: spotifyId.trim() });
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const handleCopyRedirect = () => {
    void copyText(SPOTIFY_REDIRECT_URI);
  };

  const handleCreateReward = async () => {
    if (!rewardTitle.trim()) return;
    clearSetupError();
    try {
      await tauriApi.createReward(rewardTitle.trim(), Math.max(1, Math.floor(rewardCost || 1)));
      setRewardTitle('');
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  return (
    <div className="mx-auto flex w-full max-w-[940px] flex-1 min-h-0 flex-col justify-center gap-3.5 px-[var(--shell-pad-x)] py-[var(--shell-pad-y)]">
      {/* Header */}
      <div className="shrink-0 flex items-center justify-between gap-3">
        <div>
          <h1 className="text-[18px] font-bold tracking-[-0.02em] text-ink">{t.wizard.title}</h1>
          <p className="mt-0.5 text-[12.5px] text-ink-muted">{t.wizard.subtitle}</p>
        </div>
        <button
          type="button"
          onClick={() => setActiveTab('live')}
          className="tb-btn tb-btn-primary h-8 px-4 text-[12px]"
        >
          {t.wizard.finish}
        </button>
      </div>

      <div className="flex shrink-0 items-center justify-between gap-3 rounded-tile border border-veil bg-stage px-4 py-2.5">
        <p className="text-[12px] leading-relaxed text-ink-muted">{t.wizard.installHint}</p>
        <button type="button" className="tb-btn h-7 shrink-0 px-3 text-[11.5px]"
          onClick={() => void tauriApi.openExternalUrl(lang === 'ru' ? TRACKBRIDGE_GUIDE_RU_URL : TRACKBRIDGE_GUIDE_EN_URL)
            .catch((error) => pushToast(String(error), 'danger'))}>
          <ExternalLink className="h-3 w-3" />
          {t.wizard.installGuide}
        </button>
      </div>

      {/* Inline Setup Error Banner */}
      {setupError && (
        <div className="shrink-0 flex items-center justify-between gap-3 rounded-card border border-[var(--state-danger-border)] bg-[var(--state-danger-soft)] px-4 py-2.5 text-[12.5px] text-[#FCA5B3]">
          <span className="truncate">{setupError}</span>
          {firstUnreadyIdx >= 0 && (
            <button
              type="button"
              onClick={() => {
                setStepIdx(firstUnreadyIdx);
                clearSetupError();
              }}
              className="tb-btn h-7 shrink-0 px-3 text-[11.5px]"
            >
              {t.wizard.jumpToAttention}
            </button>
          )}
        </div>
      )}

      {/* 4-Step Horizontal Stepper */}
      <div className="shrink-0 grid grid-cols-4 gap-2.5">
        {STEPS.map((key, idx) => {
          const done = view.readiness[key] === 'Ready';
          const active = idx === stepIdx;
          const stepInfo = t.wizard.steps[key];
          return (
            <button
              key={key}
              type="button"
              onClick={() => setStepIdx(idx)}
              className={[
                'flex items-center gap-2.5 rounded-[13px] border px-3 py-2.5 text-left cursor-pointer',
                'transition-[background-color,border-color] duration-150 ease-ui-out',
                active
                  ? 'border-accent bg-raised'
                  : 'border-veil bg-stage hover:border-[rgba(246,243,238,0.2)]',
              ].join(' ')}
            >
              <span
                className={[
                  'tb-mono inline-flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-[11.5px] font-bold',
                  active
                    ? 'bg-accent text-on-accent'
                    : done
                      ? 'bg-[rgba(34,211,111,0.18)] text-accent'
                      : 'bg-[rgba(246,243,238,0.08)] text-ink',
                ].join(' ')}
              >
                {done ? <Check className="h-3.5 w-3.5" /> : idx + 1}
              </span>
              <div className="min-w-0">
                <div className="truncate text-[13px] font-semibold text-ink">{stepInfo.title}</div>
                <div className="truncate text-[11px] text-ink-muted">{stepInfo.desc}</div>
              </div>
            </button>
          );
        })}
      </div>

      {/* Centered Zero-Scroll Active Step Card */}
      <section className="flex flex-col justify-between gap-5 rounded-card border border-veil bg-stage p-6">
        <div className="flex flex-col gap-4">
          <div className="flex items-start justify-between gap-4">
            <div>
              <h2 className="text-[17px] font-bold text-ink">
                {stepIdx + 1}. {t.wizard.steps[activeKey].title}
              </h2>
              <p className="mt-1.5 max-w-[660px] text-[13px] leading-relaxed text-ink-muted">
                {t.wizard.steps[activeKey].body}
              </p>
            </div>

            <div className="flex shrink-0 flex-col items-end gap-1">
              <span
                className={[
                  'tb-mono inline-flex h-6 items-center gap-1.5 rounded-full border px-2.5 text-[11.5px]',
                  isStepReady
                    ? 'border-[var(--accent-border)] bg-[var(--accent-soft)] text-accent'
                    : 'border-[var(--state-danger-border)] bg-[var(--state-danger-soft)] text-danger',
                ].join(' ')}
              >
                <span>{isStepReady ? '●' : '○'}</span>
                <span>{stateMeta.label}</span>
              </span>
              <span className="max-w-[220px] text-right text-[11px] text-ink-muted">
                {stateMeta.hint}
              </span>
            </div>
          </div>

          {/* Step 1: Twitch */}
          {activeKey === 'twitch' && (
            <div className="flex flex-col gap-3 rounded-tile border border-veil bg-[rgba(14,13,17,0.5)] p-4">
              <div className="flex items-center justify-between">
                <label htmlFor="wiz-twitch-id" className="text-[12.5px] font-medium text-ink">
                  {t.settings.twitchId}
                </label>
                <button
                  type="button"
                  onClick={() => void tauriApi.openExternalUrl(TWITCH_DEV_CONSOLE_URL)}
                  className="tb-btn h-6 px-2.5 text-[11px] text-ink-muted"
                >
                  <ExternalLink className="h-3 w-3" />
                  <span>{t.settings.devPortalTwitch}</span>
                </button>
              </div>
              <div className="flex items-center gap-2">
                <input
                  id="wiz-twitch-id"
                  type="text"
                  disabled={busy}
                  value={twitchId}
                  onChange={(e) => setTwitchId(e.target.value)}
                  className="tb-input tb-mono h-9 flex-1 px-3 text-[12.5px]"
                />
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void handleConnect('twitch')}
                  className="tb-btn tb-btn-primary h-9 px-4 text-[12.5px]"
                >
                  {t.settings.connect}
                </button>
                {pendingCount > 0 && (
                  <button
                    type="button"
                    onClick={() => void tauriApi.cancelConnection()}
                    className="tb-btn tb-btn-danger h-9 px-3 text-[12px]"
                  >
                    {t.settings.cancelConnect}
                  </button>
                )}
              </div>
            </div>
          )}

          {/* Step 2: Spotify */}
          {activeKey === 'spotify' && (
            <div className="flex flex-col gap-3 rounded-tile border border-veil bg-[rgba(14,13,17,0.5)] p-4">
              <div className="flex items-center justify-between">
                <label htmlFor="wiz-spotify-id" className="text-[12.5px] font-medium text-ink">
                  {t.settings.spotifyId}
                </label>
                <button
                  type="button"
                  onClick={() => void tauriApi.openExternalUrl(SPOTIFY_DEV_DASHBOARD_URL)}
                  className="tb-btn h-6 px-2.5 text-[11px] text-ink-muted"
                >
                  <ExternalLink className="h-3 w-3" />
                  <span>{t.settings.devPortalSpotify}</span>
                </button>
              </div>

              <div className="flex items-center gap-2">
                <input
                  id="wiz-spotify-id"
                  type="text"
                  disabled={busy}
                  value={spotifyId}
                  onChange={(e) => setSpotifyId(e.target.value)}
                  className="tb-input tb-mono h-9 flex-1 px-3 text-[12.5px]"
                />
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void handleConnect('spotify')}
                  className="tb-btn tb-btn-primary h-9 px-4 text-[12.5px]"
                >
                  {t.settings.connect}
                </button>
                {pendingCount > 0 && (
                  <button
                    type="button"
                    onClick={() => void tauriApi.cancelConnection()}
                    className="tb-btn tb-btn-danger h-9 px-3 text-[12px]"
                  >
                    {t.settings.cancelConnect}
                  </button>
                )}
              </div>

              <div className="flex items-center justify-between gap-2 rounded-[9px] border border-[var(--border-subtle)] bg-[rgba(14,13,17,0.65)] px-3 py-2">
                <div className="min-w-0 flex items-center gap-2">
                  <span className="shrink-0 text-[11.5px] text-ink-muted">
                    {t.settings.redirectUri}:
                  </span>
                  <span className="tb-mono truncate text-[12px] text-ink">
                    {SPOTIFY_REDIRECT_URI}
                  </span>
                </div>
                <button
                  type="button"
                  onClick={handleCopyRedirect}
                  className="tb-btn h-6 shrink-0 px-2.5 text-[11px]"
                >
                  <Copy className="h-3 w-3" />
                  <span>{t.settings.copy}</span>
                </button>
              </div>
            </div>
          )}

          {/* Step 3: Reward */}
          {activeKey === 'reward' && (
            <div className="flex flex-col gap-3 rounded-tile border border-veil bg-[rgba(14,13,17,0.5)] p-4">
              <div className="flex items-center gap-2">
                <select
                  disabled={busy}
                  value={view.prefs.reward ?? ''}
                  onChange={(e) =>
                    void tauriApi
                      .setPrefs({ reward: e.target.value })
                      .catch((err) => pushToast(String(err), 'danger'))
                  }
                  className="tb-input h-9 flex-1 cursor-pointer px-3 text-[12.5px]"
                >
                  <option value="">{t.settings.noRewardSelected}</option>
                  {view.rewards.map((rw) => (
                    <option key={rw.id} value={rw.id}>
                      {rw.title} · {rw.cost}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    void tauriApi
                      .refreshRewards()
                      .catch((err) => pushToast(String(err), 'danger'))
                  }
                  className="tb-btn h-9 px-3 text-[12px]"
                >
                  <RefreshCw className="h-3.5 w-3.5" />
                  <span>{t.settings.refreshRewards}</span>
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    void tauriApi.checkReward().catch((err) => pushToast(String(err), 'danger'))
                  }
                  className="tb-btn h-9 px-3 text-[12px]"
                >
                  {t.wizard.checkReward}
                </button>
              </div>

              <div className="flex items-center gap-2 border-t border-[var(--border-subtle)] pt-2.5">
                <input
                  type="text"
                  disabled={busy}
                  value={rewardTitle}
                  onChange={(e) => setRewardTitle(e.target.value)}
                  placeholder={t.settings.createRewardPlaceholder}
                  className="tb-input h-8 flex-1 px-3 text-[12px]"
                />
                <input
                  type="number"
                  min={1}
                  max={1000000000}
                  disabled={busy}
                  value={rewardCost}
                  onChange={(e) => setRewardCost(Number(e.target.value) || 1)}
                  className="tb-input tb-mono h-8 w-[88px] text-center text-[12px]"
                />
                <button
                  type="button"
                  disabled={busy || !rewardTitle.trim()}
                  onClick={() => void handleCreateReward()}
                  className="tb-btn tb-btn-primary h-8 px-3.5 text-[12px]"
                >
                  {t.settings.createRewardBtn}
                </button>
              </div>
            </div>
          )}

          {/* Step 4: Player */}
          {activeKey === 'player' && (
            <div className="flex items-center justify-between gap-4 rounded-tile border border-veil bg-[rgba(14,13,17,0.5)] p-4">
              <div className="text-[12.5px] text-ink-muted">
                {view.player?.device?.name
                  ? `${t.services.player}: ${view.player.device.name}`
                  : t.settings.premiumNote}
              </div>
              <button
                type="button"
                disabled={busy}
                onClick={() => {
                  clearSetupError();
                  void tauriApi.checkSetup().catch((err) => pushToast(String(err), 'danger'));
                }}
                className="tb-btn tb-btn-primary h-9 px-4 text-[12.5px]"
              >
                {t.wizard.checkPlayerAndSetup}
              </button>
            </div>
          )}
        </div>

        {/* Step Navigation Footer */}
        <div className="flex items-center justify-between border-t border-veil pt-4">
          <button
            type="button"
            disabled={stepIdx === 0}
            onClick={() => setStepIdx((i) => Math.max(0, i - 1))}
            className="tb-btn h-8 px-4 text-[12.5px]"
          >
            {t.wizard.back}
          </button>

          {stepIdx < STEPS.length - 1 ? (
            <button
              type="button"
              disabled={Boolean(currentIdPatch) && busy}
              onClick={() => void handleNext()}
              className="tb-btn tb-btn-primary h-8 px-4 text-[12.5px]"
            >
              {currentIdPatch ? t.wizard.setupNext : t.wizard.next}
            </button>
          ) : (
            <button
              type="button"
              onClick={() => setActiveTab('live')}
              className="tb-btn tb-btn-primary h-8 px-4 text-[12.5px]"
            >
              {t.wizard.finish}
            </button>
          )}
        </div>
      </section>
    </div>
  );
};
