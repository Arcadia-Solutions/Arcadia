<template>
  <div class="unauthorized-access-table">
    <UnauthorizedAccessSearchForm v-if="initialForm" ref="searchFormRef" :loading :initialForm />
    <PaginatedResults
      v-if="initialForm && records"
      :totalPages
      :initialPage="initialForm.page"
      :totalItems="totalItems"
      :pageSize
      @changePage="searchFormRef.changePage($event.page)"
    >
      <DataTable :value="records" scrollable scrollHeight="70vh" size="small" tableStyle="table-layout: fixed" lazy :sortField :sortOrder @sort="onSort">
        <Column field="user.username" sortField="username" :header="t('user.user')" sortable style="width: 12em">
          <template #body="slotProps">
            <UsernameEnriched :user="slotProps.data.user" />
            <div class="md:hidden muted">
              {{ slotProps.data.missing_permission }} · <TimeAgo :date="slotProps.data.created_at" />
              <div class="break-all">{{ slotProps.data.path }}</div>
            </div>
          </template>
        </Column>
        <Column class="desktop-only" field="missing_permission" :header="t('unauthorized_access.missing_permission')" sortable style="width: 14em">
          <template #body="slotProps">
            {{ slotProps.data.missing_permission }}
          </template>
        </Column>
        <Column class="desktop-only" field="path" header="path" sortable>
          <template #body="slotProps">
            {{ slotProps.data.path }}
          </template>
        </Column>
        <Column class="desktop-only" field="created_at" :header="t('general.created_at')" sortable style="width: 8em">
          <template #body="slotProps">
            <TimeAgo :date="slotProps.data.created_at" />
          </template>
        </Column>
      </DataTable>
    </PaginatedResults>
  </div>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { ref, onMounted, computed, watch, nextTick } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import { Column, DataTable } from 'primevue'
import {
  searchUnauthorizedAccessLogs,
  type PaginatedResultsUnauthorizedAccessResultsInner,
  type SearchUnauthorizedAccessLogsRequest,
  UnauthorizedAccessSortByColumn,
  UserPermission,
  OrderByDirection,
} from '@/services/api-schema'
import { routeValue } from '@/services/helpers'
import PaginatedResults from '@/components/PaginatedResults.vue'
import type { VNodeRef } from 'vue'
import UsernameEnriched from '../user/UsernameEnriched.vue'
import UnauthorizedAccessSearchForm from './UnauthorizedAccessSearchForm.vue'
import { useSortQuery } from '@/composables/useSortQuery'

const { t } = useI18n()
const route = useRoute()

const searchFormRef = ref<VNodeRef | null>(null)
const records = ref<PaginatedResultsUnauthorizedAccessResultsInner[]>()
const loading = ref(false)
const initialForm = ref<SearchUnauthorizedAccessLogsRequest | null>(null)
const totalItems = ref(0)
const pageSize = ref(20)
const totalPages = computed(() => Math.ceil(totalItems.value / pageSize.value))

const userPermissionValues: string[] = Object.values(UserPermission)
const isUserPermission = (value: unknown): value is UserPermission => typeof value === 'string' && userPermissionValues.includes(value)

const { sortColumn, sortDirection, sortField, sortOrder, onSort } = useSortQuery(
  Object.values(UnauthorizedAccessSortByColumn),
  UnauthorizedAccessSortByColumn.CreatedAt,
  OrderByDirection.Desc,
)

const search = (form: SearchUnauthorizedAccessLogsRequest) => {
  loading.value = true
  searchUnauthorizedAccessLogs(form)
    .finally(() => {
      loading.value = false
    })
    .then((response) => {
      pageSize.value = form.page_size
      totalItems.value = response.total_items
      records.value = response.results
    })
}

const loadFormFromUrl = () => {
  loading.value = true
  initialForm.value = null
  nextTick().then(() => {
    const now = new Date()
    now.setHours(23, 59, 59, 999)
    const monthAgo = new Date(now.getTime() - 28 * 24 * 60 * 60 * 1000)
    monthAgo.setHours(0, 0, 0, 0)

    const form: SearchUnauthorizedAccessLogsRequest = {
      page: route.query.page ? parseInt(routeValue(route.query.page)) : 1,
      page_size: route.query.page_size ? parseInt(routeValue(route.query.page_size)) : 20,
      user_id: route.query.user_id ? parseInt(routeValue(route.query.user_id)) : undefined,
      permission: isUserPermission(route.query.permission) ? route.query.permission : undefined,
      from_date: route.query.from_date?.toString() ?? monthAgo.toISOString(),
      to_date: route.query.to_date?.toString() ?? now.toISOString(),
      sort_by_column: sortColumn.value,
      sort_by_direction: sortDirection.value,
    }

    initialForm.value = form
    pageSize.value = form.page_size
    search(form)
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
.unauthorized-access-table {
  margin-top: 1rem;
}
</style>
