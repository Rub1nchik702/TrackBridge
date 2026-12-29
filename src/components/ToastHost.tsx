import React from 'react';
import { useApp } from '../store/appStore';

export const ToastHost: React.FC = () => {
  const { toasts } = useApp();

  if (toasts.length === 0) return null;

  return (
    <div
      className="pointer-events-none fixed bottom-4 left-1/2 z-[60] flex -translate-x-1/2 flex-col items-center gap-2"
      aria-live="polite"
    >
      {toasts.map((toast) => {
        const dotColor =
          toast.variant === 'danger'
            ? 'bg-danger'
            : toast.variant === 'warn'
              ? 'bg-warn'
              : toast.variant === 'info'
                ? 'bg-ink-muted'
                : 'bg-accent';
        const borderColor =
          toast.variant === 'danger'
            ? 'border-[rgba(244,114,133,0.48)]'
            : toast.variant === 'warn'
              ? 'border-[rgba(246,176,73,0.45)]'
              : toast.variant === 'success'
                ? 'border-[rgba(34,211,111,0.42)]'
                : 'border-veil-strong';

        return (
          <div
            key={toast.id}
            role="status"
            className={[
              'pointer-events-auto tb-glass-heavy flex max-w-[480px] min-w-[260px] items-center gap-2.5 rounded-full border px-4 py-2 text-[12.5px] text-ink shadow-[0_14px_36px_rgba(0,0,0,0.62)]',
              'transition-[opacity,transform] duration-150 ease-ui-out',
              borderColor,
            ].join(' ')}
          >
            <span className={`h-[7px] w-[7px] shrink-0 rounded-full ${dotColor}`} />
            <span className="leading-snug">{toast.message}</span>
          </div>
        );
      })}
    </div>
  );
};
