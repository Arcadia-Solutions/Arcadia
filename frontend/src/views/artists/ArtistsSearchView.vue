<template>
  <div v-if="initialForm">
    <div class="wrapper-center actions">
      <i class="pi pi-bookmark" v-tooltip.top="t('artist.bookmarked_artists')" />
    </div>
    <ArtistsSearchForm ref="searchFormRef" :initialForm :loading class="mb-3" />
    <PaginatedResults
      v-if="initialForm"
      :totalPages
      :initialPage="initialForm.page"
      :totalItems="totalResults"
      :pageSize
      @changePage="searchFormRef.changePage($event.page)"
    >
      <ArtistsTable :artists :skeletonCount="loading ? pageSize : 0" :sortField="initialForm.order_by_column" :sortOrder @sort="onSort" />
    </PaginatedResults>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch, nextTick } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import type { VNodeRef } from 'vue'
import ArtistsSearchForm from '@/components/artists/ArtistsSearchForm.vue'
import ArtistsTable from '@/components/artists/ArtistsTable.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import { searchArtists, type SearchArtistsRequest, type ArtistSearchResult, ArtistSearchOrderByColumn, OrderByDirection } from '@/services/api-schema'
import type { DataTableSortEvent } from 'primevue/datatable'
import { routeValue } from '@/services/helpers'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const searchFormRef = ref<VNodeRef | null>(null)

const artists = ref<ArtistSearchResult[]>([])
const loading = ref(false)
const initialForm = ref<SearchArtistsRequest | null>(null)
const totalResults = ref(0)
const pageSize = ref(0)
const totalPages = computed(() => Math.ceil(totalResults.value / pageSize.value))
const sortOrder = computed(() => (initialForm.value?.order_by_direction === OrderByDirection.Asc ? 1 : -1))

const onSort = (event: DataTableSortEvent) => {
  router.push({
    query: {
      ...route.query,
      order_by_column: typeof event.sortField === 'string' ? event.sortField : undefined,
      order_by_direction: event.sortOrder === 1 ? OrderByDirection.Asc : OrderByDirection.Desc,
    },
  })
}

const search = (form: SearchArtistsRequest) => {
  loading.value = true
  searchArtists(form)
    .finally(() => {
      loading.value = false
    })
    .then((results) => {
      pageSize.value = form.page_size
      totalResults.value = results.total_items
      artists.value = results.results
    })
}

const loadFormFromUrl = () => {
  loading.value = true
  initialForm.value = null
  nextTick().then(() => {
    const form: SearchArtistsRequest = {
      name: route.query.name?.toString() ?? '',
      page: route.query.page ? parseInt(routeValue(route.query.page)) : 1,
      page_size: route.query.page_size ? parseInt(routeValue(route.query.page_size)) : 50,
      order_by_column: Object.values(ArtistSearchOrderByColumn).find((column) => column === route.query.order_by_column) ?? 'name',
      order_by_direction: Object.values(OrderByDirection).find((direction) => direction === route.query.order_by_direction) ?? 'asc',
    }
    initialForm.value = form
    pageSize.value = initialForm.value.page_size
    search(initialForm.value)
  })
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

<style scoped>
.actions i {
  margin: 0.5rem;
  color: var(--p-text-color);
}
</style>
