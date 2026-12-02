import { computed, ref } from 'vue'
import { searchTorrents, type TitleGroupHierarchyLite, type TorrentSearch } from '@/services/api-schema'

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
