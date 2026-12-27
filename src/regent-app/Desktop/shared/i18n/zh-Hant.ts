import type { Translation } from './words';
import { core } from './zh-Hant/core';
import { shell } from './zh-Hant/shell';
import { messaging } from './zh-Hant/messaging';
import { butler } from './zh-Hant/butler';
import { chat } from './zh-Hant/chat';
import { settings } from './zh-Hant/settings';
import { skills } from './zh-Hant/skills';
import { cron } from './zh-Hant/cron';
import { artifacts } from './zh-Hant/artifacts';
import { profiles } from './zh-Hant/profiles';
import { board } from './zh-Hant/board';
import { graph } from './zh-Hant/graph';
import { workspace } from './zh-Hant/workspace';
import { create } from './zh-Hant/create';
import { fileLinks } from './zh-Hant/fileLinks';
import { jobs } from './zh-Hant/jobs';
import { effort } from './zh-Hant/effort';
import { appUpdate } from './zh-Hant/appUpdate';
import { commands } from './zh-Hant/commands';
import { turnError } from './zh-Hant/turnError';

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
