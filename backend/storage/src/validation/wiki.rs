use arcadia_common::error::{Error, Result};

use super::Validate;
use crate::models::wiki::SimilarWikiArticlesLink;

impl Validate for SimilarWikiArticlesLink {
    fn validate(&self) -> Result<()> {
        if self.wiki_article_id_1 == self.wiki_article_id_2 {
            return Err(Error::WikiArticleCannotBeLinkedToItself);
        }
        Ok(())
    }
}
