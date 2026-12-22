use arcadia_common::error::{Error, Result};

use super::Validate;
use crate::models::user::{
    DeleteUserClass, EditedUserClass, SearchUsersQuery, UserCreatedUserClass,
};

/// 3-30 alphanumeric characters or underscores, as the name is used in urls
fn validate_user_class_name(name: &str) -> Result<()> {
    if name.len() < 3 || name.len() > 30 || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err(Error::InvalidUserClassName);
    }
    Ok(())
}

impl Validate for UserCreatedUserClass {
    fn validate(&self) -> Result<()> {
        validate_user_class_name(&self.name)
    }
}

impl Validate for EditedUserClass {
    fn validate(&self) -> Result<()> {
        validate_user_class_name(&self.name)
    }
}

impl Validate for SearchUsersQuery {
    fn validate(&self) -> Result<()> {
        if self.page < 1 || self.page_size < 1 {
            return Err(Error::InvalidPagination);
        }
        Ok(())
    }
}

impl DeleteUserClass {
    pub fn validate(&self, deleted_class_name: &str) -> Result<()> {
        if self.target_class_name == deleted_class_name {
            return Err(Error::UserClassCannotBeReplacedByItself);
        }
        Ok(())
    }
}
