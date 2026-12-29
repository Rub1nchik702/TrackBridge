import React, { useEffect, useState } from 'react';
import { Copy, Eye, EyeOff, ShieldCheck } from 'lucide-react';
import { formatSec } from '../lib/format';
import { tauriApi } from '../lib/tauri';
import { useApp } from '../store/appStore';

export const DeviceAuthModal: React.FC = () => {
  const { devicePrompt, nowSec, t, pushToast } = useApp();
  const [revealed, setRevealed] = useState(false);

  // Reset to masked state whenever a new DevicePrompt arrives (stream-safe default)
  useEffect(() => {
    setRevealed(false);
  }, [devicePrompt?.code]);

  if (!devicePrompt) return null;

  const expiresAtSec =
    devicePrompt.expiresAt > 1e12
      ? Math.floor(devicePrompt.expiresAt / 1000)
      : Math.floor(devicePrompt.expiresAt);
  const remaining = Math.max(0, expiresAtSec - nowSec);

  const handleCopy = () => {
    if (navigator.clipboard?.writeText) {
      navigator.clipboard.writeText(devicePrompt.code).catch(() => {});
    }
    pushToast(t.toasts.copied, 'success');
  };

  const handleCancel = () => {
    void tauriApi.cancelConnection().catch((err) => pushToast(String(err), 'danger'));
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-[var(--bg-backdrop)] p-6 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      aria-label={t.modals.deviceTitle}
    >
      <div className="tb-modal-card tb-glass-heavy w-full max-w-[440px] rounded-[16px] border border-veil-strong p-5 shadow-[0_28px_72px_rgba(0,0,0,0.72)]">
        <div className="flex items-start gap-3">
          <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl border border-[var(--accent-border)] bg-[var(--accent-soft)] text-accent">
            <ShieldCheck className="h-[18px] w-[18px]" />
          </div>
          <div>
            <h2 className="text-[15px] font-bold text-ink">{t.modals.deviceTitle}</h2>
            <p className="mt-1 text-[12.5px] leading-relaxed text-ink-muted">
              {t.modals.deviceSubtitle}
            </p>
          </div>
        </div>

        <div className="mt-4 flex items-center justify-between gap-3 rounded-tile border border-veil bg-[rgba(14,13,17,0.72)] px-4 py-3">
          <span
            className="tb-mono text-[20px] font-bold tracking-[0.18em] text-ink"
            aria-label="Twitch verification code"
          >
            {revealed ? devicePrompt.code : '•••• ••••'}
          </span>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => setRevealed((prev) => !prev)}
              className="tb-btn h-7 px-2.5 text-[11.5px]"
            >
              {revealed ? <EyeOff className="h-3.5 w-3.5" /> : <Eye className="h-3.5 w-3.5" />}
              <span>{revealed ? t.modals.deviceHideCode : t.modals.deviceShowCode}</span>
            </button>
            <button
              type="button"
              onClick={handleCopy}
              className="tb-btn tb-btn-primary h-7 px-2.5 text-[11.5px]"
              title={t.modals.deviceCopyCode}
            >
              <Copy className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>

        <div className="mt-4 flex items-center justify-between gap-3">
          <span className="tb-mono text-[12px] text-ink-muted">
            {t.modals.deviceExpiresIn} {formatSec(remaining)}
          </span>
          <button
            type="button"
            onClick={handleCancel}
            className="tb-btn tb-btn-danger h-8 px-4 text-[12.5px]"
          >
            {t.modals.deviceCancel}
          </button>
        </div>
      </div>
    </div>
  );
};
