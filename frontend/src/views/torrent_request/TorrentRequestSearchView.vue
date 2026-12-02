<template>
  <div v-if="initialForm">
    <div class="actions">
      <RouterLink v-if="userStore.permissions.includes('create_torrent_request')" to="/new-torrent-request">
        <i class="pi pi-plus" v-tooltip.top="t('torrent_request.new_request')" />
      </RouterLink>
      <i class="pi pi-user" v-tooltip.top="t('torrent_request.my_requests')" />
      <i class="pi pi-heart" v-tooltip.top="t('torrent_request.voted_requests')" />
      <i class="pi pi-bookmark" v-tooltip.top="t('torrent_request.bookmarked_requests')" />
    </div>
    <TorrentRequestSearchInputs ref="searchInputsRef" class="torrent-request-search-inputs" :loading :initialForm />
    <PaginatedResults
      v-if="initialForm"
      :totalPages
      :initialPage="initialForm.page ?? 1"
      :totalItems="totalResults"
      :pageSize
      @changePage="searchInputsRef.changePage($event.page)"
    >
      <TorrentRequestsTable
        :torrentRequests="searchResults"
        displayTitleGroup
        :skeletonCount="loading ? pageSize : 0"
        :displayFilled="initialForm.include_filled"
        sortable
        :sortField="initialForm.order_by"
        :sortOrder
        @sort="onSort"
      />
    </PaginatedResults>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, computed, watch, nextTick } from 'vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import TorrentRequestsTable from '@/components/torrent_request/TorrentRequestsTable.vue'
import TorrentRequestSearchInputs from '@/components/torrent_request/TorrentRequestSearchInputs.vue'
import { useRoute } from 'vue-router'
import type { VNodeRef } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  searchTorrentRequests,
  TorrentRequestSearchOrderBy,
  OrderByDirection,
  type SearchTorrentRequestsRequest,
  type TorrentRequestWithTitleGroupLite,
} from '@/services/api-schema'
import { useUserStore } from '@/stores/user'
import type { DataTableSortEvent } from 'primevue/datatable'
import { routeValue } from '@/services/helpers'

const { t } = useI18n()
const route = useRoute()
const userStore = useUserStore()

const searchInputsRef = ref<VNodeRef | null>(null)

const searchResults = ref<TorrentRequestWithTitleGroupLite[]>([])
const loading = ref(false)
const initialForm = ref<SearchTorrentRequestsRequest | null>(null)
const totalResults = ref(0)
const pageSize = ref(0)
const totalPages = computed(() => Math.ceil(totalResults.value / pageSize.value))

const sortOrder = computed(() => (initialForm.value?.order_by_direction === OrderByDirection.Asc ? 1 : -1))

const orderByValues: string[] = Object.values(TorrentRequestSearchOrderBy)
const isOrderBy = (value: unknown): value is TorrentRequestSearchOrderBy => typeof value === 'string' && orderByValues.includes(value)

const orderByDirectionValues: string[] = Object.values(OrderByDirection)
const isOrderByDirection = (value: unknown): value is OrderByDirection => typeof value === 'string' && orderByDirectionValues.includes(value)

const onSort = (event: DataTableSortEvent) => {
  const direction = event.sortOrder === 1 ? OrderByDirection.Asc : OrderByDirection.Desc
  if (isOrderBy(event.sortField)) searchInputsRef.value?.setSort(event.sortField, direction)
}

const search = (form: SearchTorrentRequestsRequest) => {
  loading.value = true
  searchTorrentRequests(form)
    .then((results) => {
      pageSize.value = form.page_size ?? 25
      totalResults.value = results.total_items
      searchResults.value = results.results
    })
    .finally(() => {
      loading.value = false
    })
}

const loadSearchForm = () => {
  loading.value = true
  initialForm.value = null
  nextTick().then(() => {
    const form: SearchTorrentRequestsRequest = {
      title_group_name: route.query.title_group_name?.toString() ?? null,
      tags: route.query.tags ? (Array.isArray(route.query.tags) ? route.query.tags.filter((tag) => tag !== null) : [route.query.tags.toString()]) : null,
      page: route.query.page ? parseInt(routeValue(route.query.page)) : null,
      page_size: route.query.page_size ? parseInt(routeValue(route.query.page_size)) : 25,
      order_by: isOrderBy(route.query.order_by) ? route.query.order_by : TorrentRequestSearchOrderBy.CreatedAt,
      order_by_direction: isOrderByDirection(route.query.order_by_direction) ? route.query.order_by_direction : OrderByDirection.Desc,
      include_filled: route.query.include_filled === 'true',
    }
    initialForm.value = form
    pageSize.value = initialForm.value.page_size ?? 25
    search(initialForm.value)
  })
}

onMounted(() => {
  loadSearchForm()
})

watch(
  () => route.query,
  () => {
    loadSearchForm()
  },
  { deep: true },
)
</script>

<style scoped>
.torrent-request-search-inputs {
  margin-bottom: 1.5rem;
}
.actions {
  text-align: center;
  i {
    margin: 1rem 0.5rem;
    color: var(--p-text-color);
  }
}
</style>
