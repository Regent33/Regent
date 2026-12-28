import type { Translation } from './words';
import { core } from './zh/core';
import { shell } from './zh/shell';
import { messaging } from './zh/messaging';
import { butler } from './zh/butler';
import { chat } from './zh/chat';
import { settings } from './zh/settings';
import { skills } from './zh/skills';
import { cron } from './zh/cron';
import { artifacts } from './zh/artifacts';
import { profiles } from './zh/profiles';
import { board } from './zh/board';
import { graph } from './zh/graph';
import { workspace } from './zh/workspace';
import { create } from './zh/create';
import { fileLinks } from './zh/fileLinks';
import { jobs } from './zh/jobs';
import { effort } from './zh/effort';
import { appUpdate } from './zh/appUpdate';
import { commands } from './zh/commands';
import { turnError } from './zh/turnError';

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
