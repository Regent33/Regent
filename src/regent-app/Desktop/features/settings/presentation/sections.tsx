'use client';
// Every page of Settings, in the order of its menu: what you see and hear first,
// then the models, what Regent reaches, what it may do, and the rest. `words` are
// what somebody would type to find a control inside the page.
import type { ComponentType, ReactNode } from 'react';
import type { IconProps } from '@/shared/ui/iconBase';
import { ArchiveIcon, ChatsIcon, MessagingIcon } from '@/shared/ui/iconsShell';
import {
  AppearanceIcon,
  InfoIcon,
  KeyIcon,
  LockIcon,
  LogsIcon,
  MemoryIcon,
  ModelIcon,
  PictureIcon,
  PlugIcon,
  ShieldIcon,
  SlidersIcon,
  VoiceIcon,
  WorkspaceIcon,
} from '@/shared/ui/iconsSettings';
import { AboutSection } from '@/features/settings/presentation/AboutSection';
import { AdvancedSection } from '@/features/settings/presentation/AdvancedSection';
import { ApiKeysSection } from '@/features/settings/presentation/ApiKeysSection';
import { AppearanceSection } from '@/features/settings/presentation/AppearanceSection';
import { ArchivedSection } from '@/features/settings/presentation/ArchivedSection';
import { ChatSection } from '@/features/settings/presentation/ChatSection';
import { GatekeeperSection } from '@/features/settings/presentation/GatekeeperSection';
import { GatewaySection } from '@/features/settings/presentation/GatewaySection';
import { GenerationSection } from '@/features/settings/presentation/GenerationSection';
import { LogsSection } from '@/features/settings/presentation/LogsSection';
import { McpSection } from '@/features/settings/presentation/McpSection';
import { MemorySection } from '@/features/settings/presentation/MemorySection';
import { ModelSection } from '@/features/settings/presentation/ModelSection';
import { SafetySection } from '@/features/settings/presentation/SafetySection';
import { VoiceSection } from '@/features/settings/presentation/VoiceSection';
import { WorkspaceSection } from '@/features/settings/presentation/WorkspaceSection';
import type { t } from '@/shared/i18n/t';

export type SectionId = keyof ReturnType<typeof t>['settings']['sections'];

export interface SettingsPage {
  readonly id: SectionId;
  readonly Icon: ComponentType<IconProps>;
  readonly words: string;
  readonly view: (go: (id: SectionId) => void) => ReactNode;
}

export const GROUPS: readonly (readonly SettingsPage[])[] = [
  [
    { id: 'appearance', Icon: AppearanceIcon, words: 'language font letters size theme dark light system mode color display glass frosted transparent picture character face voice call butler dots panel', view: () => <AppearanceSection /> },
    { id: 'voice', Icon: VoiceIcon, words: 'device permissions access jev speech asr tts provider model whisper microphone camera webcam speak listen', view: (go) => <VoiceSection onJev={() => go('gatekeeper')} /> },
    { id: 'chat', Icon: ChatsIcon, words: 'thinking import old chats history claude code codex', view: () => <ChatSection /> },
  ],
  [
    { id: 'model', Icon: ModelIcon, words: 'image recognition vision reasoning effort ultra thinking swarm agents screenshot provider claude catalog switch current', view: () => <ModelSection /> },
    { id: 'apiKeys', Icon: KeyIcon, words: 'password login credential secret token provider env anthropic openai local ollama this computer offline', view: (go) => <ApiKeysSection onJev={() => go('gatekeeper')} /> },
    { id: 'generation', Icon: PictureIcon, words: 'image video picture clip generate openrouter openai higgsfield provider model price', view: () => <GenerationSection /> },
    { id: 'memory', Icon: MemoryIcon, words: 'pending approve reject pin forget stored', view: () => <MemorySection /> },
  ],
  [
    { id: 'mcp', Icon: PlugIcon, words: 'mcp server model context protocol catalog custom tools allowlist chat platforms stdio http url command', view: () => <McpSection /> },
    { id: 'gateway', Icon: MessagingIcon, words: 'platform telegram slack discord whatsapp messenger webhook', view: () => <GatewaySection /> },
    { id: 'workspace', Icon: WorkspaceIcon, words: 'memory home directory embeddings semantic', view: () => <WorkspaceSection /> },
  ],
  [
    { id: 'safety', Icon: ShieldIcon, words: 'sandbox jail native vm virtual machine proxy domains blocked requests network labels permission tool auto approve approval yolo full automatic unattended', view: () => <SafetySection /> },
    { id: 'gatekeeper', Icon: LockIcon, words: 'jev typesafe local ollama lm studio this computer model shadow watch consent decisions fast', view: () => <GatekeeperSection /> },
    { id: 'advanced', Icon: SlidersIcon, words: 'cron tick interval scheduler config context window max tokens compaction trigger protect turn limit context.max_tokens context.trigger_fraction context.protect_last_n limits.max_turn_tokens cron.tick_interval_secs', view: () => <AdvancedSection /> },
  ],
  [
    { id: 'archived', Icon: ArchiveIcon, words: 'unarchive delete session', view: () => <ArchivedSection /> },
    { id: 'logs', Icon: LogsIcon, words: 'log errors warnings debug output history engine voice gateway problem search', view: () => <LogsSection /> },
    { id: 'about', Icon: InfoIcon, words: 'version build report problem bug diagnostics debug support', view: () => <AboutSection /> },
  ],
];

/** The short words on a page, in the owner's language: labels, not explanations. */
export const labelsOf = (value: unknown): string =>
  typeof value === 'string' ? (value.length < 40 ? value : '') : typeof value === 'object' && value !== null ? Object.values(value).map(labelsOf).join(' ') : '';

/** The menu with only what the search finds; a group with nothing left is gone. */
export function findPages(query: string, label: (id: SectionId) => string, on: (id: SectionId) => string = () => ''): readonly (readonly SettingsPage[])[] {
  const q = query.trim().toLowerCase();
  if (q === '') return GROUPS;
  return GROUPS.map((group) =>
    group.filter((page) => `${label(page.id)} ${page.words} ${on(page.id)}`.toLowerCase().includes(q)),
  ).filter((group) => group.length > 0);
}
