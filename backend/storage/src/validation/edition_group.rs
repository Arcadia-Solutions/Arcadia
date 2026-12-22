use arcadia_common::error::{Error, Result};

use super::Validate;
use crate::models::edition_group::{EditedEditionGroup, Source, UserCreatedEditionGroup};

fn require_source(source: Option<&Source>) -> Result<()> {
    if source.is_none() {
        return Err(Error::RequiredFieldMissing("source"));
    }
    Ok(())
}

impl Validate for UserCreatedEditionGroup {
    fn validate(&self) -> Result<()> {
        require_source(self.source.as_ref())
    }
}

impl Validate for EditedEditionGroup {
    fn validate(&self) -> Result<()> {
        require_source(self.source.as_ref())
    }
}
