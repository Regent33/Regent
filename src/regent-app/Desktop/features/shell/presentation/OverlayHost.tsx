'use client';
// Mounts the active route-replacing overlay (Settings, Skills) above the shell
// content, which stays mounted behind it. The command palette keeps its own
// chrome (CommandPalette); this host only drives the full-surface overlays.
import { t } from '@/shared/i18n/t';
import { Guard } from '@/shared/ui/Guard';
import { Overlay } from '@/shared/ui/Overlay';
import { close, useCurrentOverlay } from '@/shared/state/overlays';
import { SettingsView } from '@/features/settings/presentation/SettingsView';
import { SkillsView } from '@/features/skills/presentation/SkillsView';
import { usePresence } from '@/shared/ui/usePresence';

export function OverlayHost() {
  // Stays up while it shrinks back (app/popups.css).
  const { shown: current, closing } = usePresence(useCurrentOverlay());

  if (current === 'settings') {
    return (
      <Overlay label={t().pages.settings} closeLabel={t().shell.titlebar.close} onClose={close} closing={closing}>
        <Guard><SettingsView /></Guard>
      </Overlay>
    );
  }
  if (current === 'skills') {
    return (
      <Overlay label={t().pages.skills} closeLabel={t().shell.titlebar.close} onClose={close} closing={closing}>
        <Guard><SkillsView /></Guard>
      </Overlay>
    );
  }
  return null;
}
