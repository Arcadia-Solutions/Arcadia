use arcadia_common::error::{Error, Result};

use super::Validate;
use crate::models::torrent::{EditedTorrent, UploadedTorrent};

fn require_container(container: &str) -> Result<()> {
    if container.is_empty() {
        return Err(Error::RequiredFieldMissing("container"));
    }
    Ok(())
}

impl Validate for UploadedTorrent {
    fn validate(&self) -> Result<()> {
        require_container(&self.container)
    }
}

impl Validate for EditedTorrent {
    fn validate(&self) -> Result<()> {
        require_container(&self.container)
    }
}
