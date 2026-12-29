import React, { useEffect, useMemo } from 'react';
import { ConfirmDialog } from './components/ConfirmDialog';
import { DeviceAuthModal } from './components/DeviceAuthModal';
import { EventLogModal } from './components/EventLogModal';
import { Titlebar } from './components/Titlebar';
import { ToastHost } from './components/ToastHost';
import { computeCappedAura } from './lib/format';
import { AppProvider, useApp } from './store/appStore';
import { LiveDeskView } from './views/LiveDeskView';
import { ModerationView } from './views/ModerationView';
import { SettingsView } from './views/SettingsView';
import { SetupWizardView } from './views/SetupWizardView';

const AppShell: React.FC = () => {
  const { view, activeTab, journalOpen, devicePrompt, confirm } = useApp();

  const auraSeed =
    view.player?.item?.uri ||
    view.player?.item?.name ||
    view.player?.item?.album?.name ||
    null;

  const aura = useMemo(() => computeCappedAura(auraSeed), [auraSeed]);

  // Global "/" shortcut focuses queue search on Live Desk
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key !== '/' || e.ctrlKey || e.metaKey || e.altKey) return;
      if (activeTab !== 'live' || journalOpen || devicePrompt || confirm) return;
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
      const input = document.getElementById('tb-queue-search') as HTMLInputElement | null;
      if (input) {
        e.preventDefault();
        input.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [activeTab, journalOpen, devicePrompt, confirm]);

  return (
    <div
      className="relative flex h-screen w-screen flex-col overflow-hidden bg-room text-ink"
      style={
        {
          '--cover-aura': aura.primary,
          '--cover-aura-2': aura.secondary,
        } as React.CSSProperties
      }
    >
      {/* Luminance-capped dynamic cover aura (L <= 22%) */}
      <div className="tb-cover-aura" aria-hidden="true" />

      {/* Custom 44px Frameless Top Bar */}
      <Titlebar />

      {/* Zero-Scroll Viewport-Fitted Main Content Stage */}
      <main className="relative z-10 flex flex-1 min-h-0 flex-col overflow-hidden">
        {activeTab === 'moderation' && !view.demo ? (
          <ModerationView />
        ) : activeTab === 'settings' && !view.demo ? (
          <SettingsView />
        ) : activeTab === 'wizard' && !view.demo ? (
          <SetupWizardView />
        ) : (
          <LiveDeskView />
        )}
      </main>

      {/* Modals & Centered Bottom Toast Stack */}
      <EventLogModal />
      <DeviceAuthModal />
      <ConfirmDialog />
      <ToastHost />
    </div>
  );
};

export const App: React.FC = () => {
  return (
    <AppProvider>
      <AppShell />
    </AppProvider>
  );
};

export default App;
