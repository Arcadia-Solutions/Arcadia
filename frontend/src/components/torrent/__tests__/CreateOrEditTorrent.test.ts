import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import PrimeVue from 'primevue/config'
import Tooltip from 'primevue/tooltip'
import FileUpload from 'primevue/fileupload'
import CreateOrEditTorrent from '../CreateOrEditTorrent.vue'
import { uploadTorrent } from '@/services/api/torrentService'
import {
  BookFormat,
  ContentType,
  Extras,
  Features,
  Language,
  Source,
  type EditionGroupDetails,
  type Torrent,
  type TorrentHierarchy,
  type UploadInformation,
} from '@/services/api-schema'
import { useEditionGroupStore } from '@/stores/editionGroup'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { useTitleGroupStore } from '@/stores/titleGroup'
import { useUserStore } from '@/stores/user'

vi.mock('vue-i18n', () => ({ useI18n: () => ({ t: (key: string) => key }) }))
vi.mock('@/main', () => ({ showToast: vi.fn(), i18n: { global: { t: (key: string) => key } } }))
vi.mock('@/services/api/torrentService', () => ({ uploadTorrent: vi.fn() }))
// the generated client sends its requests with it
const { request } = vi.hoisted(() => ({ request: vi.fn() }))
vi.mock('@/services/api/api', () => ({ default: { request } }))

const mediainfo = (width: string, height: string, name = 'Some.Movie.2020.1080p.BluRay.Remux-GRP') => `General
Complete name                            : /home/me/${name}.mkv
Format                                   : Matroska

Video
Format                                   : AVC
Width                                    : ${width} pixels
Height                                   : ${height} pixels
Scan type                                : Progressive

Audio
Format                                   : DTS
Channel(s)                               : 6 channels
Language                                 : Japanese

Text
Language                                 : French`

const uploadInfo: UploadInformation = {
  allow_uploader_set_torrent_bonus_points_cost: true,
  announce_url: '',
  bonus_points_given_on_upload: 0,
  default_torrent_bonus_points_cost: 250,
  external_sources: [],
}
const torrentFile = new File(['d4:infoe'], 'a.torrent')

const existingTorrent: TorrentHierarchy = {
  bonus_points_snatch_cost: 300,
  container: 'MKV',
  created_at: '',
  description: 'old description',
  download_factor: 100,
  edition_group_id: 8,
  extra_text: 'extra',
  extras: [],
  features: [Features.Remux],
  file_amount_per_type: {},
  file_list: { files: [], parent_folder: '' },
  grabbed: 0,
  id: 42,
  leechers: 0,
  logs: [],
  media: {
    media_kind: 'video',
    languages: [Language.French],
    subtitle_languages: [Language.English],
    video_codec: 'h265',
    video_resolution: '2160p',
    audio_codec: 'flac',
    audio_channels: '5.1',
    audio_bitrate: 900,
    duration: 3600,
  },
  mediainfo: 'General',
  release_group: 'GRP',
  release_name: 'Some.Movie-GRP',
  reports: [],
  seeders: 0,
  size: 0,
  staff_checked: false,
  times_completed: 0,
  trumpable: 'bad rip',
  updated_at: '',
  upload_factor: 100,
  upload_method: '',
  uploaded_as_anonymous: true,
}
const { reports: _reports, ...savedTorrent } = existingTorrent
const torrent: Torrent = { ...savedTorrent, created_by_id: 1, deleted_at: '', info_hash: [] }

beforeAll(() => {
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: vi.fn(), removeEventListener: vi.fn() }))
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  )
})

enableAutoUnmount(afterEach)

beforeEach(() => {
  setActivePinia(createPinia())
  usePublicArcadiaSettingsStore().$patch({ bonus_points_decimal_places: 2 })
  vi.mocked(uploadTorrent).mockReset().mockResolvedValue(torrent)
  request.mockReset().mockImplementation(async ({ method }) => ({ data: { data: method === 'PUT' ? torrent : uploadInfo } }))
})

