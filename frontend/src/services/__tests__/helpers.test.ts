import { afterEach, describe, expect, it, vi } from 'vitest'
import { BookFormat, ContentType, Extras, Language, type TorrentHierarchy, type TorrentMedia } from '../api-schema'
import {
  bytesToReadable,
  displayToRawBp,
  formatBp,
  getMediaKind,
  getYoutubeEmbedLink,
  isAttributeUsed,
  isHttpLink,
  isRouteProtected,
  isTorrentMissingAttributes,
  isValidUrl,
  isYoutubeLink,
  loginLocation,
  rawToDisplayBp,
  routeValue,
  validatePasswordStrength,
} from '../helpers'

vi.mock('@/main', () => ({}))

afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('bonus points', () => {
  it.each<[string, Parameters<typeof formatBp>]>([
    ['0', [0, 2]],
    ['1,234,567', [1234567, 0]],
    // the decimals are cut, not rounded up to points the user does not have
    ['12', [1299, 2]],
    ['0', [99, 2]],
    ['-12', [-1299, 2]],
    ['12.99', [1299, 2, true]],
    ['12.00', [1200, 2, true]],
    ['0.001', [1, 3, true]],
    ['1,234.6', [123456, 2, true, 1]],
    ['12', [12, 0, true]],
  ])('formatBp returns %s for %j', (expected, args) => {
    const toLocaleString = Number.prototype.toLocaleString
    vi.spyOn(Number.prototype, 'toLocaleString').mockImplementation(function (this: number, _locale, options) {
      return toLocaleString.call(this, 'en-US', options)
    })
    expect(formatBp(...args)).toBe(expected)
  })

  it.each([
    [12.34, 2, 1234],
    [12, 0, 12],
    [0, 2, 0],
    // 114.99999999999999 and 28.999999999999996 before rounding
    [1.15, 2, 115],
    [0.29, 2, 29],
    [0.126, 2, 13],
    [0.124, 2, 12],
    [0.5, 0, 1],
  ])('displayToRawBp(%d, %d) is %d', (display, decimalPlaces, raw) => {
    expect(displayToRawBp(display, decimalPlaces)).toBe(raw)
  })

  it('keeps the exact amount from raw to display and back', () => {
    expect(rawToDisplayBp(1234, 2)).toBe(12.34)
    for (const decimalPlaces of [0, 1, 2, 3, 6]) {
      for (const raw of [0, 1, 29, 57, 99, 101, 115, 123456789, 999999999999]) {
        expect(displayToRawBp(rawToDisplayBp(raw, decimalPlaces), decimalPlaces)).toBe(raw)
      }
    }
  })
})

describe('media kinds', () => {
  it.each([
    [ContentType.Movie, undefined, 'video'],
    [ContentType.TvShow, undefined, 'video'],
    [ContentType.Video, undefined, 'video'],
    [ContentType.LivePerformance, undefined, 'video'],
    [ContentType.Collection, undefined, 'video'],
    [ContentType.Music, undefined, 'music'],
    [ContentType.Podcast, undefined, 'spoken_audio'],
    [ContentType.Software, undefined, 'software'],
    [ContentType.Book, BookFormat.Audiobook, 'spoken_audio'],
    [ContentType.Book, BookFormat.Ebook, 'ebook'],
    [ContentType.Book, null, 'ebook'],
    // the format only matters for books
    [ContentType.Music, BookFormat.Audiobook, 'music'],
  ])('getMediaKind(%s, %s) is %s', (contentType, bookFormat, expected) => {
    expect(getMediaKind(contentType, bookFormat)).toBe(expected)
  })

  it.each([
    ['mediainfo', ['video', 'music', 'spoken_audio']],
    ['languages', ['video', 'spoken_audio', 'ebook', 'software']],
    ['audio_codec', ['video', 'music', 'spoken_audio']],
    ['audio_channels', ['video']],
    ['video_codec', ['video']],
    ['version', ['software']],
  ] as const)('%s is only used by %j', (attribute, expected) => {
    const kinds = (['video', 'music', 'spoken_audio', 'ebook', 'software'] as const).filter((kind) => isAttributeUsed(attribute, kind))
    expect(kinds).toEqual(expected)
  })
})

