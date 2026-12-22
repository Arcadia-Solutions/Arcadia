use arcadia_common::error::{Error, Result};

use super::Validate;
use crate::models::title_group_tag::MergeTitleGroupTagsRequest;

impl Validate for MergeTitleGroupTagsRequest {
    fn validate(&self) -> Result<()> {
        if self.source_tag_id == self.target_tag_id {
            return Err(Error::TitleGroupTagCannotBeMergedIntoItself);
        }
        Ok(())
    }
}
