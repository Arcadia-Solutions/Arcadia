# Site Concepts

Some parts of Arcadia work in ways that are not obvious from the interface alone (although the goal is to keep things intuitive). This chapter explains them, mostly for the people setting up and running the site.

## Title groups, editions and torrents

The content of the site is organized in three levels, each one holding the information shared by everything below it:

```
Title            the work itself (a movie, an album, a book, a game...)
└── Edition      one release of that work (a Blu-ray, a 2015 remaster, a first print...)
    └── Torrent  one copy of that release (a 1080p encode, a FLAC rip, an EPUB...)
```

### Title

A title group is the work, independently of how and when it was released. Everything describing the work goes there, once, and is shared by all of its editions and torrents:

- name, alternative names, tagline and description
- content type (movie, tv show, music, book, software...), category (album, single, feature film, game...) and platform
- original release date, original language and country
- covers, screenshots, trailers and external links (e.g. its page on a database website)
- tags, affiliated artists (with their role) and entities (studios, labels, publishers...)
- the series it belongs to, similar title groups, collages
- comments, user ratings and the public ratings collected from external websites (see [External Plugins](plugins.md))

Software is the exception: each platform of a game has its own title group. They are gathered in a master group, which holds the links they share (e.g. the page of the game on a database website). Those links, and the ratings collected from them, show up on every title group of the master group, along with its own links. Title groups are linked together from the "Other platforms" section of their page, which also has a shortcut to upload the title for another platform, linking it once created. When autofilling the upload form with a link shared by a master group, a message points to the existing title without preventing the upload.

There should be only one title group per work (and per platform for software): when uploading, check whether it already exists, and add the new torrent to it with the "add format" button instead of creating a duplicate. There is some duplication check when a user tries to autofill the upload form (title section) with an external link, but that won't catch all duplication possibilities. A "merge titles" button is available if needed.

### Edition

An edition group is one release of the work. It holds what differs from one release to another but is shared by all the torrents made from it:

- its name (e.g. "Deluxe Edition", "Director's Cut"), release date and description
- its source (CD, Vinyl, Web, Blu-Ray, DVD, Physical Book...)
- its distributor, covers and external links
- depending on the content type: the label and catalogue number (music), the location (live performance), the ISBN-13 and format (book)

For example, a movie may have a theatrical cut on DVD and a director's cut on Blu-ray: two editions of the same title group.

### Torrent

A torrent is one copy of an edition, in a given format. It holds the technical details of the files:

