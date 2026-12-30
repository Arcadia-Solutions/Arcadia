use arcadia_common::error::{Error, Result};
use chrono::Datelike;

use super::Validate;
use crate::models::top::TopOfCustomPeriodQuery;

impl Validate for TopOfCustomPeriodQuery {
    fn validate(&self) -> Result<()> {
        if self.from > self.to {
            return Err(Error::InvalidTopQuery(
                "the period can not end before it starts".to_string(),
            ));
        }
        // the other years don't fit in the timestamps of the database
        if self.from.year() < 1 || self.to.year() > 9999 {
            return Err(Error::InvalidTopQuery(
                "the years of the period must be between 1 and 9999".to_string(),
            ));
        }
        Ok(())
    }
}
