import {
  ArtistRole,
  ContentType,
  AudioBitrateSampling,
  AudioChannels,
  AudioCodec,
  CollageCategory,
  type EditionGroupDetails,
  type EditionGroupHierarchy,
  type TorrentHierarchy,
  type UserCreatedEditionGroup,
  type EditionGroupInfoLite,
  type RatingIcon,
  Extras,
  Features,
  Language,
  Platform,
  SiteHighlightItemType,
  Source,
  BookFormat,
  type TorrentMedia,
  type TorrentMediaAttributes,
  VideoCodec,
  VideoResolution,
  StatsInterval,
  OrderByDirection,
  type TitleGroupCategory,
} from './api-schema'
import type { LocationQueryValue } from 'vue-router'
import { config } from '@/config'
import { referrerPolicyFor } from './referrerPolicy'
import { useUserStore } from '@/stores/user'

export type MediaKind = TorrentMedia['media_kind']
// same as media_kind() in the database, the upload and request forms need it before the torrent or request exists
export const getMediaKind = (contentType: ContentType, bookFormat: BookFormat | null | undefined): MediaKind => {
  switch (contentType) {
    case ContentType.Music:
      return 'music'
    case ContentType.Podcast:
      return 'spoken_audio'
    case ContentType.Book:
      return bookFormat === BookFormat.Audiobook ? 'spoken_audio' : 'ebook'
    case ContentType.Software:
      return 'software'
    default:
      return 'video'
  }
}
// the flat attributes of an edition group's details, as sent when creating or editing it
export const getEditionGroupAttributes = (
  details: EditionGroupDetails,
): Pick<UserCreatedEditionGroup, 'record_label' | 'catalogue_number' | 'location' | 'isbn_13' | 'book_format'> => ({
  record_label: ('record_label' in details && details.record_label) || undefined,
  catalogue_number: ('catalogue_number' in details && details.catalogue_number) || undefined,
  location: ('location' in details && details.location) || undefined,
  isbn_13: ('isbn_13' in details && details.isbn_13) || undefined,
  book_format: ('book_format' in details && details.book_format) || undefined,
})
export const getEditionGroupForm = (editionGroup: EditionGroupHierarchy): UserCreatedEditionGroup => ({
  name: editionGroup.name,
  description: editionGroup.description,
  external_links: editionGroup.external_links,
  covers: editionGroup.covers,
  release_date: editionGroup.release_date,
  release_date_only_year_known: editionGroup.release_date_only_year_known,
  title_group_id: editionGroup.title_group_id,
  source: editionGroup.source,
  distributor: editionGroup.distributor,
  ...getEditionGroupAttributes(editionGroup.details),
})
// a torrent moved to another media kind can miss the attributes it requires, same requirements as the torrent form, extras have none,
// only the torrents the current user can edit are considered
export const isTorrentMissingAttributes = (torrent: TorrentHierarchy): boolean => {
  const userStore = useUserStore()
  if (torrent.extras.length > 0 || (torrent.created_by?.id !== userStore.id && !userStore.permissions.includes('edit_torrent'))) return false
  const { media } = torrent
  return (
    ('languages' in media && media.languages.length === 0) ||
    ('audio_codec' in media && !media.audio_codec) ||
    (media.media_kind === 'video' && (!media.video_codec || !media.video_resolution || !torrent.mediainfo))
  )
}
type MediaAttribute<Kind extends MediaKind> = Exclude<keyof Extract<TorrentMedia, { media_kind: Kind }>, 'media_kind'>
// the attributes of each media kind, checked against TorrentMedia (the attributes of TorrentRequestMedia are a subset of them)
const mediaKindAttributes = {
  video: [
    'languages',
    'subtitle_languages',
    'video_codec',
    'video_resolution',
    'video_resolution_other_x',
    'video_resolution_other_y',
    'audio_codec',
    'audio_channels',
    'audio_bitrate_sampling',
    'audio_bitrate',
    'duration',
  ],
  music: ['audio_codec', 'audio_bitrate_sampling', 'audio_bitrate', 'duration'],
  spoken_audio: ['languages', 'audio_codec', 'audio_bitrate_sampling', 'audio_bitrate', 'duration'],
  ebook: ['languages'],
  software: ['languages', 'version'],
} as const satisfies { [Kind in MediaKind]: readonly MediaAttribute<Kind>[] }
type MissingMediaKindAttribute = { [Kind in MediaKind]: Exclude<MediaAttribute<Kind>, (typeof mediaKindAttributes)[Kind][number]> }[MediaKind]
// fails the type check with the name of the TorrentMedia attribute missing from mediaKindAttributes
type NoMissingMediaKindAttribute<Missing extends never> = Missing
// oxlint-disable-next-line no-unused-vars -- only declared for the type check above
type AllMediaKindAttributesListed = NoMissingMediaKindAttribute<MissingMediaKindAttribute>
export const isAttributeUsed = (attribute: keyof TorrentMediaAttributes | 'mediainfo', mediaKind: MediaKind): boolean =>
  // only software has no mediainfo, same as the clearing trigger of the torrents
  attribute === 'mediainfo' ? mediaKind !== 'software' : mediaKindAttributes[mediaKind].some((listedAttribute) => listedAttribute === attribute)

