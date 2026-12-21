-- Refresh tokens of user_basic, stored as the sha256 of their jti: an expired one and a valid one
INSERT INTO refresh_tokens (jti_hash, user_id, issued_at, expires_at)
VALUES
    (sha256('expired_jti'), 100, NOW() - INTERVAL '91 days', NOW() - INTERVAL '1 day'),
    (sha256('valid_jti'), 100, NOW(), NOW() + INTERVAL '90 days');
