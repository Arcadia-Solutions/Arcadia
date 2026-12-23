use crate::{
    connection_pool::ConnectionPool,
    models::{
        bonus_points_log::BonusPointsLogAction,
        gift::{Gift, MassGiftRequest, UserCreatedGift},
    },
};
use arcadia_common::error::{Error, Result};
use sqlx::PgConnection;

impl ConnectionPool {
    pub async fn create_gift(&self, gift: &UserCreatedGift, current_user_id: i32) -> Result<Gift> {
        let mut tx = self.pool.begin().await?;

        let created_gift = Self::create_gifts_tx(
            &mut tx,
            current_user_id,
            &[gift.receiver_id],
            &gift.message,
            gift.bonus_points,
            gift.freeleech_tokens,
        )
        .await?
        .pop()
        .ok_or(Error::CouldNotCreateGift(sqlx::Error::RowNotFound))?;

        tx.commit().await?;

        Ok(created_gift)
    }

    /// Sends the gift to every user matching the filter, skipping the sender, who pays for all of
    /// them. No gift is sent if the sender can not afford the total. Returns the ids of the receivers.
    pub async fn create_mass_gift(
        &self,
        mass_gift: &MassGiftRequest,
        current_user_id: i32,
    ) -> Result<Vec<i32>> {
        let receiver_ids: Vec<i32> = self
            .find_users_matching_filter(&mass_gift.filter)
            .await?
            .into_iter()
            .map(|receiver| receiver.id)
            .filter(|receiver_id| *receiver_id != current_user_id)
            .collect();

        let mut tx = self.pool.begin().await?;

        Self::create_gifts_tx(
            &mut tx,
            current_user_id,
            &receiver_ids,
            &mass_gift.message,
            mass_gift.bonus_points,
            mass_gift.freeleech_tokens,
        )
        .await?;

        tx.commit().await?;

        Ok(receiver_ids)
    }

    /// Gives the amounts to each of the receivers, and takes them from the sender once per
    /// receiver.
    async fn create_gifts_tx(
        tx: &mut PgConnection,
        sender_id: i32,
        receiver_ids: &[i32],
        message: &str,
        bonus_points: i64,
        freeleech_tokens: i32,
    ) -> Result<Vec<Gift>> {
        // a total too big for its type is more than any balance
        let receivers_amount = i32::try_from(receiver_ids.len()).unwrap_or(i32::MAX);
        let total_bonus_points = bonus_points
            .checked_mul(receivers_amount.into())
            .ok_or(Error::NotEnoughBonusPointsAvailable)?;
        let total_freeleech_tokens = freeleech_tokens
            .checked_mul(receivers_amount)
            .ok_or(Error::NotEnoughFreeleechTokensAvailable)?;

        Self::decrement_bonus_points_and_freeleech_tokens(
            &mut *tx,
            sender_id,
            total_bonus_points,
            total_freeleech_tokens,
        )
        .await?;

        sqlx::query!(
            r#"
              UPDATE users SET bonus_points = bonus_points + $1,
              freeleech_tokens = freeleech_tokens + $2
              WHERE id = ANY($3)
            "#,
            bonus_points,
            freeleech_tokens,
            receiver_ids
        )
        .execute(&mut *tx)
        .await?;

        let created_gifts = sqlx::query_as!(
            Gift,
            r#"
                INSERT INTO gifts (message, sender_id, receiver_id, bonus_points, freeleech_tokens)
                SELECT $1, $2, receiver_id, $4, $5
                FROM UNNEST($3::INT[]) AS receiver_id
                RETURNING id, sent_at, message, sender_id, receiver_id, bonus_points, freeleech_tokens
            "#,
            message,
            sender_id,
            receiver_ids,
            bonus_points,
            freeleech_tokens
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(Error::CouldNotCreateGift)?;

        if bonus_points > 0 {
            let gift_ids: Vec<i64> = created_gifts.iter().map(|gift| gift.id).collect();

            sqlx::query!(
                r#"
                    INSERT INTO bonus_points_logs (user_id, action, amount, details, item_id)
                    SELECT log.user_id, log.action, log.amount, log.details, gifts.id
                    FROM gifts
                    JOIN users sender ON sender.id = gifts.sender_id
                    JOIN users receiver ON receiver.id = gifts.receiver_id
                    CROSS JOIN LATERAL (
                        VALUES
                            (sender.id, $2::bonus_points_log_action_enum, -gifts.bonus_points, 'to ' || receiver.username),
                            (receiver.id, $3::bonus_points_log_action_enum, gifts.bonus_points, 'from ' || sender.username)
                    ) AS log (user_id, action, amount, details)
                    WHERE gifts.id = ANY($1)
                "#,
                &gift_ids,
                BonusPointsLogAction::GiftSent as BonusPointsLogAction,
                BonusPointsLogAction::GiftReceived as BonusPointsLogAction
            )
            .execute(&mut *tx)
            .await?;
        }

        Ok(created_gifts)
    }

    pub async fn decrement_bonus_points_and_freeleech_tokens(
        tx: &mut PgConnection,
        user_id: i32,
        bonus_points: i64,
        freeleech_tokens: i32,
    ) -> Result<()> {
        // the balance is locked until the debit commits, so that concurrent
        // debits can not all be checked against the same balance
        let balance = sqlx::query!(
            r#"
              SELECT bonus_points, freeleech_tokens FROM users
              WHERE id = $1
              FOR UPDATE
            "#,
            user_id
        )
        .fetch_one(&mut *tx)
        .await?;
        if balance.bonus_points < bonus_points {
            return Err(Error::NotEnoughBonusPointsAvailable);
        }
        if balance.freeleech_tokens < freeleech_tokens {
            return Err(Error::NotEnoughFreeleechTokensAvailable);
        }

        sqlx::query!(
            r#"
              UPDATE users SET bonus_points = bonus_points - $1,
              freeleech_tokens = freeleech_tokens - $2
              WHERE id = $3
            "#,
            bonus_points,
            freeleech_tokens,
            user_id
        )
        .execute(&mut *tx)
        .await?;

        Ok(())
    }
}