export const siteHighlightLink = (itemType: SiteHighlightItemType, id: number): string => {
  switch (itemType) {
    case SiteHighlightItemType.TitleGroup:
      return `/title-group/${id}`
    case SiteHighlightItemType.Series:
      return `/series/${id}`
    case SiteHighlightItemType.Artist:
      return `/artist/${id}`
  }
}

export const timeAgo = (date: string) => {
  const diff = (Date.now() - new Date(date).getTime()) / 1000
  const absDiff = Math.abs(diff)
  const isFuture = diff < 0
  const format = (value: number, unit: string) => (isFuture ? `in ${value}${unit}` : `${value}${unit} ago`)
  return absDiff < 60
    ? format(Math.floor(absDiff), 's')
    : absDiff < 3600
      ? format(Math.floor(absDiff / 60), 'm')
      : absDiff < 86400
        ? format(Math.floor(absDiff / 3600), 'h')
        : format(Math.floor(absDiff / 86400), 'd')
}
export const formatDate = (dateString: string) => {
  const date = new Date(dateString)
  const time = date.toLocaleTimeString('en-US', {
    hour12: false,
    hour: '2-digit',
    minute: '2-digit',
  })
  return `${date.getDate()} ${date.toLocaleString('default', { month: 'long' })} ${date.getFullYear()}, ${time}`
}
export const bytesToReadable = (bytes: number): string => {
  const units = ['B', 'KiB', 'MiB', 'GiB', 'TiB']
  let size = bytes
  let unitIndex = 0

  while (size >= 1024 && unitIndex < units.length - 1) {
    size /= 1024
    unitIndex++
  }

  return `${size.toFixed(unitIndex === 0 ? 0 : 2)} ${units[unitIndex]}`
}
export const getOrderByDirectionOptions = (t: (key: string) => string) => [
  { label: t('general.ascending'), value: OrderByDirection.Asc },
  { label: t('general.descending'), value: OrderByDirection.Desc },
]
export const getEditionGroupSlug = (editionGroup: EditionGroupInfoLite): string => {
  const attributes: (string | null)[] = []

  const formatReleaseDate = (date: string, onlyYearKnown: boolean): string => {
    if (onlyYearKnown) {
      return date.substring(0, 4)
    }
    return date
  }

  attributes.push(editionGroup.release_date ? formatReleaseDate(editionGroup.release_date, editionGroup.release_date_only_year_known) : null)
  if (editionGroup.name) {
    attributes.push(editionGroup.name)
  }
  const { book_format, record_label, catalogue_number, isbn_13, location } = getEditionGroupAttributes(editionGroup.details)
  for (const attribute of [book_format, record_label, catalogue_number, isbn_13, editionGroup.source, location]) {
    if (attribute) {
      attributes.push(attribute)
    }
  }
  if (editionGroup.distributor) {
    attributes.push(editionGroup.distributor)
  }

  const first = attributes[0]
  const rest = attributes.slice(1).join(' / ')
  // release_date isn't always mandatory
  return `${first ? first + ' - ' : ''}${rest}`
}
// same as features_of_media_kind() in the database
export const getFeatures = (mediaKind: MediaKind): Features[] => {
  switch (mediaKind) {
    case 'video':
      return [Features.Hdr, Features.Hdr10, Features.Hdr102, Features.Dv, Features.Commentary, Features.Remux, Features._3D]
    case 'music':
    case 'spoken_audio':
      return [Features.Cue]
    case 'ebook':
      return [Features.Ocr]
    case 'software':
      return []
  }
}
export const getLanguages = (): Language[] => {
  return Object.values(Language)
}
export const getPlatforms = (): Platform[] => {
  return Object.values(Platform)
}
export const getSelectableContentTypes = (): ContentType[] => {
  return [
    ContentType.Movie,
    ContentType.Video,
    ContentType.TvShow,
    ContentType.Music,
    ContentType.Podcast,
    ContentType.Software,
    ContentType.Book,
    ContentType.LivePerformance,
    ContentType.Collection,
  ]
}
export const selectableCategories: Record<ContentType, TitleGroupCategory[]> = {
  book: ['Illustrated', 'Periodical', 'Book', 'Article', 'Manual'],
  music: ['Single', 'Album', 'Ep', 'Soundtrack', 'Anthology', 'Compilation', 'Remix', 'Bootleg', 'Mixtape', 'ConcertRecording', 'DjMix'],
  podcast: [],
  movie: ['FeatureFilm', 'ShortFilm'],
  video: [],
  software: ['Program', 'Game'],
  collection: ['Other'],
  tv_show: [],
  live_performance: [],
}
export const getCollageCategories = (): CollageCategory[] => {
  return [CollageCategory.External, CollageCategory.Personal, CollageCategory.StaffPicks, CollageCategory.Theme]
}
export const getSources = (contentType: ContentType): Source[] => {
  const sources: Source[] = [Source.Web]
  switch (contentType) {
    case ContentType.Book: {
      sources.push(Source.PhysicalBook, Source.Cd)
      break
    }
    case ContentType.Music: {
      sources.push(Source.Vinyl, Source.BluRay, Source.Cd, Source.Soundboard, Source.Sacd, Source.Dat, Source.Cassette)
      break
    }
    case ContentType.Video:
    case ContentType.Movie:
    case ContentType.TvShow:
    case ContentType.LivePerformance: {
      sources.push(Source.BluRay, Source.Dvd, Source.HdDvd, Source.Hdtv, Source.Pdtv, Source.Vhs, Source.Tv, Source.LaserDisc)
      break
    }
    case ContentType.Collection: {
      sources.push(
        Source.BluRay,
        Source.Dvd,
        Source.HdDvd,
        Source.Hdtv,
        Source.Pdtv,
        Source.Vhs,
        Source.Tv,
        Source.LaserDisc,
        Source.PhysicalBook,
        Source.Vinyl,
        Source.Cd,
        Source.Soundboard,
        Source.Sacd,
        Source.Dat,
        Source.Cassette,
      )
      break
    }
  }
  sources.push(Source.Mixed, Source.Unknown)
  return sources
}
export const getSelectableExtras = (contentType: ContentType): Extras[] => {
  const extras: Extras[] = []
  switch (contentType) {
    case ContentType.Book: {
      extras.push(Extras.Booklet)
      break
    }
    case ContentType.Music: {
      extras.push(Extras.Booklet)
      break
    }
    case ContentType.Movie: {
      extras.push(Extras.BehindTheScenes, Extras.DeletedScenes, Extras.Featurette, Extras.Trailer)
      break
    }
    case ContentType.TvShow: {
      extras.push(Extras.BehindTheScenes, Extras.DeletedScenes, Extras.Trailer)
      break
    }
    case ContentType.Video:
    case ContentType.LivePerformance: {
      extras.push(Extras.Booklet, Extras.BehindTheScenes, Extras.DeletedScenes, Extras.Featurette, Extras.Trailer)
      break
    }
  }
  extras.push(Extras.Other)
  return extras
}
export const getArtistRoles = (contentType: ContentType): ArtistRole[] => {
  const commonRoles: ArtistRole[] = [ArtistRole.Main, ArtistRole.Guest]

  switch (contentType) {
    case ContentType.Movie:
    case ContentType.TvShow:
    case ContentType.LivePerformance:
      return [...commonRoles, ArtistRole.Producer, ArtistRole.Director, ArtistRole.Cinematographer, ArtistRole.Actor, ArtistRole.Writer, ArtistRole.Composer]
    case ContentType.Video:
      return [
        ...commonRoles,
        ArtistRole.Creator,
        ArtistRole.Performer,
        ArtistRole.Presenter,
        ArtistRole.Contributor,
        ArtistRole.Producer,
        ArtistRole.Director,
        ArtistRole.Cinematographer,
        ArtistRole.Actor,
        ArtistRole.Writer,
        ArtistRole.Composer,
        ArtistRole.Remixer,
      ]
    case ContentType.Music:
      return [
        ...commonRoles,
        ArtistRole.Producer,
        ArtistRole.Composer,
        ArtistRole.Conductor,
        ArtistRole.DjCompiler,
        ArtistRole.Remixer,
        ArtistRole.Arranger,
        ArtistRole.Writer,
      ]
    case ContentType.Podcast:
      return [...commonRoles, ArtistRole.Producer, ArtistRole.Writer, ArtistRole.Host]
    case ContentType.Book:
      return [...commonRoles, ArtistRole.Author, ArtistRole.Writer, ArtistRole.Illustrator, ArtistRole.Editor]
    case ContentType.Software:
      return [...commonRoles, ArtistRole.Developer, ArtistRole.Designer, ArtistRole.Producer, ArtistRole.Writer]
    case ContentType.Collection:
      return [...commonRoles, ArtistRole.Producer, ArtistRole.Director, ArtistRole.Composer, ArtistRole.Author, ArtistRole.Writer, ArtistRole.Editor]
    default:
      return commonRoles
  }
}
export const isValidUrl = (url: string) => {
  try {
    new URL(url)
    return true
  } catch {
    return false
  }
}

