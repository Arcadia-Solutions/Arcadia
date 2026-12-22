use arcadia_common::error::{Error, Result};

use super::{Validate, require_not_blank};
use crate::models::forum::{
    EditedForumCategory, EditedForumSubCategory, EditedForumThread, UserCreatedForumCategory,
    UserCreatedForumPoll, UserCreatedForumPost, UserCreatedForumSubCategory,
    UserCreatedForumThread,
};

impl Validate for UserCreatedForumPost {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.content, Error::ForumPostEmpty)
    }
}

impl Validate for UserCreatedForumThread {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::ForumThreadNameEmpty)?;
        self.first_post.validate()
    }
}

impl Validate for EditedForumThread {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::ForumThreadNameEmpty)
    }
}

impl Validate for UserCreatedForumPoll {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.question, Error::ForumPollQuestionEmpty)?;
        if self.options.iter().all(|option| option.trim().is_empty()) {
            return Err(Error::ForumPollOptionsInsufficient);
        }
        Ok(())
    }
}

impl Validate for UserCreatedForumCategory {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::ForumCategoryNameEmpty)
    }
}

impl Validate for EditedForumCategory {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::ForumCategoryNameEmpty)
    }
}

impl Validate for UserCreatedForumSubCategory {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::ForumSubCategoryNameEmpty)
    }
}

impl Validate for EditedForumSubCategory {
    fn validate(&self) -> Result<()> {
        require_not_blank(&self.name, Error::ForumSubCategoryNameEmpty)
    }
}
