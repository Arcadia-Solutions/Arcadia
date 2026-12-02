<template>
  <div>
    <TorrentSearchInputs v-if="initialForm" ref="searchInputsRef" class="mb-4" :loading :initialForm="initialForm" :totalResults="totalItems" />
    <PaginatedResults
      v-if="initialForm"
      :totalPages
      :initialPage="initialForm.page"
      :totalItems
      :pageSize
      @changePage="searchInputsRef.changePage($event.page)"
    >
      <TitleGroupList :titleGroups :titleGroupPreview :skeletonCount="loading ? pageSize : 0" />
    </PaginatedResults>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import TorrentSearchInputs from '@/components/torrent/TorrentSearchInputs.vue'
import TitleGroupList from '@/components/title_group/TitleGroupList.vue'
import type { titleGroupPreviewMode } from '@/components/title_group/TitleGroupList.vue'
import { useRoute } from 'vue-router'
import type { VNodeRef } from 'vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import { TorrentSearchOrderByColumn, type TorrentSearch } from '@/services/api-schema'
import { torrentSearchFromQuery, useTitleGroupSearch } from '@/composables/useTitleGroupSearch'

const route = useRoute()

const searchInputsRef = ref<VNodeRef | null>(null)

const PAGE_SIZE = 25

const titleGroupPreview = ref<titleGroupPreviewMode>('table') // TODO: make a select button to switch from cover-only to table
const initialForm = ref<TorrentSearch | null>(null)
const { titleGroups, totalItems, pageSize, loading, totalPages, search } = useTitleGroupSearch(PAGE_SIZE)

const loadFormFromUrl = () => {
  const form = torrentSearchFromQuery(route.query, { page_size: PAGE_SIZE, order_by_column: TorrentSearchOrderByColumn.TorrentCreatedAt })
  initialForm.value = form
  search(form)
}

onMounted(() => {
  loadFormFromUrl()
})

watch(
  () => route.query,
  () => {
    loadFormFromUrl()
  },
  { deep: true },
)
</script>