describe('isTorrentMissingAttributes', () => {
  const torrent = (media: TorrentMedia, overrides: Partial<TorrentHierarchy> = {}): TorrentHierarchy => ({
    bonus_points_snatch_cost: 0,
    container: 'MKV',
    created_at: '',
    download_factor: 100,
    edition_group_id: 1,
    extras: [],
    features: [],
    file_amount_per_type: {},
    file_list: { files: [], parent_folder: '' },
    grabbed: 0,
    id: 1,
    leechers: 0,
    logs: [],
    media,
    mediainfo: 'General',
    reports: [],
    seeders: 0,
    size: 0,
    staff_checked: false,
    times_completed: 0,
    updated_at: '',
    upload_factor: 100,
    upload_method: '',
    uploaded_as_anonymous: false,
    ...overrides,
  })
  const languages = [Language.English]
  const video: Extract<TorrentMedia, { media_kind: 'video' }> = {
    media_kind: 'video',
    languages,
    subtitle_languages: [],
    video_codec: 'h264',
    video_resolution: '1080p',
    audio_codec: 'aac',
  }

  it.each<[string, TorrentHierarchy, boolean]>([
    ['complete video', torrent(video), false],
    ['video without languages', torrent({ ...video, languages: [] }), true],
    ['video without video codec', torrent({ ...video, video_codec: null }), true],
    ['video without resolution', torrent({ ...video, video_resolution: null }), true],
    ['video without audio codec', torrent({ ...video, audio_codec: null }), true],
    ['video without mediainfo', torrent(video, { mediainfo: null }), true],
    [
      'extras missing everything',
      torrent({ media_kind: 'video', languages: [], subtitle_languages: [] }, { extras: [Extras.Trailer], mediainfo: null }),
      false,
    ],
    ['music without mediainfo', torrent({ media_kind: 'music', audio_codec: 'flac' }, { mediainfo: null }), false],
    ['music without audio codec', torrent({ media_kind: 'music', audio_codec: null }), true],
    ['spoken audio without languages', torrent({ media_kind: 'spoken_audio', audio_codec: 'mp3', languages: [] }), true],
    ['ebook with a language', torrent({ media_kind: 'ebook', languages }, { mediainfo: null }), false],
    ['ebook without languages', torrent({ media_kind: 'ebook', languages: [] }), true],
    ['software without version', torrent({ media_kind: 'software', languages, version: null }, { mediainfo: null }), false],
  ])('%s', (_, value, expected) => {
    expect(isTorrentMissingAttributes(value)).toBe(expected)
  })
})