const youtubeHostnames = ['youtube.com', 'youtu.be', 'youtube-nocookie.com']

export const isHttpLink = (url: string): boolean => {
  try {
    return ['http:', 'https:'].includes(new URL(url).protocol)
  } catch {
    return false
  }
}

// a youtube link has to be embedded in an iframe, any other link is played as a video file
export const isYoutubeLink = (url: string): boolean => {
  try {
    const hostname = new URL(url).hostname.toLowerCase().replace(/^(www|m)\./, '')
    // the scheme is checked too, javascript://youtube.com/... would otherwise run in the iframe
    return isHttpLink(url) && youtubeHostnames.includes(hostname)
  } catch {
    return false
  }
}

// turns a youtube link of any form (watch, share, shorts, embed) into the embed link an iframe accepts, null for the other links
export const getYoutubeEmbedLink = (url: string): string | null => {
  if (!isYoutubeLink(url)) {
    return null
  }

  // the id is the `v` parameter on a watch link, the last path segment on the other ones
  const parsedUrl = new URL(url)
  const videoId = parsedUrl.searchParams.get('v') || parsedUrl.pathname.split('/').filter(Boolean).pop()

  return videoId ? `https://www.youtube.com/embed/${videoId}` : null
}

export const getSelectableVideoCodecs = (): VideoCodec[] => {
  return Object.values(VideoCodec)
}

