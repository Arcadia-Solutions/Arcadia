INSERT INTO
    series (id, name, description, tags, covers, banners, created_by_id)
VALUES
    -- renamed since its seasons were added
    (1, 'The Office US', '', '{}', '{}', '{}', 1),
    (2, 'The Office', '', '{}', '{}', '{}', 1),
    (3, 'Clutch Cargo', '', '{}', '{}', '{}', 1);

INSERT INTO
    title_groups (name, name_aliases, created_by_id, description, covers, external_links, trailers, content_type, screenshots, series_id)
VALUES
    ('Season 1', '{}', 1, '', '{}', '{https://www.themoviedb.org/tv/2316-the-office/season/1}', '{}', 'tv_show', '{}', 1),
    ('Season 1', '{}', 1, '', '{}', '{https://www.imdb.com/title/tt0290978,https://www.themoviedb.org/tv/2996/season/1}', '{}', 'tv_show', '{}', 2);
