// The first field is the default for --token-stdin. Names match the deacon's
// webhook registry and the Telegram poller's environment.
export interface GatewayPlatform {
  readonly id: string;
  readonly required: readonly [string, ...string[]];
  readonly optional?: readonly string[];
}

export const GATEWAY_PLATFORMS: readonly GatewayPlatform[] = [
  {
    id: "telegram",
    required: ["REGENT_TELEGRAM_TOKEN"],
    optional: ["REGENT_TELEGRAM_ALLOWED_USERS"],
  },
  // The bot token is the chat; the public key adds slash commands.
  { id: "discord", required: ["REGENT_DISCORD_TOKEN"], optional: ["DISCORD_PUBLIC_KEY"] },
  { id: "slack", required: ["SLACK_BOT_TOKEN", "SLACK_SIGNING_SECRET"] },
  {
    id: "whatsapp",
    required: ["WHATSAPP_ACCESS_TOKEN", "WHATSAPP_APP_SECRET", "WHATSAPP_PHONE_NUMBER_ID"],
  },
  { id: "messenger", required: ["MESSENGER_PAGE_TOKEN", "MESSENGER_APP_SECRET"] },
  { id: "line", required: ["LINE_CHANNEL_ACCESS_TOKEN", "LINE_CHANNEL_SECRET"] },
  {
    id: "mattermost",
    required: ["MATTERMOST_BOT_TOKEN", "MATTERMOST_URL", "MATTERMOST_VERIFY_TOKEN"],
  },
  {
    id: "twilio_sms",
    required: ["TWILIO_AUTH_TOKEN", "TWILIO_ACCOUNT_SID", "TWILIO_FROM_NUMBER"],
  },
  { id: "twilio_voice", required: ["TWILIO_AUTH_TOKEN", "TWILIO_VOICE_GREETING"] },
  { id: "teams", required: ["TEAMS_OUTGOING_SECRET"] },
  {
    id: "feishu",
    required: ["FEISHU_VERIFICATION_TOKEN"],
    optional: ["FEISHU_ENCRYPT_KEY", "FEISHU_TENANT_TOKEN"],
  },
  {
    id: "wechat",
    required: ["WECHAT_TOKEN"],
    optional: ["WECHAT_ENCODING_AES_KEY", "WECHAT_ACCESS_TOKEN"],
  },
  {
    id: "wecom",
    required: ["WECOM_TOKEN", "WECOM_ENCODING_AES_KEY", "WECOM_AGENT_ID"],
    optional: ["WECOM_ACCESS_TOKEN"],
  },
  {
    id: "email",
    required: ["MAILGUN_API_KEY", "MAILGUN_SIGNING_KEY", "MAILGUN_DOMAIN", "MAILGUN_FROM"],
  },
  // Outbound delivery can work without the ingress verification fields.
  {
    id: "jira",
    required: ["JIRA_API_TOKEN", "JIRA_EMAIL", "JIRA_BASE_URL", "JIRA_WEBHOOK_SECRET"],
  },
  {
    id: "azure_devops",
    required: [
      "AZURE_DEVOPS_PAT",
      "AZURE_DEVOPS_ORG_URL",
      "AZURE_DEVOPS_BASIC_USER",
      "AZURE_DEVOPS_BASIC_PASS",
    ],
  },
  { id: "trello", required: ["TRELLO_TOKEN", "TRELLO_API_KEY", "TRELLO_API_SECRET"] },
  { id: "google_chat", required: ["GCHAT_AUDIENCE"] },
];
