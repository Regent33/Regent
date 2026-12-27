import type { Translation } from './words';
import { core } from './fil/core';
import { shell } from './fil/shell';
import { messaging } from './fil/messaging';
import { butler } from './fil/butler';
import { chat } from './fil/chat';
import { settings } from './fil/settings';
import { skills } from './fil/skills';
import { cron } from './fil/cron';
import { artifacts } from './fil/artifacts';
import { profiles } from './fil/profiles';
import { board } from './fil/board';
import { graph } from './fil/graph';
import { workspace } from './fil/workspace';
import { create } from './fil/create';
import { fileLinks } from './fil/fileLinks';
import { jobs } from './fil/jobs';
import { effort } from './fil/effort';
import { appUpdate } from './fil/appUpdate';
import { commands } from './fil/commands';
import { turnError } from './fil/turnError';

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
