'use client';
// The menu at the left: where everything is. Under 1180 px it keeps its signs
// and drops its words (app/paper.css).
import type { ComponentType } from 'react';
import { t } from '@/shared/i18n/t';
import { usePathname, useRouter } from '@/shared/infrastructure/router/adapter';
import { closeButler, toggleButler, useButlerOpen } from '@/shared/state/butler';
import { open as openOverlay, useCurrentOverlay } from '@/shared/state/overlays';
import { showChats } from '@/shared/state/rail';
import { lastChat } from '@/shared/state/tabs';
import type { IconProps } from '@/shared/ui/iconBase';
import { ButlerIcon, ChevronDownIcon, SearchIcon } from '@/shared/ui/icons';
import {
  ProfilesIcon,
  ArtifactsIcon,
  ChatsIcon,
  GraphNodesIcon,
  KanbanIcon,
  MessagingIcon,
  PaletteIcon,
  ScheduleIcon,
  SettingsIcon,
  SkillsIcon,
} from '@/shared/ui/iconsShell';
import { RobotIcon } from '@/shared/ui/iconsSettings';
import { RailGlide } from '@/shared/ui/RailGlide';
import { RegentPicture } from '@/features/shell/presentation/RegentPicture';
import { MAIN_PROFILE, useWho } from '@/features/shell/viewmodels/useWho';
import { NamedPicture } from '@/shared/ui/shades/NamedPicture';
import { ShellButton } from '@/features/shell/presentation/ShellButton';
import { personName } from '@/shared/ui/personName';

function Item({ icon: Icon, label, here = false, onClick }: {
  icon: ComponentType<IconProps>;
  label: string;
  here?: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      aria-current={here ? 'page' : undefined}
      className={`group relative flex h-8.25 w-full shrink-0 cursor-pointer items-center gap-2.75 rounded-md px-2.25 text-left text-[13.5px] font-medium transition-[color,scale] duration-150 active:scale-[0.985] max-[1180px]:w-10 max-[1180px]:justify-center max-[1180px]:px-0 ${
        here
          ? 'text-text-primary [&>svg]:text-accent'
          : 'text-text-secondary hover:bg-hover hover:text-text-primary'
      }`}
      onClick={onClick}
    >
      <Icon className="size-4.25 shrink-0" />
      <span className="rail-name truncate">{label}</span>
    </button>
  );
}

export function NavRail() {
  const s = t().shell.rail;
  const router = useRouter();
  const path = usePathname();
  const calling = useButlerOpen();
  const overlay = useCurrentOverlay();
  const who = useWho();
  // Another page ends the call, as its own Close button does.
  const go = (href: string) => {
    closeButler();
    router.push(href);
  };
  const at = (href: string) => !calling && path.startsWith(href);
  const chats = () => {
    if (calling || path !== '/') go(lastChat());
    showChats(true);
  };

  return (
    <nav aria-label={s.label} className="rail relative flex min-h-0 flex-col gap-0.5 px-2 pb-2">
      <RailGlide on={`${calling} ${path} ${overlay}`} radius="rounded-md" className="bg-sel shadow-[inset_0_1px_0_var(--edge)]" />
      <div
        data-tauri-drag-region
        className="rail-top mb-3.5 flex h-10 shrink-0 items-center gap-0.5 pl-8.5 max-[1180px]:mb-1.5 max-[1180px]:h-auto max-[1180px]:pt-10 max-[1180px]:pl-0"
      >
        <button
          type="button"
          title={s.profileHint}
          className="flex h-10 min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-md pr-1.5 pl-1 text-left hover:bg-hover max-[1180px]:px-1.25"
          onClick={() => go('/profiles')}
        >
          {who === MAIN_PROFILE ? (
            <RegentPicture />
          ) : (
            <span aria-hidden className="regent-picture grid size-7.5 shrink-0 place-items-center overflow-hidden rounded-lg">
              <NamedPicture owner="profile" name={who} px={2} />
            </span>
          )}
          <span className="min-w-0 flex-1 truncate text-sm font-semibold first-letter:uppercase max-[1180px]:sr-only">{who === MAIN_PROFILE ? s.profile : personName(who)}</span>
          <ChevronDownIcon className="size-3.5 shrink-0 text-text-tertiary max-[1180px]:hidden" />
        </button>
        <ShellButton label={s.search} hint={`${s.search} (Ctrl K)`} className="max-[1180px]:hidden" onClick={() => openOverlay('palette')}>
          <SearchIcon className="size-4.25" />
        </ShellButton>
      </div>
      <div className="hidden max-[1180px]:block">
        <Item icon={SearchIcon} label={`${s.search} (Ctrl K)`} here={overlay === 'palette'} onClick={() => openOverlay('palette')} />
      </div>
      <Item icon={ChatsIcon} label={s.chats} here={!calling && path === '/'} onClick={chats} />
      <Item icon={PaletteIcon} label={s.create} here={at('/create')} onClick={() => go('/create')} />
      <Item icon={ProfilesIcon} label={s.profiles} here={at('/profiles')} onClick={() => go('/profiles')} />
      <Item icon={RobotIcon} label={s.agents} here={at('/agents')} onClick={() => go('/agents')} />
      <Item icon={KanbanIcon} label={s.kanban} here={at('/kanban')} onClick={() => go('/kanban')} />
      <Item icon={SkillsIcon} label={s.skills} here={overlay === 'skills'} onClick={() => openOverlay('skills')} />
      <Item icon={MessagingIcon} label={s.messaging} here={at('/messaging')} onClick={() => go('/messaging')} />
      <Item icon={ScheduleIcon} label={s.schedule} here={at('/cron')} onClick={() => go('/cron')} />
      <Item icon={ArtifactsIcon} label={s.artifacts} here={at('/artifacts')} onClick={() => go('/artifacts')} />
      <Item icon={GraphNodesIcon} label={s.graph} here={at('/graph')} onClick={() => go('/graph')} />
      <span data-tauri-drag-region className="flex-1" />
      <Item icon={ButlerIcon} label={s.butler} here={calling} onClick={() => !calling && toggleButler()} />
      <Item icon={SettingsIcon} label={s.settings} here={overlay === 'settings'} onClick={() => openOverlay('settings')} />
    </nav>
  );
}