const mountForm = async (details: EditionGroupDetails, props: InstanceType<typeof CreateOrEditTorrent>['$props'] = { uploadInfo }) => {
  useTitleGroupStore().content_type = details.content_type
  useEditionGroupStore().$patch({ id: 5, details, source: details.content_type === ContentType.Music ? Source.Cd : null })
  const wrapper = mount(CreateOrEditTorrent, { props, attachTo: document.body, global: { plugins: [PrimeVue], directives: { tooltip: Tooltip } } })
  await flushPromises()
  return wrapper
}
const submit = async (wrapper: VueWrapper) => {
  await wrapper.find('form').trigger('submit')
  await flushPromises()
}
const errors = (wrapper: VueWrapper) => wrapper.findAll('.p-message').map((message) => message.text())
const setField = async (wrapper: VueWrapper, name: string, value: string | boolean) => {
  await wrapper.find(`[name="${name}"]`).setValue(value)
  await flushPromises()
}
const choose = async (wrapper: VueWrapper, name: string, value: string) => {
  const input = wrapper.find(`#${name}`).element
  const select = input.closest('.p-multiselect') ?? input
  select.dispatchEvent(new MouseEvent('click', { bubbles: true }))
  await flushPromises()
  const option = [...document.querySelectorAll('[role="option"]')].find(({ textContent }) => textContent?.trim() === value)
  if (!option) throw new Error(`no option ${value} for ${name}`)
  option.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
  option.dispatchEvent(new MouseEvent('click', { bubbles: true }))
  await flushPromises()
}
const selectFile = async (wrapper: VueWrapper, accept: string, file: File, index = 0) => {
  wrapper
    .findAllComponents(FileUpload)
    .filter((upload) => upload.props('accept') === accept)
    [index].vm.$emit('select', { files: [file] })
  await flushPromises()
}

describe('uploading a torrent', () => {
  it.each<[string, EditionGroupDetails, string[]]>([
    [
      'video',
      { content_type: 'movie' },
      ['error.enter_mediainfo', 'error.select_container', 'error.select_codec', 'error.select_resolution', 'error.select_codec', 'error.select_torrent_file'],
    ],
    ['music', { content_type: 'music' }, ['error.select_container', 'error.select_codec', 'error.select_torrent_file']],
    ['audiobook', { content_type: 'book', book_format: BookFormat.Audiobook }, ['error.select_codec', 'error.select_torrent_file']],
    ['ebook', { content_type: 'book', book_format: BookFormat.Ebook }, ['error.select_torrent_file']],
    ['software', { content_type: 'software' }, ['error.select_container', 'error.select_torrent_file']],
  ])('is refused without the attributes required for %s', async (_, details, expected) => {
    const wrapper = await mountForm(details)
    await submit(wrapper)

    expect(errors(wrapper)).toEqual(expected)
    expect(uploadTorrent).not.toHaveBeenCalled()
  })

  it('sends the attributes extracted from the mediainfo', async () => {
    const wrapper = await mountForm({ content_type: 'movie' })
    await setField(wrapper, 'mediainfo', mediainfo('1 920', '1 080'))
    await selectFile(wrapper, '.torrent', torrentFile)
    await setField(wrapper, 'extra_text', '   ')
    await submit(wrapper)

    expect(errors(wrapper)).toEqual([])
    expect(vi.mocked(uploadTorrent).mock.calls).toEqual([
      [
        {
          id: 0,
          edition_group_id: 5,
          torrent_file: torrentFile,
          // without the path of the uploader's disk
          mediainfo: mediainfo('1 920', '1 080').replace('/home/me/', ''),
          release_name: 'Some.Movie.2020.1080p.BluRay.Remux-GRP',
          release_group: 'GRP',
          container: 'MKV',
          video_codec: 'h264',
          video_resolution: '1080p',
          video_resolution_other_x: null,
          video_resolution_other_y: null,
          audio_codec: 'dts',
          audio_channels: '5.1',
          audio_bitrate: null,
          audio_bitrate_sampling: null,
          languages: ['Japanese'],
          subtitle_languages: ['French'],
          features: ['Remux'],
          duration: null,
          version: null,
          description: '',
          extra_text: null,
          extras: [],
          logs: [],
          trumpable: null,
          uploaded_as_anonymous: false,
          bonus_points_snatch_cost: 250,
        },
      ],
    ])
    // toEqual considers all the files equal
    expect(new Map(Object.entries(vi.mocked(uploadTorrent).mock.calls[0][0])).get('torrent_file')).toBe(torrentFile)
    expect(wrapper.emitted('done')).toEqual([[torrent]])
  })

  it('sends the resolution of the mediainfo when it is not a standard one', async () => {
    const wrapper = await mountForm({ content_type: 'movie' })
    await setField(wrapper, 'mediainfo', mediainfo('1 000', '500', 'Some.Movie-GRP'))
    await selectFile(wrapper, '.torrent', torrentFile)
    await submit(wrapper)

    expect(vi.mocked(uploadTorrent).mock.calls[0][0]).toMatchObject({
      video_resolution: 'Other',
      video_resolution_other_x: 1000,
      video_resolution_other_y: 500,
    })
  })

  it('sends the fields filled by hand, and the rip logs decoded', async () => {
    const wrapper = await mountForm({ content_type: 'music' })
    await setField(wrapper, 'container', 'flac')
    await choose(wrapper, 'audio_codec', 'flac')
    await setField(wrapper, 'description', 'my rip')
    await setField(wrapper, 'anonymous', true)
    await selectFile(wrapper, '.torrent', torrentFile)
    // EAC writes UTF-16 with a BOM, the other rippers UTF-8
    await selectFile(wrapper, '.log,.txt', new File([new Uint8Array([0xff, 0xfe, 0x45, 0, 0xe9, 0])], 'eac.log'))
    await selectFile(wrapper, '.log,.txt', new File(['XLD é'], 'xld.log'), 1)
    await submit(wrapper)

    expect(errors(wrapper)).toEqual([])
    expect(vi.mocked(uploadTorrent).mock.calls[0][0]).toMatchObject({
      container: 'FLAC',
      audio_codec: 'flac',
      description: 'my rip',
      uploaded_as_anonymous: true,
      logs: ['Eé', 'XLD é'],
    })
  })
})

