use arcadia_common::error::{Error, Result};

use super::{Validate, require_not_blank};
use crate::models::site_highlight::{CreateSiteHighlight, EditSiteHighlight};

fn validate_alias(alias: &str) -> Result<()> {
    require_not_blank(
        alias,
        Error::InvalidSiteHighlight("alias must not be empty".to_string()),
    )
}

fn require_positive(value: i64, field_name: &str) -> Result<()> {
    if value <= 0 {
        return Err(Error::InvalidSiteHighlight(format!(
            "{field_name} must be positive"
        )));
    }
    Ok(())
}

impl Validate for CreateSiteHighlight {
    fn validate(&self) -> Result<()> {
        validate_alias(&self.alias)?;
        require_positive(self.item_id, "item_id")?;
        require_positive(self.forum_thread_id, "forum_thread_id")
    }
}

/// Only the fields being changed are checked
impl Validate for EditSiteHighlight {
    fn validate(&self) -> Result<()> {
        if let Some(alias) = &self.alias {
            validate_alias(alias)?;
        }
        if let Some(item_id) = self.item_id {
            require_positive(item_id, "item_id")?;
        }
        if let Some(forum_thread_id) = self.forum_thread_id {
            require_positive(forum_thread_id, "forum_thread_id")?;
        }
        Ok(())
    }
}
