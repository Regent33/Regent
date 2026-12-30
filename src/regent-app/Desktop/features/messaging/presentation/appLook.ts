// The name and the sign of each messaging app. One Regent doesn't know keeps
// its own name.
import type { ReactNode } from 'react';
import type { IconProps } from '@/shared/ui/iconBase';
import * as Icon from './platformIcons';

export interface AppLook {
  readonly name: string;
  readonly Icon: (p: IconProps) => ReactNode;
}

const LOOKS: Record<string, AppLook> = {
  telegram: { name: 'Telegram', Icon: Icon.Telegram },
  discord: { name: 'Discord', Icon: Icon.Discord },
  slack: { name: 'Slack', Icon: Icon.Slack },
  whatsapp: { name: 'WhatsApp', Icon: Icon.Whatsapp },
  messenger: { name: 'Messenger', Icon: Icon.Messenger },
  line: { name: 'LINE', Icon: Icon.Line },
  mattermost: { name: 'Mattermost', Icon: Icon.Chat },
  twilio_sms: { name: 'Text messages', Icon: Icon.Twilio },
  twilio_voice: { name: 'Phone calls', Icon: Icon.Phone },
  teams: { name: 'Teams', Icon: Icon.Teams },
  feishu: { name: 'Feishu', Icon: Icon.Chat },
  wechat: { name: 'WeChat', Icon: Icon.Wechat },
  wecom: { name: 'WeCom', Icon: Icon.Wechat },
  email: { name: 'Email', Icon: Icon.Mail },
  jira: { name: 'Jira', Icon: Icon.Jira },
  azure_devops: { name: 'Azure DevOps', Icon: Icon.Azure },
  trello: { name: 'Trello', Icon: Icon.Trello },
  google_chat: { name: 'Google Chat', Icon: Icon.Google },
};

export const appLook = (id: string): AppLook => LOOKS[id] ?? { name: id, Icon: Icon.Chat };
