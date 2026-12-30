<template>
  <div class="text-center actions">
    <RouterLink to="/new-collage">
      <i class="pi pi-plus" v-tooltip.top="t('collage.new_collage')" />
    </RouterLink>
    <i class="pi pi-user" v-tooltip.top="t('collage.collages_i_started')" />
    <i class="pi pi-bookmark" v-tooltip.top="t('collage.bookmarked_collages')" />
  </div>
  <CollageSearchForm v-model:loading="loading" :page :orderByColumn="sortColumn" :orderByDirection="sortDirection" @gotResults="gotResults" class="mb-3" />
  <PaginatedResults :totalItems="totalResults" :pageSize="collageSearchPageSize" :initialPage="page" :totalPages @changePage="onPageChange">
    <CollagesTable :collages showTags :skeletonCount="loading ? collageSearchPageSize : 0" sortable :sortField :sortOrder @sort="onSort" />
  </PaginatedResults>
</template>
<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import CollageSearchForm, { collageSearchPageSize } from '@/components/collage/CollageSearchForm.vue'
import CollagesTable from '@/components/collage/CollagesTable.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import { useI18n } from 'vue-i18n'
import { CollageSearchOrderByColumn, OrderByDirection, type CollageSearchResult, type PaginatedResultsCollageSearchResult } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
import { routeValue } from '@/services/helpers'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const collages = ref<CollageSearchResult[]>([])
const loading = ref(false)
const totalResults = ref(0)
const totalPages = computed(() => Math.ceil(totalResults.value / collageSearchPageSize))
const page = computed(() => (route.query.page ? parseInt(routeValue(route.query.page)) : 1))
const { sortColumn, sortDirection, sortField, sortOrder, onSort } = useSortQuery(
  Object.values(CollageSearchOrderByColumn),
  CollageSearchOrderByColumn.CreatedAt,
  OrderByDirection.Desc,
)

const gotResults = (collageSearchResponse: PaginatedResultsCollageSearchResult) => {
  collages.value = collageSearchResponse.results
  totalResults.value = collageSearchResponse.total_items
}

const onPageChange = (pagination: { page: number }) => {
  router.push({ query: { ...route.query, page: pagination.page.toString() } })
}
</script>
<style scoped>
#collage-view {
  display: flex;
}
.actions {
  i {
    margin: 0.5rem;
    color: var(--p-text-color);
  }
}
.main-content {
  width: 80%;
  margin-right: 0.5rem;
}
</style>