- release name and group, container and size
- audio and video properties, languages and subtitles
- mediainfo, file list and description
- for music from a CD, the rip logs, one per disc. They are scored with the OPS rules by [cambia](https://github.com/rokkhonorg/cambia)
- its moderation state: whether it was checked (by the users with the `set_torrent_staff_checked` permission), and whether it is trumpable (set by the users with the `edit_torrent_trumpable` permission) (it can be replaced by a better copy)

Several torrents of the same edition are expected: a lossless and a lossy rip of the same CD, or a 720p and a 1080p encode of the same Blu-ray. A torrent uploaded in the wrong edition can be moved to another one of the same title group by the users with the `move_torrent_to_other_edition_group` permission.

## User classes

Every user belongs to a user class. Classes are chained: each one may name the class it is promoted from (its previous class), forming a ladder starting from the class new users get (e.g. `newbie` → `member` → `power user` → `elite`).

- A class lists requirements (account age, ratio, uploads, forum posts, seeding size, average seeding time...). Users who meet them are promoted to the next class by a periodic task (`user_class_changes_seconds` in `config.yml`), one class at a time, unless the class disables automatic promotion or the user is warned and the class does not allow promoting warned users. Alternatively, automatic promotion can be disabled for a class and require to be bought with bonus points.
- Users who no longer meet the requirements of their class are demoted back to its previous class, unless the class disables automatic demotion.
- A class lists the permissions given to its users on promotion and taken from them on demotion. Only the permissions of each user are checked when they do something, and permissions can be given to or taken from a single user.
- Changing the permissions of a class also updates its existing users and those of every class above it in the chain: added permissions are given to them, removed ones are taken away. This also gives back any permission of that class which had been taken from a single user.

The previous classes also matter for the [forum access restrictions](#restricting-access-to-parts-of-the-forum): a user "reaches" a class when they are in it or in a class promoted from it.

## Hit and runs

A user gets a "hit and run" when they stop seeding a torrent they snatched or uploaded before having seeded it long enough. They are disabled by default, and enabled by setting a seed time requirement in the arcadia settings:

1. When the user has not seeded the torrent for a while (24 hours for example, so that a client can be disconnected for some time), they are notified of a **pending** hit and run. Seeding the torrent again cancels it.
2. If they still have not seeded it some time after that notification (72 hours for example), the hit and run is **confirmed**. It is then permanent: it keeps counting on their profile, even if they seed the torrent again.

Hit and runs of deleted torrents are ignored. The site settings can also define an amount of confirmed hit and runs at which users are automatically warned for some days, and sent a PM. Each hit and run only counts towards one warning, so a user is warned again when they get that many new ones.

Users see their own hit and runs, the ones of other users are only visible with the `view_foreign_hit_and_runs` permission. They are updated by a periodic task (`hit_and_runs_update_seconds` in `config.yml`). When the requirement is set on an existing site, the torrents snatched before that are also taken into account. Removing the requirement hides all the hit and runs without deleting them, they are visible again once it is set back.

## Upload/download factors

The upload and download factors change how much of what users really upload and download is counted in their stats (and so in their ratio). They are percentages:

- a download factor of `0` makes a torrent freeleech: downloading it does not count at all, `50` counts half of it, etc.
- an upload factor of `200` makes a torrent double upload: what is uploaded counts twice
- `100` counts exactly what was transferred, it is the default
- any value from 0 to <big number> can be set :)

Each torrent has its own factors, edited by the users with the `edit_torrent_up_down_factors` permission. The site also has global factors, in the site settings (edited by the users with the `edit_arcadia_settings` permission, like every site setting mentioned below), to run site-wide events (e.g. a freeleech weekend) without touching every torrent. The tracker applies the most favorable one to the users: the **highest** upload factor and the **lowest** download factor between the torrent's and the global ones. A global download factor of `0` thus makes every torrent freeleech, while a torrent with a download factor of `0` stays freeleech whatever the global one is.

The factors only change the counted stats: the real amounts are recorded too, and shown on the profiles as "real uploaded" and "real downloaded".

## Bonus points

Bonus points are the site's currency. Their name can be changed in the site settings (e.g. "credits"), as well as the amount of decimals shown. Every change of a user's bonus points is logged, and the logs are visible to the user and to the users with the `see_foreign_bonus_points_logs` permission.

### Earning bonus points

- **Seeding**: a periodic task (`seedtime_and_bonus_points_update_seconds` in `config.yml`) rewards every user for each torrent they are actively seeding. The amount given each time is computed by `periodic_tasks.bonus_points_formula` in `config.yml` (its available variables are described in `config.example.yml`), from the size of the torrent, its amount of seeders and the user's total seed time on it. Only the checked torrents (see `set_torrent_staff_checked`) are rewarded. With the "reward per seeding client" setting, a user seeding a torrent from several clients is rewarded once per client.
- **Uploading**: a fixed amount given for each uploaded torrent (site settings).
- **Torrents being downloaded**: the snatch cost of a torrent can be given to its uploader or shared between its current seeders (see [Snatch cost](#snatch-cost)).
- **Filling torrent requests**: the bounty of the request, given to the user filling it when they uploaded the torrent, or split in half between the filler and the uploader otherwise.
- **Using the site**: the site settings can list endpoints of the API rewarding the users calling them, each with an amount and a probability (e.g. a 5% chance of earning 10 bonus points when posting in the forum).
- **gifts** from other users and **advent calendars**.

### Spending bonus points

- **Snatch cost**: downloading some torrents costs bonus points (see below).
- **Torrent requests**: voting for a request adds bonus points (or upload, depending on the site settings) to its bounty. The bounty is refunded to the voters if the request is deleted with a refund, and taken back from the filler and the uploader if the fill is undone.
- **The shop**: upload amount (a price per GB, cheaper when buying more), freeleech tokens, and a promotion to the next user class. Each of them can be disabled in the site settings. A promotion can only be bought to a class with a `promotion_cost_bonus_points` above 0, and the user must still meet the requirements of that class: buying it lets the users go up without waiting for the periodic task, or reach a class that has automatic promotion disabled.
- **Gifts** to other users.

### Snatch cost

A torrent can cost bonus points to download. The cost is a fixed amount for every torrent (the default cost in the site settings), unless the uploaders are allowed to choose it themselves, between a minimum and a maximum.

- The cost is charged by the tracker when the user starts downloading the torrent. A user without enough bonus points is refused by the tracker, with a message telling how much is needed.
- The uploader of the torrent never pays for it, and stopping and resuming a download is only charged once. Downloading again a torrent that was already completed is free, unless "charge on resnatch" is enabled.
- The paid bonus points can be given to the uploader of the torrent, split equally between its current seeders, or simply removed.
- Two global factors (percentages, in the site settings) change the amount charged and the amount given away, independently. With a cost factor of `0`, every download becomes free without changing the cost of the torrents. With a reward factor of `200`, the uploader or seeders receive twice what the downloader paid. This works the same way as the upload/download factors.

## Arcadia settings

The arcadia settings apply to the whole site. They are stored in the database and edited from the staff dashboard by the users with the `edit_arcadia_settings` permission.

Those settings are directed more towards the "staff" of the site, while the ones in `config.yml` are more technical and directed towards the "system administrator".

### Bonus points decimal places

Amounts of bonus points are always stored as whole numbers. This setting is the number of digits of the stored amounts that come after the decimal point when they are shown:

| Stored amount | 0 decimal places | 2 decimal places | 4 decimal places |
| ---: | ---: | ---: | ---: |
| `12345` | 12,345 | 123.45 | 1.2345 |
| `1000000` | 1,000,000 | 10,000 | 100 |

With 4 decimal places, the smallest amount a user can earn or spend is thus 0.0001 bonus points, which allows small rewards.

- Most pages hide the decimals to stay readable (e.g. 1.2345 is shown as 1 in the top bar), but the bonus points logs and the torrent activities show them.
- The amounts typed in the interface (prices, costs, rewards...) are the displayed ones, they are converted when saved.
- `periodic_tasks.bonus_points_formula` in `config.yml` and the API use the stored amounts: with 4 decimal places, a formula must return `10000` to give 1 bonus point.
- Changing this setting does not convert the existing amounts: going from 0 to 4 decimal places divides every displayed balance, price and cost by 10,000. It should be chosen before opening the site.

This setting is made for cosmetics: it allows to display smaller numbers without losing the precision of more digits (and without dealing with decimal numbers in the code).

## Badges

Badges are rewards shown on the users' profiles (the 8 most recent ones) and on their badges page (all of them, by category). They are created by the users with the `create_user_badge` permission (in categories created with `create_user_badge_category`), each with a name, a description, an image and a category.

A badge is either:

- **manual**: awarded by the users with the `award_user_badge` permission, with an optional note, and revoked by the ones with `revoke_user_badge`.
- **automatic**: awarded by a periodic task (`user_badges_evaluation_seconds` in `config.yml`, once a day by default) to every user meeting its criteria. Banned users are never awarded automatic badges.

The criteria of the automatic badges depend on their type:

| Type | The user... |
| :--- | :--- |
| Torrents uploaded | uploaded a torrent (not deleted) in at least N different title groups matching a torrent search (e.g. the FLAC torrents of the jazz albums, made with the same filters as the torrent search page) |
| Title group ratings | rated at least N different title groups matching a torrent search, with a rating between a minimum and a maximum |
| Forum posts | wrote at least N forum posts of a minimum length, optionally containing a given text |
| Forum threads | created at least N forum threads whose name has a minimum length, optionally containing a given text |
| Advent calendar doors | opened at least N doors of a given advent calendar, optionally counting only some doors (by name) |
| Account age | registered at least N days ago |

Some options change how a badge behaves:

- **Secret**: the badge is hidden from the users who did not earn it, which is useful to reward something without telling how. The users with the `view_invisible_user_badges` permission see it anyway.
- **Revoke when criteria no longer met**: an automatic badge is taken back from the users who stop meeting its criteria (e.g. a badge for being a top uploader of a genre). A badge awarded manually is never revoked automatically, even when its type is automatic.

The order of the badges in a category (on the badges page) is the same for the whole site, and is changed with drag and drop by the users with the `edit_user_badge` permission.

## Site highlights

Site highlights put some content forward on the home page, each one being shown as a block with the cover of a title group or a series, or the picture of an artist. They are managed by the users with the `manage_site_highlights` permission, from the staff dashboard.

A highlight is made of:

- an **alias**: the title of the block on the home page
- the highlighted **item**: a title group, a series or an artist, by id
- a **forum thread**: the title of the block links to it, to discuss the highlighted item (e.g. a "Game of the month" thread)
- its **position** among the highlights (lowest first, two highlights cannot share a position)
- whether it is **enabled**: disabled highlights are kept but not shown, to prepare them in advance or put them back later

Creating a highlight also lists its forum thread among the related forum threads of the item (in the sidebar of the title group, series or artist page), so that the discussion stays reachable from the item once the highlight is gone. When the item or the thread of a highlight is changed, the previous related thread entry can optionally be removed. Related forum threads can also be added to an item without any highlight.

## Restricting access to parts of the forum

The forum is made of categories containing sub categories containing threads. Two independent restrictions exist: who can **see** a part of the forum, and who can **create threads** in a sub category.

### Who can see a category or a sub category

A category or a sub category can be given a **minimum user class**: only the users of that class or of a class promoted from it (see [User classes](#user-classes)) can see it. With the `newbie` → `member` → `power user` chain, a sub category whose minimum class is `member` is seen by the members and the power users, but not by the newbies. Without a minimum class, everyone sees it.

Some users can be given access regardless of their class by adding them to the **allowed users** of the category or sub category (e.g. a user helping with a project discussed in a restricted section). The minimum user class and the allowed users are managed by the users with the `edit_forum_category` (for categories) or `edit_forum_sub_category` (for sub categories) permission.

- A sub category of a hidden category is hidden too: being an allowed user of the sub category is not enough, the category must be visible as well.
- The users with the `edit_user_class` permission see the whole forum, to be able to manage it.
- A hidden part of the forum is hidden everywhere: its threads and posts are left out of the forum search, the latest posts and announcements of the home page, the notifications, the related forum threads of the title groups, series and artists, etc.

The user classes table of the staff dashboard (shown to the users with the `edit_user_class` or `create_user_class` permission) shows the restricted categories and sub categories each class can see.

### Who can create threads in a sub category

A sub category can be restricted to its **allowed posters**: only they can create new threads in it (or move threads into it). Everyone who can see the sub category can still read and reply to its threads. This is typically used for an announcements sub category, where only a few users start new threads but everyone can comment on them. The restriction and the allowed posters are managed by the users with the `edit_forum_sub_category` permission.

This restriction applies to everyone, whatever their permissions: the users who should create threads there must be added to the allowed posters.