describe('the reason of a trumpable torrent', () => {
  const mountEbookForm = async () => {
    const wrapper = await mountForm({ content_type: 'book', book_format: BookFormat.Ebook })
    await selectFile(wrapper, '.torrent', torrentFile)
    await setField(wrapper, 'is_trumpable', true)
    return wrapper
  }
  const sentReasons = () => vi.mocked(uploadTorrent).mock.calls.map(([form]) => new Map(Object.entries(form)).get('trumpable'))

  it.each(['', '   '])('is required, %j is refused', async (reason) => {
    const wrapper = await mountEbookForm()
    await setField(wrapper, 'trumpable', reason)
    await submit(wrapper)
    expect(errors(wrapper)).toEqual(['error.enter_trumpable_information'])
    expect(sentReasons()).toEqual([])

    await setField(wrapper, 'trumpable', 'bad rip')
    await submit(wrapper)
    expect(errors(wrapper)).toEqual([])
    expect(sentReasons()).toEqual(['bad rip'])
  })

  it('is not required anymore nor sent once unticked', async () => {
    const wrapper = await mountEbookForm()
    await submit(wrapper)
    expect(sentReasons()).toEqual([])

    await setField(wrapper, 'is_trumpable', false)
    await submit(wrapper)
    expect(sentReasons()).toEqual([null])
  })

  it('is kept when unticked then ticked again', async () => {
    const wrapper = await mountEbookForm()
    await setField(wrapper, 'trumpable', 'bad rip')
    await setField(wrapper, 'is_trumpable', false)
    await setField(wrapper, 'is_trumpable', true)
    await submit(wrapper)
    expect(errors(wrapper)).toEqual([])
    expect(sentReasons()).toEqual(['bad rip'])
  })
})

