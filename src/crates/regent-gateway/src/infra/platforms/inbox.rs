//! A file somebody sent in a chat: kept where that conversation can open it,
//! and named in the turn, which is what `vision_analyze` and `read_document`
//! take.

use crate::application::guest::{conversation_for, guest_area, is_guest};
use crate::domain::auth::Role;
use crate::domain::entities::build_session_key;
use crate::domain::errors::GatewayError;
use std::path::{Path, PathBuf};

/// The turn a file starts. Never fails: a file that couldn't be fetched becomes
/// a note the model can relay, because dropping the turn means silence.
pub(super) fn described(
    kept: Result<PathBuf, GatewayError>,
    name: Option<&str>,
    caption: &str,
) -> String {
    let caption = caption.trim();
    match kept {
        Ok(path) => {
            let intro = if caption.is_empty() {
                "The user sent you a file."
            } else {
                "The user sent you a file with this message:"
            };
            // Naming the tools here is deliberate: without it a model that
            // CAN see the file still tends to answer "I can't open files".
            format!(
                "{intro} {caption}\n\n[attachment saved to: {}]\nLook at it yourself before \
                 replying — vision_analyze for images, read_document for PDFs/Office files.",
                path.display()
            )
        }
        Err(error) => {
            tracing::warn!(%error, "attachment download failed");
            let named = name.unwrap_or("the file");
            format!(
                "The user tried to send {named}{}{caption}, but it couldn't be downloaded \
                 ({error}). Tell them, and suggest resending it or sharing a path.",
                if caption.is_empty() { "" } else { " with: " },
            )
        }
    }
}

/// Saves `bytes` in the inbox of the conversation `chat_id` has as a `role`.
pub(super) async fn keep(
    home: &Path,
    (platform, chat_id, role): (&str, &str, Role),
    (name, id): (Option<&str>, &str),
    bytes: &[u8],
) -> Result<PathBuf, GatewayError> {
    let dir = inbox(
        home,
        &conversation_for(role, build_session_key(platform, chat_id)),
    );
    let failed = |what: &str, at: &Path, e: std::io::Error| {
        GatewayError::Transport(format!("{what} {}: {e}", at.display()))
    };
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| failed("create", &dir, e))?;
    let path = dir.join(unique_name(name, id));
    tokio::fs::write(&path, bytes)
        .await
        .map_err(|e| failed("write", &path, e))?;
    Ok(path)
}

/// `inbox` in the conversation's own area, where its model can read the file
/// and `send_file` can send it. A guest's is not the operators'.
fn inbox(home: &Path, conversation: &str) -> PathBuf {
    let area = match is_guest(conversation) {
        false => home.join("artifacts").join(regent_tools::CHAT_ARTIFACTS),
        true => guest_area(home, conversation),
    };
    area.join("inbox")
}

/// A collision-free, path-safe file name. A piece of the platform's file id
/// keeps two `photo.jpg`s apart; stripping directory separators keeps a hostile
/// name from escaping the inbox.
fn unique_name(name: Option<&str>, id: &str) -> String {
    let tag: String = id
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(8)
        .collect();
    let raw = name.unwrap_or("photo.jpg");
    let safe: String = raw
        .chars()
        .map(|c| match c.is_alphanumeric() || "._- ".contains(c) {
            true => c,
            false => '_',
        })
        .collect();
    let safe = match safe.trim_matches(['.', ' ']) {
        "" => "file",
        safe => safe,
    };
    match safe.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}-{tag}.{ext}"),
        None => format!("{safe}-{tag}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_names_are_unique_and_cannot_escape_the_inbox() {
        // Same name from two messages must not overwrite each other.
        let a = unique_name(Some("photo.jpg"), "AgACAgQAAx0");
        let b = unique_name(Some("photo.jpg"), "BbBBBgQAAx1");
        assert_ne!(a, b);
        assert!(a.ends_with(".jpg"), "extension preserved: {a}");
        // A hostile sender-supplied name stays a single file name.
        let evil = unique_name(Some("../../.ssh/authorized_keys"), "id123456");
        assert!(!evil.contains('/') && !evil.contains('\\'), "got {evil}");
        assert!(!evil.starts_with('.'), "got {evil}");
        // Photos have no name at all.
        assert!(unique_name(None, "id123456").starts_with("photo-"));
    }

    #[tokio::test]
    async fn a_guests_file_lands_in_the_guests_own_folder() {
        let home = tempfile::tempdir().unwrap();
        let file = (Some("a.txt"), "id1");
        let guest = ("telegram", "42", Role::Guest);
        let kept = keep(home.path(), guest, file, b"x").await.unwrap();
        // The folder their conversation in the engine is jailed to.
        assert!(kept.starts_with(guest_area(home.path(), "telegram:42#guest")));
        let own = ("telegram", "42", Role::Operator);
        let kept = keep(home.path(), own, file, b"x").await.unwrap();
        let area = home.path().join("artifacts").join("chat").join("inbox");
        assert_eq!(kept.parent(), Some(area.as_path()));
    }
}
