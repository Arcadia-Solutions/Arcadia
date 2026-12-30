-- The first user never logged in, the second one did
INSERT INTO
    users (id, username, email, password_hash, registered_from_ip, passkey, class_name, css_sheet_name, last_seen)
VALUES
    (30, 'new_user', 'new_user@testdomain.com', 'none', '10.10.4.88', 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa30', 'newbie', 'arcadia', NOW()),
    (31, 'old_user', 'old_user@testdomain.com', 'none', '10.10.4.88', 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa31', 'newbie', 'arcadia', NOW() + INTERVAL '1 day');
