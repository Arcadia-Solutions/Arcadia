-- The confirmation link of this user expired
INSERT INTO users (id, username, email, password_hash, registered_from_ip, passkey, class_name, css_sheet_name, email_confirmation_token_hash, email_confirmation_token_expires_at)
VALUES (400, 'user_expired', 'test_user_expired@testdomain.com', 'none', '10.10.4.88', 'd2037c66dd3e13044e0d2f9b891c3b00', 'newbie', 'arcadia', sha256('expired_token'), NOW() - INTERVAL '1 hour');

-- The confirmation link of this user is still valid, and was sent more than an hour ago
INSERT INTO users (id, username, email, password_hash, registered_from_ip, passkey, class_name, css_sheet_name, email_confirmation_token_hash, email_confirmation_token_expires_at)
VALUES (401, 'user_waiting', 'test_user_waiting@testdomain.com', 'none', '10.10.4.88', 'd2037c66dd3e13044e0d2f9b891c3b01', 'newbie', 'arcadia', sha256('previous_token'), NOW() + INTERVAL '22 hours');
