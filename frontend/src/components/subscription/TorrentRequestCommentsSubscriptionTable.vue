<template>
  <div class="subscription-table">
    <PaginatedResults v-if="results" :totalPages :initialPage="page" :totalItems :pageSize @changePage="onPageChange($event.page)">
      <DataTable v-if="results.length > 0" :value="results" size="small" tableStyle="table-layout: fixed" lazy :sortField :sortOrder @sort="onSort">
        <Column :header="t('torrent_request.request')" sortField="name" sortable>
          <template #body="{ data }">
            <RouterLink class="request-link" :to="`/torrent-request/${data.torrent_request.torrent_request.id}`">
              <TitleGroupSlimHeader :titleGroup="data.title_group" :series="data.series" :affiliatedArtists="data.affiliated_artists" />
            </RouterLink>
          </template>
        </Column>
        <Column :header="t('subscription.subscribed_at')" field="subscribed_at" sortable style="width: 9em">
          <template #body="{ data }">
            <TimeAgo :date="data.subscribed_at" />
          </template>
        </Column>
        <Column style="width: 3rem">
          <template #body="{ data }">
            <Button
              v-tooltip.top="t('subscription.unsubscribe')"
              icon="pi pi-bell-slash"
              severity="danger"
              size="small"
              text
              @click="confirmAction(t('subscription.unsubscribe'), () => unsubscribe(data.torrent_request.torrent_request.id))"
            />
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
import { useConfirmAction } from '@/composables/useConfirmAction'
import { useRoute, useRouter } from 'vue-router'
import { useSortQuery } from '@/composables/useSortQuery'
import TimeAgo from '@/components/TimeAgo.vue'
import { Button, Column, DataTable } from 'primevue'
import { showToast } from '@/main'
import PaginatedResults from '@/components/PaginatedResults.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import TitleGroupSlimHeader from '@/components/title_group/TitleGroupSlimHeader.vue'
import {
  getTorrentRequestCommentsSubscriptions,
  removeTorrentRequestCommentsSubscription,
  type PaginatedResultsTorrentRequestWithTitleGroupLiteResultsInner,
  OrderByDirection,
  SubscriptionOrderByColumn,
} from '@/services/api-schema'
import { routeValue } from '@/services/helpers'

const { t } = useI18n()
const confirmAction = useConfirmAction()
const route = useRoute()
const router = useRouter()
const { sortColumn, sortDirection, sortField, sortOrder, onSort } = useSortQuery(
  Object.values(SubscriptionOrderByColumn),
  SubscriptionOrderByColumn.SubscribedAt,
  OrderByDirection.Desc,
)
const results = ref<PaginatedResultsTorrentRequestWithTitleGroupLiteResultsInner[]>()
const totalItems = ref(0)
const page = ref(1)
const pageSize = ref(25)
const totalPages = computed(() => Math.ceil(totalItems.value / pageSize.value))

const load = () => {
  getTorrentRequestCommentsSubscriptions({
    page: page.value,
    page_size: pageSize.value,
    order_by_column: sortColumn.value,
    order_by_direction: sortDirection.value,
  }).then((data) => {
    results.value = data.results
    totalItems.value = data.total_items
  })
}

const onPageChange = (newPage: number) => {
  router.push({ query: { ...route.query, page: String(newPage) } })
}

const unsubscribe = (torrentRequestId: number) => {
  removeTorrentRequestCommentsSubscription(torrentRequestId).then(() => {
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

.request-link :deep(a) {
  pointer-events: none;
}
</style>