export const getSelectableVideoResolutions = (): VideoResolution[] => {
  return Object.values(VideoResolution)
}

export const getSelectableAudioCodecs = (): AudioCodec[] => {
  return Object.values(AudioCodec)
}

export const getSelectableAudioBitrateSamplings = (): AudioBitrateSampling[] => {
  return Object.values(AudioBitrateSampling)
}

export const getSelectableAudioChannels = (): AudioChannels[] => {
  return Object.values(AudioChannels)
}

export const getSelectableContainers = () => {
  return [
    'mkv',
    'mp4',
    'avi',
    'mov',
    'wmv',
    'flv',
    'webm',
    'm4v',
    '3gp',
    'ogv',
    'ts',
    'mts',
    'm2ts',
    'vob',
    'iso',
    'img',
    'bin',
    'cue',
    'flac',
    'mp3',
    'wav',
    'aac',
    'ogg',
    'm4a',
    'wma',
    'opus',
    'pdf',
    'epub',
    'mobi',
    'azw3',
    'cbz',
    'cbr',
    'zip',
    'rar',
    '7z',
    'tar',
    'gz',
    'bz2',
    'xz',
  ]
}

export const scrollToHash = () => {
  ;(function h() {
    const e = document.querySelector(location.hash)
    if (e) {
      e.scrollIntoView({ behavior: 'smooth' })
    } else {
      setTimeout(h, 100)
    }
  })()
}
export const getHostname = () => {
  return window.location.hostname
}
export const isRouteProtected = (path: string) => {
  return ['/login', '/register', '/apply', '/reset-password', '/home/index.html'].indexOf(path) < 0
}
// the login page, sending the user back to the current page once logged in. On the login page
// itself, its own return target is kept.
export const loginLocation = () => {
  const { pathname, search } = window.location
  return pathname === '/login' ? `/login${search}` : `/login?redirect=${encodeURIComponent(pathname + search)}`
}
// tells the web server whether to serve the app or the custom front page at /, see docs/src/customization.md
// (lax, so it is also sent when following a link to the site from elsewhere)
// cookieStore only exists in secure contexts (https/localhost), hence the optional chaining
export const setLoggedInCookie = (loggedIn: boolean): Promise<void> =>
  Promise.resolve(
    loggedIn
      ? window.cookieStore?.set({ name: 'arcadia_logged_in', value: '1', path: '/', sameSite: 'lax', expires: Date.now() + 365 * 24 * 3600 * 1000 })
      : window.cookieStore?.delete({ name: 'arcadia_logged_in', path: '/' }),
  )
