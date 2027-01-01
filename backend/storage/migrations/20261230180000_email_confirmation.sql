ALTER TABLE users
    ADD COLUMN email_confirmed BOOLEAN NOT NULL DEFAULT FALSE,
    -- sha256 of the token of the last confirmation link sent, NULL once it is used or revoked
    ADD COLUMN email_confirmation_token_hash BYTEA UNIQUE,
    ADD COLUMN email_confirmation_token_expires_at TIMESTAMP WITH TIME ZONE;

-- the default email of the administrator can not receive the link needed for the first login
UPDATE users SET email_confirmed = TRUE WHERE id = 2 AND email = 'admin@domain.com' AND last_seen = created_at;
