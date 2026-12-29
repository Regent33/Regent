# Telegram gateway setup, June 20, 2026

The original setup exposed a bot token in chat and command arguments. The
token and personal account IDs have been removed from this note. Older
copies, history and logs may still contain them. Treat the token as exposed.
If it is still active, revoke it in BotFather and issue a replacement.
Rotation and a live gateway restart were never confirmed in this session.

The original allowlist separated IDs with spaces. The gateway splits on
commas. Use a comma-separated list of numeric Telegram user IDs and pipe
the replacement token from a local secret source. Keep credentials out of
chat, commands, tracked files and screenshots.

See [Messaging setup](../../../docs/QUICKSTART.md) for the
current CLI commands, authorization checks and startup steps. The gateway
process runs separately from the engine. Its status only indicates that
the local process is running.
