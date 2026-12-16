use arcadia_common::error::{Error, Result};

use super::Validate;
use crate::{
    models::{
        donation::{EditedDonation, UserCreatedDonation},
        gift::UserCreatedGift,
        shop::{BuyFreeleechTokensRequest, BuyUploadRequest},
    },
    services::shop_service::BYTES_PER_GB,
};

impl Validate for BuyFreeleechTokensRequest {
    fn validate(&self) -> Result<()> {
        if self.quantity < 1 {
            return Err(Error::InvalidShopPurchaseAmount);
        }
        Ok(())
    }
}

impl Validate for BuyUploadRequest {
    fn validate(&self) -> Result<()> {
        if self.bytes < BYTES_PER_GB {
            return Err(Error::InvalidShopPurchaseAmount);
        }
        Ok(())
    }
}

impl Validate for UserCreatedGift {
    fn validate(&self) -> Result<()> {
        if self.bonus_points < 0 || self.freeleech_tokens < 0 {
            return Err(Error::GiftAmountNegative);
        }
        Ok(())
    }
}

fn validate_donation_amount(amount: f64) -> Result<()> {
    if amount <= 0.0 {
        return Err(Error::DonationAmountMustBePositive);
    }
    Ok(())
}

impl Validate for UserCreatedDonation {
    fn validate(&self) -> Result<()> {
        validate_donation_amount(self.amount)
    }
}

impl Validate for EditedDonation {
    fn validate(&self) -> Result<()> {
        validate_donation_amount(self.amount)
    }
}
