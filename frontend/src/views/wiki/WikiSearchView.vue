<template>
  <ContentContainer class="search-form">
    <FloatLabel class="mb-2">
      <InputText v-model="searchString" size="small" @keydown.enter="search" />
      <label>{{ t('general.search') }}</label>
    </FloatLabel>
    <Checkbox v-model="titleOnly" :binary="true" inputId="titleOnly" class="mr-1" />
    <label for="titleOnly">{{ t('wiki.title_only') }}</label>
    <div class="text-center">
      <Button :label="t('general.search')" size="small" :loading="loading" @click="search" />
    </div>
  </ContentContainer>
  <PaginatedResults
    v-if="loading || searchResults.length > 0"
    :totalItems="totalResults"
    :pageSize="pageSize"
    :initialPage="page"
    :totalPages="totalPages"
    @changePage="onPageChange"
  >
    <DataTable :value="loading ? [] : searchResults" size="small" tableStyle="table-layout: fixed" lazy :sortField :sortOrder @sort="onSort">
      <template #empty>
        <SkeletonList v-if="loading" :count="pageSize" height="1.5rem" class="gap-2" />
      </template>
      <Column field="title" :header="t('general.title')" sortable>
        <template #body="slotProps">
          <RouterLink :to="`/wiki/article/${slotProps.data.id}`">{{ slotProps.data.title }}</RouterLink>
          <div class="md:hidden muted">
            <TimeAgo :date="slotProps.data.created_at" /> · <i class="pi pi-pen-to-square" v-tooltip.top="t('general.updated_at')" />
            <TimeAgo :date="slotProps.data.updated_at" />
          </div>
        </template>
      </Column>
      <Column class="desktop-only" field="created_at" :header="t('general.created_at')" sortable style="width: 9em">
        <template #body="slotProps"><TimeAgo :date="slotProps.data.created_at" /></template>
      </Column>
      <Column class="desktop-only" field="updated_at" :header="t('general.updated_at')" sortable style="width: 9em">
        <template #body="slotProps"><TimeAgo :date="slotProps.data.updated_at" /></template>
      </Column>
    </DataTable>
  </PaginatedResults>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { ref, computed, onMounted, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter, useRoute } from 'vue-router'
import { Button, FloatLabel, InputText, DataTable, Column, Checkbox } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import { OrderByDirection, searchWikiArticles, WikiSearchOrderByColumn, type WikiSearchResult } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

const { t } = useI18n()
const router = useRouter()
const route = useRoute()

const searchResults = ref<WikiSearchResult[]>([])
const totalResults = ref(0)
const loading = ref(false)
const searchString = ref('')
const titleOnly = ref(true)
const page = ref(1)
const pageSize = 25
const totalPages = computed(() => Math.ceil(totalResults.value / pageSize))
const { sortColumn, sortDirection, sortField, sortOrder, onSort } = useSortQuery(
  Object.values(WikiSearchOrderByColumn),
  WikiSearchOrderByColumn.CreatedAt,
  OrderByDirection.Desc,
)

const onPageChange = (pagination: { page: number }) => {
  page.value = pagination.page
  updateUrl()
}

const search = () => {
  page.value = 1
  updateUrl()
}

const updateUrl = () => {
  router.push({
    query: {
      ...route.query,
      search_string: searchString.value || undefined,
      title_only: titleOnly.value ? 'true' : 'false',
      page: page.value.toString(),
    },
  })
}

const fetchResults = () => {
  searchString.value = route.query.search_string?.toString() ?? ''
  titleOnly.value = route.query.title_only !== 'false'
  page.value = route.query.page ? parseInt(route.query.page.toString()) : 1

  loading.value = true
  searchWikiArticles({
    search_string: searchString.value,
    title_only: titleOnly.value,
    page: page.value,
    page_size: pageSize,
    order_by_column: sortColumn.value,
    order_by_direction: sortDirection.value,
  })
    .then((response) => {
      searchResults.value = response.results
      totalResults.value = response.total_items
    })
    .finally(() => {
      loading.value = false
    })
}

onMounted(() => fetchResults())

watch(
  () => route.query,
  () => fetchResults(),
  { deep: true },
)
</script>

<style scoped>
.search-form {
  margin-bottom: 1rem;
  display: flex;
  gap: 1rem;
  flex-wrap: wrap;
  align-items: center;
}
</style>
