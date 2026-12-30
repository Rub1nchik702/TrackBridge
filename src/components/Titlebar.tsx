import React, { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { tauriApi } from '../lib/tauri';
import { useApp } from '../store/appStore';
import type { AppTab, CheckState } from '../types/trackbridge';

const SERVICE_KEYS = ['twitch', 'spotify', 'reward', 'player'] as const;
type ServiceKey = (typeof SERVICE_KEYS)[number];

function isServiceReady(state: CheckState): boolean {
  return state === 'Ready';
}

function isServiceUnchecked(state: CheckState): boolean {
  return state === 'Unchecked';
}

export const Titlebar: React.FC = () => {
  const { view, lang, t, activeTab, setActiveTab, reviewOrders, toggleLanguage, pushToast } =
    useApp();
  const [popoverPinned, setPopoverPinned] = useState(false);
  const anchorRef = useRef<HTMLDivElement | null>(null);
  const navRef = useRef<HTMLElement | null>(null);
  const tabRefs = useRef<Partial<Record<AppTab, HTMLButtonElement | null>>>({});
  const showWizard = activeTab === 'wizard' || !view.account.every(Boolean) || !view.prefs.reward;
  const [indicator, setIndicator] = useState<{ left: number; width: number; animated: boolean }>({
    left: 0,
    width: 0,
    animated: false,
  });

  const measureIndicator = useCallback(
    (animate: boolean) => {
      if (view.demo) return;
      const btn = tabRefs.current[activeTab];
      if (!btn) return;
      setIndicator((prev) => {
        const nextLeft = btn.offsetLeft;
        const nextWidth = btn.offsetWidth;
        if (prev.left === nextLeft && prev.width === nextWidth) {
          return prev;
        }
        return {
          left: nextLeft,
          width: nextWidth,
          animated: animate && prev.width > 0,
        };
      });
    },
    [activeTab, view.demo]
  );

  useLayoutEffect(() => {
    measureIndicator(true);
  }, [measureIndicator, lang, reviewOrders.length]);

  useLayoutEffect(() => {
    if (view.demo) return;
    const navEl = navRef.current;
    if (!navEl || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(() => measureIndicator(false));
    observer.observe(navEl);
    for (const button of navEl.querySelectorAll('button[role="tab"]')) {
      observer.observe(button);
    }
    return () => observer.disconnect();
  }, [measureIndicator, showWizard, view.demo]);

  useEffect(() => {
    const onDocClick = (e: MouseEvent) => {
      if (popoverPinned && anchorRef.current && !anchorRef.current.contains(e.target as Node)) {
        setPopoverPinned(false);
      }
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && popoverPinned) {
        setPopoverPinned(false);
      }
    };
    document.addEventListener('mousedown', onDocClick);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('mousedown', onDocClick);
      document.removeEventListener('keydown', onKey);
    };
  }, [popoverPinned]);

  const degradedCount = SERVICE_KEYS.filter((k) => !isServiceReady(view.readiness[k])).length;
  const allReady = degradedCount === 0;

  const navItems: Array<{ id: AppTab; label: string; badge?: number }> = [
    { id: 'live', label: t.nav.live, badge: reviewOrders.length > 0 ? reviewOrders.length : undefined },
    { id: 'moderation', label: t.nav.moderation },
    { id: 'settings', label: t.nav.settings },
  ];
  if (showWizard) {
    navItems.push({ id: 'wizard', label: t.nav.wizard });
  }

  const handleCheckPlayer = async () => {
    try {
      await tauriApi.checkPlayer();
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const handleExitDemo = async () => {
    try {
      await tauriApi.exitDemo();
    } catch (err) {
      pushToast(String(err), 'danger');
    }
  };

  const getServiceMeta = (key: ServiceKey) => {
    const raw: CheckState = view.readiness[key] ?? 'Unchecked';
    const mapped = t.services.states[raw] ?? t.services.states.Unchecked;
    return { raw, ...mapped };
  };

  return (
    <header
      className="no-select relative z-40 grid h-[var(--titlebar-h)] shrink-0 grid-cols-[1fr_auto_1fr] items-center border-b border-veil bg-[rgba(14,13,17,0.8)] pl-3.5 backdrop-blur-md"
    >
      {/* LEFT: Home button, service status, and drag space */}
      <div className="flex h-full min-w-0 items-center gap-3">
        <button
          type="button"
          aria-label={`TrackBridge, ${t.nav.live}`}
          title={t.nav.live}
          onClick={() => setActiveTab('live')}
          className="-mx-1 flex h-8 shrink-0 cursor-pointer items-center gap-2 rounded-lg px-1 text-[13.5px] font-bold tracking-[-0.02em] text-ink hover:bg-[var(--btn-bg-hover)] active:bg-[var(--btn-bg-hover)] focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent motion-safe:transition-[transform,background-color] motion-safe:duration-150 motion-safe:ease-ui-out motion-safe:active:scale-[0.96]"
        >
          <span className="inline-flex text-accent" aria-hidden="true">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none">
              <rect x="2" y="13" width="3" height="7" rx="1.2" fill="currentColor" opacity="0.72" />
              <rect x="7" y="8" width="3" height="12" rx="1.2" fill="currentColor" />
              <rect x="12" y="4" width="3" height="16" rx="1.2" fill="currentColor" />
              <rect x="17" y="10" width="3" height="10" rx="1.2" fill="currentColor" opacity="0.82" />
            </svg>
          </span>
          <span>TrackBridge</span>
        </button>

        {/* 4-dot status pill ONLY (zero text label inside pill!) + hover/click Status Mini-Popover */}
        <div
          ref={anchorRef}
          data-open={popoverPinned ? 'true' : 'false'}
          className="tb-status-anchor relative inline-flex h-[var(--titlebar-h)] items-center"
        >
          <button
            type="button"
            aria-expanded={popoverPinned}
            aria-label={t.titlebar.statusTooltip}
            title={t.titlebar.statusTooltip}
            onClick={() => setPopoverPinned((prev) => !prev)}
            className={[
              'inline-flex h-7 items-center gap-1.5 rounded-full border px-2.5 cursor-pointer',
              'transition-[background-color,border-color] duration-150 ease-ui-out',
              'focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent',
              allReady
                ? 'border-[rgba(34,211,111,0.34)] bg-[rgba(34,211,111,0.1)]'
                : 'border-[rgba(244,114,133,0.45)] bg-[rgba(244,114,133,0.13)]',
            ].join(' ')}
          >
            {SERVICE_KEYS.map((key) => {
              const ready = isServiceReady(view.readiness[key]);
              const unchecked = isServiceUnchecked(view.readiness[key]);
              return (
                <span
                  key={key}
                  title={`${t.services[key]}: ${getServiceMeta(key).label}`}
                  className={[
                    'h-[7px] w-[7px] rounded-full transition-colors duration-150',
                    ready
                      ? 'bg-accent shadow-[0_0_0_1px_rgba(8,24,16,0.5)]'
                      : unchecked
                        ? 'bg-warn'
                        : 'bg-danger shadow-[0_0_0_2px_rgba(244,114,133,0.24)]',
                  ].join(' ')}
                />
              );
            })}
          </button>

          {/* Floating Smoked-Glass Status Mini-Popover */}
          <div
            role="dialog"
            aria-label={t.titlebar.servicesTitle}
            className="tb-popover tb-glass-heavy absolute top-[42px] left-0 z-50 flex w-[328px] flex-col gap-2 rounded-[13px] border border-veil-strong p-3 shadow-[0_20px_50px_rgba(0,0,0,0.68)]"
          >
            <div className="flex items-center justify-between border-b border-veil px-0.5 pb-2">
              <span className="text-[12px] font-bold text-ink">{t.titlebar.servicesTitle}</span>
              <span
                className={[
                  'text-[11.5px] font-semibold tabular-nums',
                  allReady ? 'text-accent' : 'text-danger',
                ].join(' ')}
              >
                {allReady ? t.titlebar.allReady : t.titlebar.needsAttention}
              </span>
            </div>

            <div className="flex flex-col gap-1.5">
              {SERVICE_KEYS.map((key) => {
                const meta = getServiceMeta(key);
                const ok = isServiceReady(meta.raw);
                const unchecked = isServiceUnchecked(meta.raw);
                return (
                  <div
                    key={key}
                    className={[
                      'flex items-start justify-between gap-2.5 rounded-[9px] border px-2.5 py-2',
                      ok
                        ? 'border-transparent bg-[rgba(246,243,238,0.03)]'
                        : unchecked
                          ? 'border-[var(--state-warn-border)] bg-[var(--state-warn-soft)]'
                          : 'border-[rgba(244,114,133,0.3)] bg-[rgba(244,114,133,0.09)]',
                    ].join(' ')}
                  >
                    <div className="flex min-w-0 items-start gap-2">
                      <span
                        className={[
                          'mt-1 h-2 w-2 shrink-0 rounded-full',
                          ok ? 'bg-accent' : unchecked ? 'bg-warn' : 'bg-danger',
                        ].join(' ')}
                      />
                      <div className="min-w-0">
                        <div className="text-[12.5px] font-semibold leading-tight text-ink">
                          {t.services[key]}
                        </div>
                        <div
                          className={[
                            'mt-0.5 text-[11.5px] leading-snug',
                            ok ? 'text-ink-muted' : unchecked ? 'text-[#FDE6B8]' : 'text-[#FCA5B3]',
                          ].join(' ')}
                        >
                          {meta.hint}
                        </div>
                      </div>
                    </div>
                    <span
                      className={[
                        'shrink-0 rounded-[5px] px-1.5 py-0.5 text-[11.5px] font-semibold',
                        ok
                          ? 'bg-[rgba(34,211,111,0.14)] text-accent'
                          : unchecked
                            ? 'bg-[var(--state-warn-soft)] text-warn'
                            : 'bg-[rgba(244,114,133,0.2)] text-danger',
                      ].join(' ')}
                    >
                      {meta.label}
                    </span>
                  </div>
                );
              })}
            </div>

            <div className="grid grid-cols-2 gap-2 border-t border-veil pt-2">
              <button
                type="button"
                disabled={view.demo}
                onClick={() => void handleCheckPlayer()}
                className="tb-btn h-7 px-2.5 text-[11.5px]"
              >
                {t.titlebar.checkPlayer}
              </button>
              <button
                type="button"
                disabled={view.demo}
                onClick={() => {
                  setPopoverPinned(false);
                  setActiveTab('wizard');
                }}
                className="tb-btn tb-btn-primary h-7 px-2.5 text-[11.5px]"
              >
                {t.titlebar.openWizard}
              </button>
            </div>
          </div>
        </div>
        <div className="h-full min-w-0 flex-1" data-tauri-drag-region />
      </div>

      {/* Centered navigation and animated tab indicator */}
      <nav
        ref={navRef}
        aria-label="Main navigation"
        className="relative inline-flex items-center justify-center gap-0.5 rounded-full border border-veil bg-[rgba(22,21,27,0.88)] p-[3px]"
      >
        {!view.demo && indicator.width > 0 && (
          <span
            aria-hidden="true"
            data-animated={indicator.animated ? 'true' : 'false'}
            className="tb-nav-indicator"
            style={{
              width: `${indicator.width}px`,
              transform: `translateX(${indicator.left}px)`,
            }}
          />
        )}
        {view.demo ? (
          <>
            <button
              type="button"
              role="tab"
              aria-selected={activeTab === 'live'}
              onClick={() => setActiveTab('live')}
              className="inline-flex h-[26px] items-center gap-1.5 rounded-full bg-[rgba(246,243,238,0.12)] px-3.5 text-[12.5px] font-semibold leading-none text-ink shadow-[inset_0_1px_0_rgba(246,243,238,0.08)] cursor-pointer"
            >
              <span>{t.nav.live}</span>
              {reviewOrders.length > 0 && (
                <span className="inline-flex h-[17px] tabular-nums min-w-[18px] items-center justify-center rounded-full bg-warn px-1.5 text-[11px] font-bold leading-none text-[#16151B]">
                  {reviewOrders.length}
                </span>
              )}
            </button>
            <button
              type="button"
              onClick={() => void handleExitDemo()}
              className="inline-flex h-[26px] items-center rounded-full px-3.5 text-[12.5px] font-semibold leading-none text-warn transition-colors duration-150 hover:bg-[rgba(246,176,73,0.14)] cursor-pointer"
            >
              {t.nav.exitDemo}
            </button>
          </>
        ) : (
          navItems.map((item) => {
            const isActive = activeTab === item.id;
            return (
              <button
                key={item.id}
                ref={(el) => {
                  tabRefs.current[item.id] = el;
                }}
                type="button"
                role="tab"
                aria-selected={isActive}
                onClick={() => setActiveTab(item.id)}
                className={[
                  'relative z-10 inline-flex h-[26px] items-center gap-1.5 rounded-full px-3.5 text-[12.5px] font-semibold leading-none whitespace-nowrap cursor-pointer',
                  'transition-[background-color,color] duration-150 ease-ui-out',
                  'focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent',
                  isActive
                    ? 'text-ink'
                    : 'text-ink-muted hover:bg-[rgba(246,243,238,0.05)] hover:text-ink',
                ].join(' ')}
              >
                <span>{item.label}</span>
                {item.badge != null && (
                  <span className="inline-flex h-[17px] tabular-nums min-w-[18px] items-center justify-center rounded-full bg-warn px-1.5 text-[11px] font-bold leading-none text-[#16151B]">
                    {item.badge}
                  </span>
                )}
              </button>
            );
          })
        )}
      </nav>

      {/* RIGHT: Drag spacer + DEMO pill + RU/EN toggle + Windows Caption Buttons */}
      <div className="flex h-full items-center justify-end gap-2">
        <div className="h-full flex-1" data-tauri-drag-region />
        {view.demo && (
          <span className="inline-flex h-[22px] items-center rounded-full border border-[var(--state-warn-border)] bg-[var(--state-warn-soft)] px-2 text-[11.5px] font-semibold text-warn">
            DEMO
          </span>
        )}

        <button
          type="button"
          disabled={view.demo}
          onClick={() => void toggleLanguage()}
          className="tb-btn h-[25px] px-2.5 text-[12px] text-ink-muted"
          title="RU / EN"
        >
          {lang.toUpperCase()}
        </button>

        <div className="ml-0.5 flex h-full items-stretch">
          <button
            type="button"
            aria-label={t.titlebar.minimize}
            title={t.titlebar.minimize}
            onClick={() => void tauriApi.windowMinimize()}
            className="tb-win-btn inline-flex h-full w-11 items-center justify-center text-ink-muted transition-colors duration-100 cursor-pointer"
          >
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
              <line x1="1" y1="5" x2="9" y2="5" stroke="currentColor" strokeWidth="1.15" />
            </svg>
          </button>
          <button
            type="button"
            aria-label={t.titlebar.maximize}
            title={t.titlebar.maximize}
            onClick={() => void tauriApi.windowToggleMaximize()}
            className="tb-win-btn inline-flex h-full w-11 items-center justify-center text-ink-muted transition-colors duration-100 cursor-pointer"
          >
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
              <rect
                x="1.5"
                y="1.5"
                width="7"
                height="7"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.15"
              />
            </svg>
          </button>
          <button
            type="button"
            aria-label={t.titlebar.close}
            title={t.titlebar.close}
            onClick={() => void tauriApi.windowClose()}
            className="tb-win-btn tb-win-btn-close inline-flex h-full w-11 items-center justify-center text-ink-muted transition-colors duration-100 cursor-pointer"
          >
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
              <line x1="1.5" y1="1.5" x2="8.5" y2="8.5" stroke="currentColor" strokeWidth="1.2" />
              <line x1="8.5" y1="1.5" x2="1.5" y2="8.5" stroke="currentColor" strokeWidth="1.2" />
            </svg>
          </button>
        </div>
      </div>
    </header>
  );
};