describe('links', () => {
  it.each([
    ['https://a.com/b', true, true],
    ['http://a.com', true, true],
    ['HTTPS://A.COM', true, true],
    ['ftp://a.com', true, false],
    ['javascript:alert(1)', true, false],
    ['JavaScript://a.com/%0aalert(1)', true, false],
    ['data:text/html,x', true, false],
    ['a.com', false, false],
    ['//a.com', false, false],
    ['/torrents', false, false],
    ['', false, false],
  ])('%j: isValidUrl %s, isHttpLink %s', (url, isValid, isHttp) => {
    expect(isValidUrl(url)).toBe(isValid)
    expect(isHttpLink(url)).toBe(isHttp)
  })

  it.each([
    ['https://www.youtube.com/watch?v=abc_-123&t=10', 'https://www.youtube.com/embed/abc_-123'],
    ['https://youtube.com/watch?t=10&v=abc', 'https://www.youtube.com/embed/abc'],
    ['https://m.youtube.com/watch?v=abc', 'https://www.youtube.com/embed/abc'],
    ['http://WWW.YouTube.com/watch?v=abc', 'https://www.youtube.com/embed/abc'],
    ['https://youtu.be/abc?si=x', 'https://www.youtube.com/embed/abc'],
    ['https://www.youtube.com/shorts/abc/', 'https://www.youtube.com/embed/abc'],
    ['https://www.youtube-nocookie.com/embed/abc', 'https://www.youtube.com/embed/abc'],
  ])('embeds %s', (url, expected) => {
    expect(isYoutubeLink(url)).toBe(true)
    expect(getYoutubeEmbedLink(url)).toBe(expected)
  })

  it.each([
    'javascript://youtube.com/%0aalert(1)',
    'https://youtube.com.evil.com/watch?v=abc',
    'https://evilyoutube.com/watch?v=abc',
    'https://youtube.com@evil.com/watch?v=abc',
    'https://evil.com/youtube.com/watch?v=abc',
    'https://evil.com/?u=https://youtube.com/watch?v=abc',
    'youtube.com/watch?v=abc',
    '',
  ])('does not embed %j', (url) => {
    expect(isYoutubeLink(url)).toBe(false)
    expect(getYoutubeEmbedLink(url)).toBeNull()
  })

  it('does not embed a youtube link without a video', () => {
    expect(getYoutubeEmbedLink('https://www.youtube.com/')).toBeNull()
  })
})

describe('routes', () => {
  it.each([
    ['/login', false],
    ['/register', false],
    ['/apply', false],
    ['/reset-password', false],
    ['/confirm-email', false],
    ['/home/index.html', false],
    ['/', true],
    ['/torrents', true],
  ])('isRouteProtected(%j) is %s', (path, expected) => {
    expect(isRouteProtected(path)).toBe(expected)
  })

  it.each([
    ['/torrents', '?name=a&page=2', '/login?redirect=%2Ftorrents%3Fname%3Da%26page%3D2'],
    ['/', '', '/login?redirect=%2F'],
    // the return target already there is kept rather than nested
    ['/login', '?redirect=%2Ftorrents', '/login?redirect=%2Ftorrents'],
    ['/login', '', '/login'],
    // the link can not be used again after logging in
    ['/confirm-email', '?token=a', '/login'],
  ])('loginLocation from %s%s is %s', (pathname, search, expected) => {
    vi.stubGlobal('location', { pathname, search })
    expect(loginLocation()).toBe(expected)
  })

  it.each([
    ['a', 'a'],
    [['a', 'b'], 'a'],
    [[null, 'b'], ''],
    [[], ''],
    [null, ''],
    [undefined, ''],
  ])('routeValue(%j) is %j', (value, expected) => {
    expect(routeValue(value)).toBe(expected)
  })
})

it.each([
  ['Abcdefghij1', 'auth_validation.password_too_short'],
  ['', 'auth_validation.password_too_short'],
  ['abcdefghijk1', 'auth_validation.password_no_uppercase'],
  ['ABCDEFGHIJK1', 'auth_validation.password_no_lowercase'],
  ['Abcdefghijkl', 'auth_validation.password_no_number'],
  ['Abcdefghijk1', ''],
])('validatePasswordStrength(%j) returns %j', (password, message) => {
  expect(validatePasswordStrength(password, (key) => key)).toEqual({ isValid: message === '', message })
})

it.each([
  [0, '0 B'],
  [1023, '1023 B'],
  [1024, '1.00 KiB'],
  [1536, '1.50 KiB'],
  [1024 ** 2, '1.00 MiB'],
  [1024 ** 3, '1.00 GiB'],
  [1024 ** 4, '1.00 TiB'],
  // there is no unit above
  [1024 ** 5, '1024.00 TiB'],
])('bytesToReadable(%d) is %s', (bytes, expected) => {
  expect(bytesToReadable(bytes)).toBe(expected)
})
