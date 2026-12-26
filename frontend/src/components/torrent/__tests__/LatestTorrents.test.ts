import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import en from '@/i18n/en.json'
import LatestTorrents from '../LatestTorrents.vue'
import { ContentType, type TitleGroupHierarchyLite } from '@/services/api-schema'

vi.mock('@/main', () => ({ showToast: vi.fn(), i18n: { global: { t: (key: string) => key } } }))

const titleGroup = (id: number): TitleGroupHierarchyLite => ({
  id,
  name: `Title ${id}`,
  content_type: ContentType.Movie,
  covers: [],
  tags: [],
  affiliated_artists: [],
  edition_groups: [],
  original_release_date: null,
  original_release_date_only_year_known: false,
  public_ratings: [],
  user_rating_count: 0,
})

const mountComponent = (props: Partial<InstanceType<typeof LatestTorrents>['$props']>) =>
  mount(LatestTorrents, {
    props: { titleGroups: [], containerTitle: 'Torrents', containerTitleLink: '/torrents', ...props },
    global: {
      plugins: [createI18n({ legacy: false, locale: 'en', messages: { en } })],
      stubs: { RouterLink: true, TitleGroupPreviewCoverOnly: true, CoverSkeleton: true },
    },
  })

describe('LatestTorrents', () => {
  it.each([
    ['uploads', en.user.no_uploads_explanation],
    ['snatches', en.user.no_snatches_explanation],
  ] as const)('explains that there are no %s when the list is empty', (type, explanation) => {
    const wrapper = mountComponent({ type })
    expect(wrapper.text()).toContain(explanation)
    expect(wrapper.find('.last-uploads').exists()).toBe(false)
  })

  it('displays the covers without the explanation when there are torrents', () => {
    const wrapper = mountComponent({ type: 'uploads', titleGroups: [titleGroup(1), titleGroup(2)] })
    expect(wrapper.findAll('title-group-preview-cover-only-stub')).toHaveLength(2)
    expect(wrapper.text()).not.toContain(en.user.no_uploads_explanation)
  })

  it('displays no explanation when the list is empty and has no type (home page)', () => {
    const wrapper = mountComponent({})
    expect(wrapper.find('.content-body').text()).toBe('')
  })
})
