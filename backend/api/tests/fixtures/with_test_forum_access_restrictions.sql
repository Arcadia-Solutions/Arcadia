-- every test user is a newbie, promoted to member, then to elite
INSERT INTO user_classes (name, previous_user_class) VALUES ('member', 'newbie'), ('elite', 'member');
-- sub category 101 is only visible from members up, and to user_sub_edit (110)
UPDATE forum_sub_categories SET minimum_user_class_name = 'member' WHERE id = 101;
INSERT INTO forum_sub_category_allowed_users (forum_sub_category_id, user_id) VALUES (101, 110);
