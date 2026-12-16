use arcadia_common::error::{Error, Result};

use super::{Validate, require_not_blank};
use crate::models::user_badge::{
    EditedUserBadge, EditedUserBadgeCategory, UserCreatedUserBadge, UserCreatedUserBadgeCategory,
};

impl Validate for UserCreatedUserBadgeCategory {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::UserBadgeCategoryNameEmpty)
    }
}

impl Validate for EditedUserBadgeCategory {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::UserBadgeCategoryNameEmpty)
    }
}

impl Validate for UserCreatedUserBadge {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::UserBadgeNameEmpty)
    }
}

impl Validate for EditedUserBadge {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::UserBadgeNameEmpty)
    }
}
