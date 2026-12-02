<template>
  <div class="wrapper-center actions">
    <RouterLink to="/new-collage">
      <i class="pi pi-plus" v-tooltip.top="t('collage.new_collage')" />
    </RouterLink>
    <i class="pi pi-user" v-tooltip.top="t('collage.collages_i_started')" />
    <i class="pi pi-bookmark" v-tooltip.top="t('collage.bookmarked_collages')" />
  </div>
  <CollageSearchForm v-model:loading="loading" :orderByColumn="sortColumn" :orderByDirection="sortDirection" @gotResults="gotResults" class="mb-3" />
  <CollagesTable :collages showTags :skeletonCount="loading ? collageSearchPageSize : 0" sortable :sortField :sortOrder @sort="onSort" />
</template>
<script setup lang="ts">
import { ref } from 'vue'
import CollageSearchForm, { collageSearchPageSize } from '@/components/collage/CollageSearchForm.vue'
import CollagesTable from '@/components/collage/CollagesTable.vue'
import { useI18n } from 'vue-i18n'
import { CollageSearchOrderByColumn, OrderByDirection, type CollageSearchResult, type PaginatedResultsCollageSearchResult } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

const { t } = useI18n()

const collages = ref<CollageSearchResult[]>([])
const loading = ref(false)
const { sortColumn, sortDirection, sortField, sortOrder, onSort } = useSortQuery(
  Object.values(CollageSearchOrderByColumn),
  CollageSearchOrderByColumn.CreatedAt,
  OrderByDirection.Desc,
)

const gotResults = (collageSearchResponse: PaginatedResultsCollageSearchResult) => {
  collages.value = collageSearchResponse.results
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
