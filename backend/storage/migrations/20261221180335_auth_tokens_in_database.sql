-- every token issued to the user up to this date is rejected
ALTER TABLE users ADD COLUMN tokens_invalidated_at TIMESTAMP WITH TIME ZONE;

-- the invalidations used to be stored in redis and are lost, so every token issued before this
-- migration is invalidated
UPDATE users SET tokens_invalidated_at = NOW();

CREATE TABLE refresh_tokens (
    -- sha256 of the token's jti
    jti_hash BYTEA PRIMARY KEY,
    user_id INT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    issued_at TIMESTAMP WITH TIME ZONE NOT NULL,
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL
);

-- for the cascade when a user is deleted
CREATE INDEX refresh_tokens_user_id_index ON refresh_tokens (user_id);
