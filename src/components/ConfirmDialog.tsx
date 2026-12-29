import React, { useEffect, useState } from 'react';
import { useApp } from '../store/appStore';

export const ConfirmDialog: React.FC = () => {
  const { confirm, closeConfirm, pushToast, t } = useApp();
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!confirm) {
      setBusy(false);
      return;
    }
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !busy) {
        closeConfirm();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [confirm, busy, closeConfirm]);

  if (!confirm) return null;

  const handleConfirm = async () => {
    if (busy) return;
    setBusy(true);
    try {
      await confirm.onConfirm();
    } catch (err) {
      pushToast(String(err), 'danger');
    } finally {
      setBusy(false);
      closeConfirm();
    }
  };

  const confirmBtnClass =
    confirm.variant === 'danger'
      ? 'tb-btn tb-btn-danger h-8 px-4 text-[12.5px]'
      : confirm.variant === 'warn'
        ? 'tb-btn tb-btn-warn h-8 px-4 text-[12.5px]'
        : 'tb-btn tb-btn-primary h-8 px-4 text-[12.5px]';

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-[var(--bg-backdrop)] p-6 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      aria-labelledby="tb-confirm-title"
      onClick={() => {
        if (!busy) closeConfirm();
      }}
    >
      <div
        className="tb-modal-card tb-glass-heavy w-full max-w-[420px] rounded-[16px] border border-veil-strong p-5 shadow-[0_28px_72px_rgba(0,0,0,0.72)]"
        onClick={(e) => e.stopPropagation()}
      >
        <h2 id="tb-confirm-title" className="text-[15.5px] font-bold tracking-[-0.015em] text-ink">
          {confirm.title}
        </h2>
        <p className="mt-2 text-[13px] leading-relaxed text-ink-muted">{confirm.body}</p>
        <div className="mt-5 flex items-center justify-end gap-2">
          <button
            type="button"
            disabled={busy}
            onClick={closeConfirm}
            className="tb-btn h-8 px-3.5 text-[12.5px]"
          >
            {t.modals.confirmCancel}
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={handleConfirm}
            className={confirmBtnClass}
          >
            {confirm.confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
};
