<template>
  <div class="subscription-table">
    <PaginatedResults v-if="results" :totalPages :initialPage="page" :totalItems :pageSize @changePage="onPageChange($event.page)">
      <DataTable v-if="results.length > 0" :value="results" size="small" tableStyle="table-layout: fixed">
        <Column :header="t('title_group.title')">
          <template #body="{ data }">
            <TitleGroupSlimHeader :titleGroup="data" :series="data.series" :affiliatedArtists="data.affiliated_artists" nameLink />
          </template>
        </Column>
        <Column style="width: 3rem">
          <template #body="{ data }">
            <Button v-tooltip.top="t('subscription.unsubscribe')" icon="pi pi-bell-slash" severity="danger" size="small" text @click="unsubscribe(data.id)" />
          </template>
        </Column>
      </DataTable>
      <div v-else class="wrapper-center">{{ t('subscription.no_subscription') }}</div>
    </PaginatedResults>
    <SkeletonList v-else :count="pageSize" height="2.25rem" class="gap-2" />
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { Button, Column, DataTable } from 'primevue'
import { showToast } from '@/main'
import PaginatedResults from '@/components/PaginatedResults.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import TitleGroupSlimHeader from '@/components/title_group/TitleGroupSlimHeader.vue'
import { OrderByDirection, type PaginatedResultsTitleGroupHierarchyLiteResultsInner } from '@/services/api-schema'
import { routeValue } from '@/services/helpers'

const props = defineProps<{
  fetchFunction: (request: { page: number; page_size: number; order_by_direction: 'asc' | 'desc' }) => Promise<{
    results: PaginatedResultsTitleGroupHierarchyLiteResultsInner[]
    total_items: number
  }>
  unsubscribeFunction: (titleGroupId: number) => Promise<void>
}>()

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const results = ref<PaginatedResultsTitleGroupHierarchyLiteResultsInner[]>()
const totalItems = ref(0)
const page = ref(1)
const pageSize = ref(25)
const totalPages = computed(() => Math.ceil(totalItems.value / pageSize.value))

const orderByDirectionValues: string[] = Object.values(OrderByDirection)
const isOrderByDirection = (value: unknown): value is OrderByDirection => typeof value === 'string' && orderByDirectionValues.includes(value)

const load = () => {
  props
    .fetchFunction({
      page: page.value,
      page_size: pageSize.value,
      order_by_direction: isOrderByDirection(route.query.order_by_direction) ? route.query.order_by_direction : OrderByDirection.Desc,
    })
    .then((data) => {
      results.value = data.results
      totalItems.value = data.total_items
    })
}

const onPageChange = (newPage: number) => {
  router.push({ query: { ...route.query, page: String(newPage) } })
}

const unsubscribe = (titleGroupId: number) => {
  props.unsubscribeFunction(titleGroupId).then(() => {
    showToast('', t('title_group.unsubscription_successful'), 'success', 3000)
    load()
  })
}

onMounted(() => {
  page.value = route.query.page ? parseInt(routeValue(route.query.page)) : 1
  load()
})

watch(
  () => route.query,
  () => {
    page.value = route.query.page ? parseInt(routeValue(route.query.page)) : 1
    load()
  },
  { deep: true },
)
</script>

<style scoped>
.subscription-table {
  margin-top: 1rem;
}
</style>
