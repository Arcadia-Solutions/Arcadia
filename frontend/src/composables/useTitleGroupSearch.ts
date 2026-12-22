import { computed, ref } from 'vue'
import type { LocationQuery, LocationQueryValue } from 'vue-router'
import { searchTorrents, type TitleGroupHierarchyLite, type TorrentSearch } from '@/services/api-schema'
import { routeValue } from '@/services/helpers'

/**
 * Searches the title groups listed on a page, meant to be passed to `TitleGroupList` with
 * `:skeletonCount="loading ? pageSize : 0"` so it shows skeletons until the new results arrive.
 */
export const useTitleGroupSearch = (initialPageSize: number) => {
  const titleGroups = ref<TitleGroupHierarchyLite[]>([])
  const totalItems = ref(0)
  const pageSize = ref(initialPageSize)
  const loading = ref(false)
  const totalPages = computed(() => Math.ceil(totalItems.value / pageSize.value))

  const search = (form: TorrentSearch) => {
    loading.value = true
    pageSize.value = form.page_size
    return searchTorrents(form)
      .then((data) => {
        titleGroups.value = data.results
        totalItems.value = data.total_items
      })
      .finally(() => (loading.value = false))
  }

  return { titleGroups, totalItems, pageSize, loading, totalPages, search }
}

const parseArrayParam = (param: LocationQueryValue | LocationQueryValue[] | undefined): string[] => {
  if (!param) return []
  if (Array.isArray(param)) return param.filter((value) => value !== null)
  return param.split(',')
}

const parseBoolParam = (param: LocationQueryValue | LocationQueryValue[] | undefined): boolean | null =>
  param === 'true' ? true : param === 'false' ? false : null

/** Reads the form `TorrentSearchInputs` pushes to the URL query, `defaults` apply to the params absent from it */
export const torrentSearchFromQuery = (query: LocationQuery, defaults: Pick<TorrentSearch, 'page_size' | 'order_by_column'>): TorrentSearch => ({
  title_group_name: query.title_group_name?.toString() ?? '',
  title_group_tags: query.title_group_tags?.toString() || null,
  edition_group_name: query.edition_group_name?.toString() || null,
  edition_group_isbn_13: query.edition_group_isbn_13?.toString() || null,
  page: query.page ? parseInt(routeValue(query.page)) : 1,
  page_size: query.page_size ? parseInt(routeValue(query.page_size)) : defaults.page_size,
  torrent_created_by_username: query.torrent_created_by_username?.toString() || null,
  torrent_snatched_by_username: query.torrent_snatched_by_username?.toString() || null,
  torrent_hit_and_run_by_id: query.torrent_hit_and_run_by_id ? parseInt(routeValue(query.torrent_hit_and_run_by_id)) : null,
  torrent_staff_checked: parseBoolParam(query.torrent_staff_checked),
  torrent_reported: parseBoolParam(query.torrent_reported),
  torrent_trumpable: parseBoolParam(query.torrent_trumpable),
  user_id_bookmarks: query.user_id_bookmarks ? parseInt(routeValue(query.user_id_bookmarks)) : null,
  // @ts-expect-error what is placed in this query always comes from the form, so there shouldn't be a wrong value
  order_by_column: routeValue(query.order_by_column) || defaults.order_by_column,
  // @ts-expect-error what is placed in this query always comes from the form, so there shouldn't be a wrong value
  order_by_direction: routeValue(query.order_by_direction) || 'desc',
  order_by_public_rating_domain: query.order_by_public_rating_domain?.toString() ?? null,
  title_group_include_empty_groups: query.title_group_include_empty_groups === 'true',
  // @ts-expect-error what is placed in this query always comes from the form, so there shouldn't be a wrong value
  title_group_content_type: parseArrayParam(query.title_group_content_type),
  // @ts-expect-error what is placed in this query always comes from the form, so there shouldn't be a wrong value
  title_group_category: parseArrayParam(query.title_group_category),
  // @ts-expect-error what is placed in this query always comes from the form, so there shouldn't be a wrong value
  edition_group_source: parseArrayParam(query.edition_group_source),
  // @ts-expect-error what is placed in this query always comes from the form, so there shouldn't be a wrong value
  edition_group_book_format: parseArrayParam(query.edition_group_book_format),
  // @ts-expect-error what is placed in this query always comes from the form, so there shouldn't be a wrong value
  torrent_language: parseArrayParam(query.torrent_language),
  // @ts-expect-error what is placed in this query always comes from the form, so there shouldn't be a wrong value
  torrent_video_resolution: parseArrayParam(query.torrent_video_resolution),
})
