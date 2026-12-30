import React, { useEffect, useState } from 'react';
import {
  Copy,
  Download,
  ExternalLink,
  FolderOpen,
  Minimize2,
  RefreshCw,
  ScrollText,
  Volume2,
} from 'lucide-react';
import { ToggleSwitch } from '../components/ToggleSwitch';
import {
  SPOTIFY_DEV_DASHBOARD_URL,
  SPOTIFY_REDIRECT_URI,
  TRACKBRIDGE_GUIDE_EN_URL,
  TRACKBRIDGE_GUIDE_RU_URL,
  TRACKBRIDGE_REPO_URL,
  TWITCH_DEV_CONSOLE_URL,
} from '../lib/format';
import { tauriApi } from '../lib/tauri';
import { useApp } from '../store/appStore';
import type { Prefs } from '../types/trackbridge';

export const SettingsView: React.FC = () => {
  const {
    view,
    pendingCount,
    connecting,
    exitPending,
    lang,
    appVersion,
    t,
    setJournalOpen,
    updateStatus,
    checkUpdates,
    installUpdate,
    requestConfirm,
    pushToast,
    copyText,
    sliderDrafts,
    saveSlider,
    setActiveTab,
  } = useApp();

  const locked = view.running;
  const busy = pendingCount > 0;
  const connLocked = locked || busy || exitPending;

  const [twitchId, setTwitchId] = useState(view.prefs.twitchId ?? '');
  const [spotifyId, setSpotifyId] = useState(view.prefs.spotifyId ?? '');
  const [newRewardTitle, setNewRewardTitle] = useState('');
  const [newRewardCost, setNewRewardCost] = useState(500);
  const [choiceMinutes, setChoiceMinutes] = useState(view.prefs.trackChoiceMinutes ?? 15);
  const skipVotes = sliderDrafts.skipManualVotes?.value ?? view.prefs.skipManualVotes ?? 5;
  const soundVol = sliderDrafts.requestSoundVolume?.value ?? view.prefs.requestSoundVolume ?? 25;

  useEffect(() => {
    setTwitchId(view.prefs.twitchId ?? '');
  }, [view.prefs.twitchId]);

  useEffect(() => {
    setSpotifyId(view.prefs.spotifyId ?? '');
  }, [view.prefs.spotifyId]);

  useEffect(() => {
    setChoiceMinutes(view.prefs.trackChoiceMinutes ?? 15);
  }, [view.prefs.trackChoiceMinutes]);

  const commitPatch = async (patch: Partial<Prefs>, successMsg?: string) => {
    try {
      await tauriApi.setPrefs(patch);
      if (successMsg) pushToast(successMsg, 'success');
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const handleSaveIds = () => {
    void commitPatch(
      { twitchId: twitchId.trim(), spotifyId: spotifyId.trim() },
      t.toasts.idsSaved
    );
  };

  const handleConnect = async (provider: 'twitch' | 'spotify') => {
    try {
      await tauriApi.connectProvider(provider, provider === 'twitch'
        ? { twitchId: twitchId.trim() }
        : { spotifyId: spotifyId.trim() });
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const handleCreateReward = async () => {
    const title = newRewardTitle.trim();
    const cost = Math.max(1, Math.min(1_000_000_000, Math.floor(newRewardCost || 1)));
    if (!title) return;
    try {
      await tauriApi.createReward(title, cost);
      setNewRewardTitle('');
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const handleImportAudio = async () => {
    try {
      const path = await tauriApi.pickAudioFile();
      if (!path) return;
      await tauriApi.importSound(path);
      pushToast(t.toasts.soundImported, 'success');
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const handleResetSound = () => {
    void commitPatch({ requestSoundName: '' }, t.toasts.soundReset);
  };

  const handleInstallUpdate = () => {
    requestConfirm({
      title: t.modals.confirmUpdateTitle,
      body: t.modals.confirmUpdateBody,
      confirmLabel: t.modals.confirmUpdateAction,
      variant: 'primary',
      onConfirm: installUpdate,
    });
  };

  const copyRedirect = () => {
    void copyText(SPOTIFY_REDIRECT_URI);
  };

  const twitchOk = view.account[0];
  const spotifyOk = view.account[1];
  const hasCustomSound = Boolean(view.prefs.requestSoundName && view.prefs.requestSoundName.trim());

  return (
    <div className="mx-auto flex w-full max-w-[1160px] flex-1 min-h-0 flex-col gap-2.5 px-[var(--shell-pad-x)] py-[var(--shell-pad-y)]">
      {/* Compact Header + Optional Lock Banner */}
      <div className="shrink-0 flex items-center justify-between gap-3">
        <div>
          <h1 className="text-[18px] font-bold tracking-[-0.02em] text-ink">
            {t.settings.title}
          </h1>
          <p className="mt-0.5 text-[12.5px] text-ink-muted">{t.settings.subtitle}</p>
        </div>

        {locked && (
          <div className="flex items-center gap-2.5 rounded-full border border-[var(--state-warn-border)] bg-[var(--state-warn-soft)] px-3.5 py-1 text-[11.5px] text-[#FDE6B8]">
            <span>{t.settings.lockMsg}</span>
            <button
              type="button"
              onClick={() =>
                void tauriApi.stopReception().catch((err) => pushToast(String(err), 'danger'))
              }
              className="tb-btn h-6 px-2.5 text-[11.5px]"
            >
              {t.settings.stopToEdit}
            </button>
          </div>
        )}
      </div>

      {/* Main 2-Column Zero-Scroll Grouped Grid */}
      <div className="grid flex-1 min-h-0 grid-cols-2 gap-3">
        {/* LEFT COLUMN: Connections + Reward + Create Reward */}
        <section className="flex min-h-0 flex-col gap-3 overflow-y-auto rounded-card border border-veil bg-stage p-4">
          <div className="flex items-center justify-between border-b border-veil pb-2">
            <h2 className="text-[13.5px] font-semibold text-ink">{t.settings.connectionsCard}</h2>
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                onClick={() => void tauriApi.openExternalUrl(TWITCH_DEV_CONSOLE_URL)}
                className="tb-btn h-6 px-2 text-[11.5px] text-ink-muted"
              >
                <ExternalLink className="h-3 w-3" />
                <span>{t.settings.devPortalTwitch}</span>
              </button>
              <button
                type="button"
                onClick={() => void tauriApi.openExternalUrl(SPOTIFY_DEV_DASHBOARD_URL)}
                className="tb-btn h-6 px-2 text-[11.5px] text-ink-muted"
              >
                <ExternalLink className="h-3 w-3" />
                <span>{t.settings.devPortalSpotify}</span>
              </button>
            </div>
          </div>

          <details className="shrink-0 rounded-tile border border-veil bg-raised px-3">
            <summary className="cursor-pointer rounded-tile py-2 text-[12px] font-medium text-ink focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent">
              {t.wizard.installGuide}
            </summary>
            <ol className="list-decimal space-y-2 pb-3 pl-5 text-[12px] leading-relaxed text-ink-muted">
              {t.settings.firstRunSteps.map((step) => <li key={step}>{step}</li>)}
            </ol>
          </details>

          <button type="button" onClick={() => setActiveTab('wizard')}
            className="tb-btn h-8 shrink-0 self-start px-3 text-[12px]">
            {t.nav.wizard}
          </button>

          {/* Twitch Client ID + Connect */}
          <div className="flex flex-col gap-1">
            <div className="flex items-center justify-between text-[12px]">
              <label htmlFor="tb-twitch-id" className="font-medium text-ink">
                {t.settings.twitchId}
              </label>
              <span className={`text-[11.5px] font-semibold ${twitchOk ? 'text-accent' : 'text-ink-muted'}`}>
                {twitchOk ? t.settings.connected : t.settings.notConnected}
              </span>
            </div>
            <div className="flex items-center gap-1.5">
              <input
                id="tb-twitch-id"
                type="text"
                disabled={connLocked}
                value={twitchId}
                onChange={(e) => setTwitchId(e.target.value)}
                className="tb-input h-8 min-w-0 flex-1 px-2.5 text-[12px]"
              />
              <button
                type="button"
                disabled={connLocked}
                onClick={() => void handleConnect('twitch')}
                className="tb-btn h-8 px-3 text-[12px]"
              >
                {t.settings.connect}
              </button>
            </div>
          </div>

          {/* Spotify Client ID + Connect */}
          <div className="flex flex-col gap-1">
            <div className="flex items-center justify-between text-[12px]">
              <label htmlFor="tb-spotify-id" className="font-medium text-ink">
                {t.settings.spotifyId}
              </label>
              <span
                className={`text-[11.5px] font-semibold ${spotifyOk ? 'text-accent' : 'text-ink-muted'}`}
              >
                {spotifyOk ? t.settings.connected : t.settings.notConnected}
              </span>
            </div>
            <div className="flex items-center gap-1.5">
              <input
                id="tb-spotify-id"
                type="text"
                disabled={connLocked}
                value={spotifyId}
                onChange={(e) => setSpotifyId(e.target.value)}
                className="tb-input h-8 min-w-0 flex-1 px-2.5 text-[12px]"
              />
              <button
                type="button"
                disabled={connLocked}
                onClick={() => void handleConnect('spotify')}
                className="tb-btn h-8 px-3 text-[12px]"
              >
                {t.settings.connect}
              </button>
            </div>
          </div>

          {/* Save IDs + Redirect URI Copy + Cancel Connection */}
          <div className="flex flex-wrap items-center justify-between gap-2 rounded-[9px] border border-[var(--border-subtle)] bg-[rgba(14,13,17,0.52)] px-2.5 py-1.5">
            <div className="min-w-0 flex items-center gap-1.5">
              <span className="shrink-0 text-[11.5px] text-ink-muted">{t.settings.redirectUri}:</span>
              <span className="truncate text-[12px] text-ink">{SPOTIFY_REDIRECT_URI}</span>
            </div>
            <div className="flex shrink-0 items-center gap-1.5">
              <button type="button" onClick={copyRedirect} className="tb-btn h-6 px-2 text-[11.5px]">
                <Copy className="h-3 w-3" />
                <span>{t.settings.copy}</span>
              </button>
              <button
                type="button"
                disabled={connLocked}
                onClick={handleSaveIds}
                className="tb-btn tb-btn-primary h-6 px-2.5 text-[11.5px]"
              >
                {t.settings.saveIds}
              </button>
              {connecting && (
                <button
                  type="button"
                  onClick={() => void tauriApi.cancelConnection()}
                  className="tb-btn tb-btn-danger h-6 px-2 text-[11.5px]"
                >
                  {t.settings.cancelConnect}
                </button>
              )}
            </div>
          </div>

          {/* Reward Selector */}
          <div className="flex flex-col gap-1 border-t border-[var(--border-subtle)] pt-2">
            <label htmlFor="tb-reward-select" className="text-[12px] font-medium text-ink">
              {t.settings.rewardLabel}
            </label>
            <div className="flex items-center gap-1.5">
              <select
                id="tb-reward-select"
                disabled={connLocked}
                value={view.prefs.reward ?? ''}
                onChange={(e) => void commitPatch({ reward: e.target.value })}
                className="tb-input h-8 flex-1 cursor-pointer px-2.5 text-[12px]"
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
                disabled={connLocked}
                onClick={() =>
                  void tauriApi
                    .refreshRewards()
                    .catch((err) => pushToast(String(err), 'danger'))
                }
                className="tb-btn h-8 px-2.5 text-[12px]"
                title={t.settings.refreshRewards}
              >
                <RefreshCw className="h-3.5 w-3.5" />
                <span>{t.settings.refreshRewards}</span>
              </button>
            </div>
          </div>

          {/* Inline Create Reward + Premium Notice */}
          <div className="flex flex-col gap-1.5">
            <div className="flex items-center gap-1.5">
              <input
                type="text"
                disabled={connLocked}
                value={newRewardTitle}
                onChange={(e) => setNewRewardTitle(e.target.value)}
                placeholder={t.settings.createRewardPlaceholder}
                className="tb-input h-8 flex-1 px-2.5 text-[12px]"
              />
              <input
                type="number"
                min={1}
                max={1000000000}
                disabled={connLocked}
                value={newRewardCost}
                onChange={(e) => setNewRewardCost(Number(e.target.value) || 1)}
                aria-label={t.settings.createRewardCost}
                className="tb-input tabular-nums h-8 w-[84px] text-center text-[12px]"
              />
              <button
                type="button"
                disabled={connLocked || !newRewardTitle.trim()}
                onClick={() => void handleCreateReward()}
                className="tb-btn h-8 px-3 text-[12px]"
              >
                {t.settings.createRewardBtn}
              </button>
            </div>
            <div className="text-[11.5px] text-ink-muted">{t.settings.premiumNote}</div>
          </div>
        </section>

        {/* RIGHT COLUMN: Chat / Voting / Timeout + Notification Sound */}
        <div className="flex min-h-0 flex-col gap-3 overflow-y-auto">
          {/* Card A: Chat, Queue & !skip Voting */}
          <section className="flex shrink-0 flex-col gap-2.5 rounded-card border border-veil bg-stage p-4">
            <div className="flex items-center justify-between border-b border-veil pb-2">
              <h2 className="text-[13.5px] font-semibold text-ink">{t.settings.chatVotingCard}</h2>
              <span className="inline-flex shrink-0 items-center gap-2 text-[12px] font-medium text-ink-muted">
                <span>!queue</span>
                <span aria-hidden="true">·</span>
                <span>!position</span>
              </span>
            </div>

            <div className="flex items-center justify-between gap-3">
              <div className="min-w-0">
                <div className="text-[12.5px] font-medium text-ink">{t.settings.notifyQueued}</div>
                <div className="truncate text-[11.5px] text-ink-muted">
                  {t.settings.notifyQueuedHint}
                </div>
              </div>
              <ToggleSwitch
                checked={Boolean(view.prefs.notifyQueued)}
                ariaLabel={t.settings.notifyQueued}
                onChange={(v) => void commitPatch({ notifyQueued: v })}
              />
            </div>

            <div className="flex items-center justify-between gap-3">
              <div className="min-w-0">
                <div className="text-[12.5px] font-medium text-ink">
                  {t.settings.autoHidePlayed}
                </div>
                <div className="truncate text-[11.5px] text-ink-muted">
                  {t.settings.autoHidePlayedHint}
                </div>
              </div>
              <ToggleSwitch
                checked={Boolean(view.prefs.autoHidePlayed)}
                ariaLabel={t.settings.autoHidePlayed}
                onChange={(v) => void commitPatch({ autoHidePlayed: v })}
              />
            </div>

            <div className="flex items-center justify-between gap-3">
              <div className="min-w-0">
                <div className="text-[12.5px] font-medium text-ink">
                  {t.settings.trackChoiceMinutes}
                </div>
                <div className="truncate text-[11.5px] text-ink-muted">
                  {t.settings.trackChoiceHint}
                </div>
              </div>
              <div className="flex shrink-0 items-center gap-1.5">
                <input
                  type="number"
                  min={0}
                  max={1440}
                  value={choiceMinutes}
                  onChange={(e) =>
                    setChoiceMinutes(Math.max(0, Math.min(1440, Number(e.target.value) || 0)))
                  }
                  className="tb-input tabular-nums h-7 w-[64px] text-center text-[12px]"
                />
                <button
                  type="button"
                  onClick={() =>
                    void commitPatch({ trackChoiceMinutes: choiceMinutes }, t.toasts.timeoutSaved)
                  }
                  className="tb-btn h-7 px-2.5 text-[11.5px]"
                >
                  {t.settings.apply}
                </button>
              </div>
            </div>

            <div className="flex items-center justify-between gap-3 border-t border-[var(--border-subtle)] pt-2">
              <div className="min-w-0">
                <div className="text-[12.5px] font-medium text-ink">{t.settings.votingEnabled}</div>
                <div className="truncate text-[11.5px] text-ink-muted">
                  {t.settings.votingEnabledHint}
                </div>
              </div>
              <ToggleSwitch
                checked={Boolean(view.prefs.votingEnabled)}
                ariaLabel={t.settings.votingEnabled}
                onChange={(v) => void commitPatch({ votingEnabled: v })}
              />
            </div>

            <div className="flex items-center justify-between gap-3">
              <div className="min-w-0">
                <div className="text-[12.5px] font-medium text-ink">{t.settings.skipAutomatic}</div>
                <div className="truncate text-[11.5px] text-ink-muted">
                  {t.settings.skipAutomaticHint}
                </div>
              </div>
              <ToggleSwitch
                checked={Boolean(view.prefs.skipAutomatic)}
                disabled={locked}
                ariaLabel={t.settings.skipAutomatic}
                onChange={(v) => void commitPatch({ skipAutomatic: v })}
              />
            </div>

            <div className="flex items-center justify-between gap-3">
              <div className="flex items-center gap-2">
                <span className="text-[12.5px] font-medium text-ink">
                  {t.settings.skipManualVotes}
                </span>
                <span className="text-[12px] font-medium tabular-nums text-accent">
                  {skipVotes} {t.settings.votesUnit}
                </span>
              </div>
              <input
                type="range"
                min={1}
                max={99}
                disabled={locked || exitPending || Boolean(view.prefs.skipAutomatic)}
                value={skipVotes}
                aria-label={t.settings.skipManualVotes}
                onChange={(e) => saveSlider('skipManualVotes', Number(e.target.value))}
                className="tb-slider w-[160px]"
              />
                {sliderDrafts.skipManualVotes?.status === 'failed' && (
                  <button type="button" className="tb-btn h-7 shrink-0 px-2 text-[11.5px]"
                    disabled={locked || exitPending || Boolean(view.prefs.skipAutomatic)}
                    onClick={() => saveSlider('skipManualVotes', skipVotes)}>{t.settings.apply}</button>
                )}
            </div>
          </section>

          {/* Card B: Notification Sound */}
          <section className="shrink-0 flex flex-col gap-2.5 rounded-card border border-veil bg-stage p-4">
            <div className="flex items-center justify-between border-b border-veil pb-2">
              <h2 className="text-[13.5px] font-semibold text-ink">{t.settings.soundCard}</h2>
              <span className="truncate max-w-[200px] text-[12px] font-medium text-ink-muted">
                {hasCustomSound ? view.prefs.requestSoundName : t.settings.builtinSoundActive}
              </span>
            </div>

            <div className="flex items-center justify-between gap-3">
              <div className="min-w-0">
                <div className="text-[12.5px] font-medium text-ink">{t.settings.soundEnabled}</div>
                <div className="truncate text-[11.5px] text-ink-muted">
                  {t.settings.soundEnabledHint}
                </div>
              </div>
              <ToggleSwitch
                checked={Boolean(view.prefs.requestSoundEnabled)}
                ariaLabel={t.settings.soundEnabled}
                onChange={(v) => void commitPatch({ requestSoundEnabled: v })}
              />
            </div>

            <div className="flex items-center justify-between gap-2.5">
              <div className="flex items-center gap-2">
                <span className="text-[12.5px] font-medium text-ink">{t.settings.soundVolume}</span>
                <span className="text-[12px] font-medium tabular-nums text-ink-muted">{soundVol}%</span>
              </div>
              <div className="flex items-center gap-2">
                <input
                  type="range"
                  min={0}
                  max={40}
                  disabled={exitPending}
                  value={soundVol}
                  aria-label={t.settings.soundVolume}
                  onChange={(e) => saveSlider('requestSoundVolume', Number(e.target.value))}
                  className="tb-slider w-[125px]"
                />
                {sliderDrafts.requestSoundVolume?.status === 'failed' && (
                  <button type="button" className="tb-btn h-7 shrink-0 px-2 text-[11.5px]"
                    disabled={exitPending}
                    onClick={() => saveSlider('requestSoundVolume', soundVol)}>{t.settings.apply}</button>
                )}
                <button
                  type="button"
                  onClick={() =>
                    void tauriApi.previewSound().catch((err) => pushToast(String(err), 'danger'))
                  }
                  className="tb-btn h-7 px-2.5 text-[11.5px]"
                >
                  <Volume2 className="h-3.5 w-3.5" />
                  <span>{t.settings.previewSound}</span>
                </button>
              </div>
            </div>

            <div className="flex items-center gap-2">
              <button
                type="button"
                disabled={locked}
                onClick={() => void handleImportAudio()}
                className="tb-btn h-7 flex-1 px-3 text-[11.5px]"
              >
                <FolderOpen className="h-3.5 w-3.5" />
                <span>{t.settings.importSound}</span>
              </button>
              <button
                type="button"
                disabled={locked || !hasCustomSound}
                onClick={handleResetSound}
                className="tb-btn h-7 px-3 text-[11.5px]"
              >
                {t.settings.defaultSound}
              </button>
            </div>
          </section>
        </div>
      </div>

      {/* BOTTOM PLAQUE: Diagnostics & Developers -> "Открыть журнал", Version, Updates, Tray */}
      <section
        aria-label={t.settings.devTitle}
        className="shrink-0 flex flex-wrap items-center justify-between gap-3 rounded-card border border-veil bg-[rgba(22,21,27,0.78)] px-4 py-2.5"
      >
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <span className="text-[13px] font-semibold text-ink">{t.settings.devTitle}</span>
            <span className="inline-flex h-[22px] font-medium tabular-nums items-center rounded-full border border-veil bg-[rgba(246,243,238,0.06)] px-2.5 text-[11.5px] text-ink-muted">
              v{appVersion}
            </span>
            <button
              type="button"
              onClick={() => void tauriApi.openExternalUrl(TRACKBRIDGE_REPO_URL)}
              className="text-[11.5px] text-ink-muted underline-offset-2 hover:text-ink hover:underline cursor-pointer"
            >
              {t.settings.repoLink}
            </button>
            <span className="text-ink-subtle">·</span>
            <button
              type="button"
              onClick={() =>
                void tauriApi.openExternalUrl(
                  lang === 'en' ? TRACKBRIDGE_GUIDE_EN_URL : TRACKBRIDGE_GUIDE_RU_URL
                )
              }
              className="text-[11.5px] text-ink-muted underline-offset-2 hover:text-ink hover:underline cursor-pointer"
            >
              {t.settings.guideLink}
            </button>
          </div>
          <div className="flex items-center gap-2 text-[11.5px] text-ink-muted">
            <span>© 2026 Rub1nchik</span>
            <span className="text-ink-subtle">·</span>
            <button
              type="button"
              onClick={() => void tauriApi.openExternalUrl(`${TRACKBRIDGE_REPO_URL}/blob/main/LICENSE.txt`)}
              className="inline-flex items-center gap-1 underline-offset-2 hover:text-ink hover:underline"
            >
              {t.settings.licenseLink}
              <ExternalLink className="h-3 w-3" />
            </button>
          </div>
        </div>

        <div className="flex shrink-0 items-center gap-2">
          {updateStatus.ready ? (
            <button
              type="button"
              onClick={handleInstallUpdate}
              className="tb-btn tb-btn-warn h-8 px-3.5 text-[12px]"
            >
              <Download className="h-3.5 w-3.5" />
              <span>{t.settings.installUpdate}</span>
            </button>
          ) : (
            <button
              type="button"
              disabled={updateStatus.checking}
              onClick={() => void checkUpdates()}
              className="tb-btn h-8 px-3 text-[12px]"
            >
              <RefreshCw className={`h-3.5 w-3.5 ${updateStatus.checking ? 'animate-spin' : ''}`} />
              <span>
                {updateStatus.checking ? t.settings.checkingUpdates : t.settings.checkUpdates}
              </span>
            </button>
          )}

          <button
            type="button"
            onClick={() =>
              void tauriApi.minimizeToTray().catch((err) => pushToast(String(err), 'danger'))
            }
            className="tb-btn h-8 px-3 text-[12px]"
          >
            <Minimize2 className="h-3.5 w-3.5" />
            <span>{t.settings.minimizeTray}</span>
          </button>

          <button
            type="button"
            onClick={() => setJournalOpen(true)}
            className="tb-btn tb-btn-primary h-8 px-3.5 text-[12px]"
          >
            <ScrollText className="h-3.5 w-3.5" />
            <span>{t.settings.openJournal}</span>
          </button>
        </div>
      </section>
    </div>
  );
};
