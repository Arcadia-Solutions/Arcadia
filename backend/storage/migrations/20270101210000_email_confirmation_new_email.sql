ALTER TABLE users
    -- email the last confirmation link replaces the current one with, NULL when the link confirms the current one
    ADD COLUMN email_confirmation_new_email VARCHAR(255);
