import type { Translation } from './words';
import { core } from './es/core';
import { shell } from './es/shell';
import { messaging } from './es/messaging';
import { butler } from './es/butler';
import { chat } from './es/chat';
import { settings } from './es/settings';
import { skills } from './es/skills';
import { cron } from './es/cron';
import { artifacts } from './es/artifacts';
import { profiles } from './es/profiles';
import { board } from './es/board';
import { graph } from './es/graph';
import { workspace } from './es/workspace';
import { create } from './es/create';
import { fileLinks } from './es/fileLinks';
import { jobs } from './es/jobs';
import { effort } from './es/effort';
import { appUpdate } from './es/appUpdate';
import { commands } from './es/commands';
import { turnError } from './es/turnError';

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
