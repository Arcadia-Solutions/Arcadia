use arcadia_common::error::{Error, Result};

use super::{Validate, require_not_blank};
use crate::models::archive_container::{EditedArchiveContainer, UserCreatedArchiveContainer};

fn validate_name_and_max_size(name: &str, max_size: i64) -> Result<()> {
    require_not_blank(
        name,
        Error::InvalidArchiveContainer("name must not be empty".to_string()),
    )?;
    if name.chars().count() > 255 {
        return Err(Error::InvalidArchiveContainer(
            "name must be at most 255 characters long".to_string(),
        ));
    }
    if max_size <= 0 {
        return Err(Error::InvalidArchiveContainer(
            "max_size must be positive".to_string(),
        ));
    }
    Ok(())
}

impl Validate for UserCreatedArchiveContainer {
    fn validate(&self) -> Result<()> {
        validate_name_and_max_size(&self.name, self.max_size)
    }
}

impl Validate for EditedArchiveContainer {
    fn validate(&self) -> Result<()> {
        validate_name_and_max_size(&self.name, self.max_size)
    }
}
