-- Requires the "with_test_users" fixture.
-- Two invitations sent by different users, to test the view_foreign_invitations permission.
INSERT INTO invitations (created_at, expires_at, invitation_key, message, sender_id, receiver_email)
VALUES (NOW(), NOW() + INTERVAL '7 days', 'test_invitation_key_own', 'hello', 100, 'own_invite@testdomain.com');

INSERT INTO user_applications (id, body, email, referral, applied_from_ip, staff_note, status)
VALUES (1, 'please let me in', 'foreign_invite@testdomain.com', 'a friend', '10.10.4.88', '', 'accepted');

INSERT INTO invitations (created_at, expires_at, invitation_key, message, inviter_notes, sender_id, receiver_email, receiver_id, user_application_id)
VALUES (NOW(), NOW() + INTERVAL '7 days', 'test_invitation_key_foreign', 'hello', 'Met on IRC', 191, 'foreign_invite@testdomain.com', 101, 1);
