//! Where a page that is tried out lies, and what it may load.

use crate::domain::error::MediaError;
use crate::infra::network::{allowed, of_server};
use crate::infra::paths::plain;
use std::path::{Path, PathBuf};
use url::Url;

/// Where the page is, and all that it may load.
#[derive(Debug, Clone)]
pub enum Place {
    /// An address of the one server on `port`.
    Server { url: String, port: u16 },
    /// A file, with what lies in `folder`.
    File { url: String, folder: PathBuf },
}

impl Place {
    /// Whether the page may load what is at `url`.
    pub(super) fn may_load(&self, url: &str) -> bool {
        match self {
            Place::Server { port, .. } => {
                of_server(url, *port) || (!url.starts_with("file:") && allowed(url, "".as_ref()))
            }
            Place::File { folder, .. } => allowed(url, folder),
        }
    }

    pub(super) fn url(&self) -> &str {
        let (Place::Server { url, .. } | Place::File { url, .. }) = self;
        url
    }

    /// `None`: no address of a server on this computer.
    #[must_use]
    pub fn server(url: &str) -> Option<Place> {
        let port = Url::parse(url).ok()?.port_or_known_default()?;
        let here = url.starts_with("http:") && of_server(url, port);
        here.then(|| Place::Server {
            url: url.to_owned(),
            port,
        })
    }

    pub fn file(path: &Path, folder: PathBuf) -> Result<Place, MediaError> {
        let plain = plain(path.to_owned());
        let url = Url::from_file_path(&plain)
            .map_err(|()| MediaError::Invalid(format!("{} can't be opened", plain.display())))?;
        Ok(Place::File {
            url: url.into(),
            folder,
        })
    }
}