export const hasLoggedInCookie = () => /(^|;\s*)arcadia_logged_in=1(;|$)/.test(document.cookie)
export const isReleaseDateRequired = (contentType: ContentType): boolean => {
  const contentTypesRequiringReleaseDate: ContentType[] = [
    ContentType.Movie,
    ContentType.TvShow,
    ContentType.Music,
    ContentType.Podcast,
    ContentType.Software,
    ContentType.LivePerformance,
  ]
  return contentTypesRequiringReleaseDate.includes(contentType)
}

export const formatDateToLocalString = (date: Date): string => {
  const year = date.getFullYear()
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')
  return `${year}-${month}-${day}`
}

export const formatNumber = (value: number): string => {
  return value.toLocaleString()
}

export const formatBp = (rawValue: number, decimalPlaces: number, showDecimals = false, displayDecimalPlaces?: number): string => {
  const shifted = rawValue / Math.pow(10, decimalPlaces)
  const display = displayDecimalPlaces ?? decimalPlaces
  const truncated = showDecimals ? shifted : Math.trunc(shifted)
  return truncated.toLocaleString(undefined, {
    minimumFractionDigits: showDecimals ? display : 0,
    maximumFractionDigits: showDecimals ? display : 0,
  })
}

export const secondsToReadable = (seconds: number): string => {
  if (seconds < 60) return `${seconds}s`
  const days = Math.floor(seconds / 86400)
  const hours = Math.floor((seconds % 86400) / 3600)
  const minutes = Math.floor((seconds % 3600) / 60)
  if (days > 0) return hours > 0 ? `${days}d ${hours}h` : `${days}d`
  if (hours > 0) return minutes > 0 ? `${hours}h ${minutes}m` : `${hours}h`
  return `${minutes}m`
}

