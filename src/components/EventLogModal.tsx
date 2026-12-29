import React, { useEffect, useRef, useState } from 'react';
import { Copy, Trash2, X } from 'lucide-react';
import { useApp } from '../store/appStore';

export const EventLogModal: React.FC = () => {
  const { journalOpen, setJournalOpen, logs, clearLogs, t, pushToast } = useApp();
  const [autoScroll, setAutoScroll] = useState(true);
  const feedRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!journalOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setJournalOpen(false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [journalOpen, setJournalOpen]);

  useEffect(() => {
    if (!journalOpen || !autoScroll || !feedRef.current) return;
    feedRef.current.scrollTop = feedRef.current.scrollHeight;
  }, [journalOpen, autoScroll, logs]);

  if (!journalOpen) return null;

  const handleCopy = () => {
    const text = logs.map((entry) => `[${entry.timestamp}] ${entry.message}`).join('\n');
    if (navigator.clipboard?.writeText) {
      navigator.clipboard.writeText(text).catch(() => {});
    }
    pushToast(t.toasts.logsCopied, 'success');
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-[var(--bg-backdrop)] p-6 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      aria-label={t.modals.journalTitle}
      onClick={() => setJournalOpen(false)}
    >
      <div
        className="tb-modal-card tb-glass-heavy flex h-[min(580px,82vh)] w-full max-w-[820px] flex-col overflow-hidden rounded-[16px] border border-veil-strong shadow-[0_28px_72px_rgba(0,0,0,0.72)]"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between gap-3 border-b border-veil px-5 py-3.5">
          <div>
            <h2 className="text-[15px] font-bold text-ink">{t.modals.journalTitle}</h2>
            <p className="text-[12px] text-ink-muted">{t.modals.journalSubtitle}</p>
          </div>
          <button
            type="button"
            onClick={() => setJournalOpen(false)}
            className="tb-btn h-7 px-3 text-[11.5px]"
          >
            <X className="h-3.5 w-3.5" />
            <span>{t.modals.close} · Esc</span>
          </button>
        </div>

        <div className="flex items-center justify-between gap-3 border-b border-veil bg-[rgba(14,13,17,0.48)] px-5 py-2.5">
          <label className="no-select inline-flex cursor-pointer items-center gap-2 text-[12px] text-ink-muted">
            <input
              type="checkbox"
              checked={autoScroll}
              onChange={(e) => setAutoScroll(e.target.checked)}
              className="tb-checkbox"
            />
            <span>{t.modals.autoScroll}</span>
          </label>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={handleCopy}
              disabled={logs.length === 0}
              className="tb-btn h-7 px-3 text-[11.5px]"
            >
              <Copy className="h-3 w-3" />
              <span>{t.modals.copy}</span>
            </button>
            <button
              type="button"
              onClick={() => void clearLogs()}
              disabled={logs.length === 0}
              className="tb-btn tb-btn-danger h-7 px-3 text-[11.5px]"
            >
              <Trash2 className="h-3 w-3" />
              <span>{t.modals.clear}</span>
            </button>
          </div>
        </div>

        <div
          ref={feedRef}
          className="tb-scroll flex-1 min-h-0 overflow-y-auto px-5 py-3.5 flex flex-col gap-1.5"
        >
          {logs.length === 0 ? (
            <div className="py-12 text-center text-[12.5px] text-ink-muted">
              {t.modals.journalEmpty}
            </div>
          ) : (
            logs.map((entry, idx) => (
              <div key={`${entry.timestamp}-${idx}`} className="flex items-baseline gap-3 text-[12px] leading-relaxed">
                <span className="tb-mono shrink-0 text-[11px] text-ink-subtle">
                  {entry.timestamp}
                </span>
                <span className="tb-mono break-words text-[11.5px] text-ink">
                  {entry.message}
                </span>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
};
