pub mod platforms;
pub mod seen;
pub mod send;

/// Every request error leaves its address behind here. For Telegram, WeChat
/// and WeCom the address carries the bot's token, and an error can end up in a
/// log, in the model's context, or back in the chat.
impl From<reqwest::Error> for crate::domain::errors::GatewayError {
    fn from(error: reqwest::Error) -> Self {
        let decode = error.is_decode();
        let text = error.without_url().to_string();
        if decode {
            Self::Parse(text)
        } else {
            Self::Transport(text)
        }
    }
}