export const rawToDisplayBp = (rawValue: number, decimalPlaces: number): number => {
  return rawValue / Math.pow(10, decimalPlaces)
}

export const displayToRawBp = (displayValue: number, decimalPlaces: number): number => {
  return Math.round(displayValue * Math.pow(10, decimalPlaces))
}

export const parseDateStringToLocal = (dateStr: string): Date | null => {
  const match = dateStr.match(/^(\d{4})-(\d{2})-(\d{2})/)
  if (!match) return null
  const [, year, month, day] = match.map(Number)
  return new Date(year, month - 1, day)
}

export const formatDateTimeLabel = (period: string, interval: StatsInterval): string => {
  const periodFormatOptions: Record<string, Intl.DateTimeFormatOptions> = {
    [StatsInterval.Year]: { year: 'numeric', timeZone: 'UTC' },
    [StatsInterval.Month]: { month: 'long', year: 'numeric', timeZone: 'UTC' },
    [StatsInterval.Day]: { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' },
    [StatsInterval.Hour]: { day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit', timeZone: 'UTC' },
  }
  const date = new Date(period)
  if (interval === StatsInterval.Week) {
    const tmp = new Date(Date.UTC(date.getUTCFullYear(), date.getUTCMonth(), date.getUTCDate()))
    tmp.setUTCDate(tmp.getUTCDate() + 4 - (tmp.getUTCDay() || 7))
    const weekNumber = Math.ceil(((tmp.getTime() - new Date(Date.UTC(tmp.getUTCFullYear(), 0, 1)).getTime()) / 86400000 + 1) / 7)
    return `W${weekNumber} ${date.getUTCFullYear()}`
  }
  return date.toLocaleString('default', periodFormatOptions[interval])
}

/**
 * Handle keydown events on a form and prevent implicit submit when the return key is pressed
 * Only use via @keydown.enter for now
 * @param {KeyboardEvent} event The keyboard event emitted by the form
 *
 */
export const validatePasswordStrength = (password: string, t: (key: string) => string): { isValid: boolean; message: string } => {
  if (password.length < 12) {
    return { isValid: false, message: t('auth_validation.password_too_short') }
  }
  if (!/[A-Z]/.test(password)) {
    return { isValid: false, message: t('auth_validation.password_no_uppercase') }
  }
  if (!/[a-z]/.test(password)) {
    return { isValid: false, message: t('auth_validation.password_no_lowercase') }
  }
  if (!/\d/.test(password)) {
    return { isValid: false, message: t('auth_validation.password_no_number') }
  }
  return { isValid: true, message: '' }
}

export const isValidEmail = (email: string) => /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)

export const onFormKeydown = (event: KeyboardEvent) => {
  const target = event.target

  if (target instanceof HTMLInputElement && !['button', 'submit', 'reset', 'checkbox', 'radio', 'file'].includes(target.type)) {
    event.preventDefault()
  }
}

export const referrerPolicy = (url: string | null | undefined) => referrerPolicyFor(url, config.referrer_allowed_domains ?? [])

// `<elysia>/i/<file>` becomes `<elysia>/m/<file>`, which Elysia serves as the original when no medium was generated
export const mediumImageUrl = (url: string) => {
  for (const base of config.elysia_public_urls ?? []) {
    const prefix = `${base.replace(/\/+$/, '')}/i/`
    if (url.startsWith(prefix)) return `${prefix.slice(0, -3)}/m/${url.slice(prefix.length)}`
  }
  return url
}

// the icon of the highest threshold the rating reaches
export const getRatingIcon = (ratingIcons: RatingIcon[], rating: number | null) =>
  rating === null ? undefined : ratingIcons.filter((icon) => icon.minimum_rating <= rating).sort((a, b) => b.minimum_rating - a.minimum_rating)[0]
// reads a route query value or param as a single string: the first occurrence when the key is repeated,
// and an empty string when the key is missing or has no value (`?key`)
export const routeValue = (value: LocationQueryValue | LocationQueryValue[] | undefined): string => (Array.isArray(value) ? value[0] : value) ?? ''
