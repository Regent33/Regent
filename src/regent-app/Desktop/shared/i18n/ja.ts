import type { Translation } from './words';
import { core } from './ja/core';
import { shell } from './ja/shell';
import { messaging } from './ja/messaging';
import { butler } from './ja/butler';
import { chat } from './ja/chat';
import { settings } from './ja/settings';
import { skills } from './ja/skills';
import { cron } from './ja/cron';
import { artifacts } from './ja/artifacts';
import { profiles } from './ja/profiles';
import { board } from './ja/board';
import { graph } from './ja/graph';
import { workspace } from './ja/workspace';
import { create } from './ja/create';
import { fileLinks } from './ja/fileLinks';
import { jobs } from './ja/jobs';
import { effort } from './ja/effort';
import { appUpdate } from './ja/appUpdate';
import { commands } from './ja/commands';
import { turnError } from './ja/turnError';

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
