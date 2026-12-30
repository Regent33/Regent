import type { Translation } from './words';
import { core } from './ru/core';
import { shell } from './ru/shell';
import { messaging } from './ru/messaging';
import { butler } from './ru/butler';
import { chat } from './ru/chat';
import { settings } from './ru/settings';
import { skills } from './ru/skills';
import { cron } from './ru/cron';
import { artifacts } from './ru/artifacts';
import { profiles } from './ru/profiles';
import { board } from './ru/board';
import { graph } from './ru/graph';
import { workspace } from './ru/workspace';
import { create } from './ru/create';
import { fileLinks } from './ru/fileLinks';
import { jobs } from './ru/jobs';
import { effort } from './ru/effort';
import { appUpdate } from './ru/appUpdate';
import { commands } from './ru/commands';
import { turnError } from './ru/turnError';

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
