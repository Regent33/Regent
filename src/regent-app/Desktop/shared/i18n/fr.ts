import type { Translation } from './words';
import { core } from './fr/core';
import { shell } from './fr/shell';
import { messaging } from './fr/messaging';
import { butler } from './fr/butler';
import { chat } from './fr/chat';
import { settings } from './fr/settings';
import { skills } from './fr/skills';
import { cron } from './fr/cron';
import { artifacts } from './fr/artifacts';
import { profiles } from './fr/profiles';
import { board } from './fr/board';
import { graph } from './fr/graph';
import { workspace } from './fr/workspace';
import { create } from './fr/create';
import { fileLinks } from './fr/fileLinks';
import { jobs } from './fr/jobs';
import { effort } from './fr/effort';
import { appUpdate } from './fr/appUpdate';
import { commands } from './fr/commands';
import { turnError } from './fr/turnError';

export const words = {
  ...core,
  ...shell,
  ...messaging,
  ...butler,
  ...chat,
  ...settings,
  ...skills,
  ...cron,
  ...artifacts,
  ...profiles,
  ...board,
  ...graph,
  ...workspace,
  ...create,
  ...fileLinks,
  ...jobs,
  ...effort,
  ...appUpdate,
  ...commands,
  ...turnError,
} satisfies Translation;