it('uploads extras once their kind is selected, without the attributes required otherwise', async () => {
  const wrapper = await mountForm({ content_type: 'movie' })
  await setField(wrapper, 'container', 'MKV')
  await selectFile(wrapper, '.torrent', torrentFile)
  await setField(wrapper, 'is_extras', true)
  await submit(wrapper)
  expect(errors(wrapper)).toEqual(['error.select_extras'])
  expect(uploadTorrent).not.toHaveBeenCalled()

  await choose(wrapper, 'extras', 'torrent.extras.trailer')
  await submit(wrapper)
  expect(errors(wrapper)).toEqual([])
  expect(vi.mocked(uploadTorrent).mock.calls).toEqual([[expect.objectContaining({ extras: ['trailer'], video_codec: null })]])
})

describe('editing a torrent', () => {
  const sentEdits = () => request.mock.calls.filter(([{ url, method }]) => url === '/api/torrents' && method === 'PUT').map(([{ data }]) => data)

  it('is prefilled, and sends the changes along with the other attributes', async () => {
    const wrapper = await mountForm({ content_type: 'movie' }, { initialTorrent: existingTorrent })
    expect(wrapper.find<HTMLInputElement>('[name="release_name"]').element.value).toBe('Some.Movie-GRP')
    expect(wrapper.find('#video_codec').text()).toBe('h265')
    expect(wrapper.find<HTMLInputElement>('[name="bonus_points_snatch_cost"]').element.value).toBe('3')

    await setField(wrapper, 'description', 'new description')
    await choose(wrapper, 'video_codec', 'h264')
    await submit(wrapper)

    // no torrent file is required
    expect(errors(wrapper)).toEqual([])
    expect(uploadTorrent).not.toHaveBeenCalled()
    expect(sentEdits()).toEqual([
      expect.objectContaining({
        id: 42,
        edition_group_id: 8,
        description: 'new description',
        video_codec: 'h264',
        video_resolution: '2160p',
        audio_codec: 'flac',
        audio_channels: '5.1',
        audio_bitrate: 900,
        duration: 3600,
        languages: ['French'],
        subtitle_languages: ['English'],
        features: ['Remux'],
        container: 'MKV',
        mediainfo: 'General',
        release_name: 'Some.Movie-GRP',
        release_group: 'GRP',
        extra_text: 'extra',
        trumpable: 'bad rip',
        uploaded_as_anonymous: true,
        bonus_points_snatch_cost: 300,
      }),
    ])
    expect(wrapper.emitted('done')).toEqual([[torrent]])
  })

  it('sends the reason it is trumpable changed by the staff', async () => {
    useUserStore().permissions = ['edit_torrent_trumpable']
    const wrapper = await mountForm({ content_type: 'movie' }, { initialTorrent: existingTorrent })
    expect(wrapper.find<HTMLInputElement>('[name="trumpable"]').element.value).toBe('bad rip')

    await setField(wrapper, 'trumpable', '')
    await submit(wrapper)
    expect(errors(wrapper)).toEqual(['error.enter_trumpable_information'])
    expect(sentEdits()).toEqual([])

    await setField(wrapper, 'trumpable', 'worse rip')
    await submit(wrapper)
    expect(sentEdits()).toEqual([expect.objectContaining({ trumpable: 'worse rip' })])
  })

  it('of extras requires a kind of extras, but none of the attributes', async () => {
    const wrapper = await mountForm(
      { content_type: 'movie' },
      {
        initialTorrent: {
          ...existingTorrent,
          extras: [Extras.Trailer],
          mediainfo: null,
          media: { media_kind: 'video', languages: [Language.English], subtitle_languages: [], video_codec: null, video_resolution: null, audio_codec: null },
        },
      },
    )
    await submit(wrapper)
    expect(errors(wrapper)).toEqual([])
    expect(sentEdits()).toEqual([expect.objectContaining({ extras: ['trailer'], video_codec: null, mediainfo: null })])

    await choose(wrapper, 'extras', 'torrent.extras.trailer')
    await submit(wrapper)
    expect(errors(wrapper)).toEqual(['error.select_extras'])
    expect(sentEdits()).toHaveLength(1)
  })
})
