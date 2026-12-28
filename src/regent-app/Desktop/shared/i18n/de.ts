import type { Translation } from './words';
import { core } from './de/core';
import { shell } from './de/shell';
import { messaging } from './de/messaging';
import { butler } from './de/butler';
import { chat } from './de/chat';
import { settings } from './de/settings';
import { skills } from './de/skills';
import { cron } from './de/cron';
import { artifacts } from './de/artifacts';
import { profiles } from './de/profiles';
import { board } from './de/board';
import { graph } from './de/graph';
import { workspace } from './de/workspace';
import { create } from './de/create';
import { fileLinks } from './de/fileLinks';
import { jobs } from './de/jobs';
import { effort } from './de/effort';
import { appUpdate } from './de/appUpdate';
import { commands } from './de/commands';
import { turnError } from './de/turnError';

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
