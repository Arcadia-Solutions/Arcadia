INSERT INTO
  torrents (
    id,
    edition_group_id,
    created_at,
    updated_at,
    created_by_id,
    info_hash,
    info_dict,
    languages,
    release_name,
    release_group,
    description,
    file_amount_per_type,
    uploaded_as_anonymous,
    file_list,
    mediainfo,
    trumpable,
    staff_checked,
    container,
    size,
    duration,
    audio_codec,
    audio_bitrate,
    audio_bitrate_sampling,
    audio_channels,
    video_codec,
    features,
    subtitle_languages,
    video_resolution
  )
VALUES
  (
    1,
    1,
    '2025-03-30 16:44:41.458969',
    '2025-03-30 16:44:41.458969',
    1,
    '\x112233445566778899aabbccddeeff0011223344',
    '\x64363a6c656e67746869313465343a6e616d65383a746573742e74787431323a7069656365206c656e67746869313637373732313665363a70696563657332303a09fac8dbfd27bd9b4d23a00eb648aa751789536d65',
    '{}',
    'The Beatles - Love Me Do - P.S. I Love You (Parlophone Single) [24-96]',
    '',
    'Full scans included

Lineage:

Original red label Parlophone single > Numark TTXUSB (45.11 RPM) > Shure M97XE/Jico SAS > WAV > Click Repair, conversion to mono, EQ and normalization


A notable needledrop since no tape source exists for the "Ringo version" of Love Me Do - all later releases are ultimately sourced from the original red label Parlophone single
Some official releases are even needledrops of needledrops!

This copy is far from perfect condition, but hopefully you find it listenable.',
    '{"png": 6, "txt": 1, "flac": 2}',
    FALSE,
    '{"files": [{"name": "01 Love Me Do.flac", "size": 28507764}, {"name": "02 P.S. I Love You.flac", "size": 24491889}, {"name": "Notes.txt", "size": 492}, {"name": "Scans/Both A.png", "size": 118490649}, {"name": "Scans/Both B.png", "size": 117217894}, {"name": "Scans/Record A.png", "size": 94433739}, {"name": "Scans/Record B.png", "size": 93792174}, {"name": "Scans/Sleeve A.png", "size": 112202145}, {"name": "Scans/Sleeve B.png", "size": 112577343}], "parent_folder": "The Beatles - Love Me Do - P.S. I Love You (Parlophone Single) [24-96]"}',
    'none',
    '',
    FALSE,
    'FLAC',
    701714089,
    NULL,
    'flac',
    650,
    '24bit Lossless',
    NULL,
    NULL,
    '{}',
    '{}',
    NULL
  ),
  (
    2,
    2,
    NOW(),
    NOW(),
    1,
    '\xcafebabefeedface0123456789abcdef11223344',
    '{}',
    '{}',
    'RollerCoaster Tycoon',
    '',
    'Original game release',
    '{}',
    FALSE,
    '{}',
    '{}',
    FALSE,
    TRUE,
    'ZIP',
    104857600,
    NULL,
    NULL,
    NULL,
    NULL,
    NULL,
    NULL,
    '{}',
    '{}',
    NULL
  );