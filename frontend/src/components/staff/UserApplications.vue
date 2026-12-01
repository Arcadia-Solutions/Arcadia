<template>
  <PaginatedResults
    v-if="paginatedResults && paginatedResults.total_items > 0"
    :totalItems="paginatedResults.total_items"
    :pageSize="filters.page_size!"
    :totalPages="Math.ceil(paginatedResults.total_items / filters.page_size!)"
    :initialPage="filters.page!"
    @changePage="onPageChange($event.page)"
  >
    <UserApplicationComponent
      v-for="userApplication in paginatedResults.results"
      :key="userApplication.id"
      :userApplication
      @applicationUpdated="applicationUpdated"
    />
  </PaginatedResults>
  <div v-else-if="!loading && paginatedResults?.total_items === 0">
    {{ t('staff.user_application.no_applications') }}
  </div>
</template>

<script setup lang="ts">
import {
  getUserApplications,
  type GetUserApplicationsQuery,
  type PaginatedResultsUserApplicationHierarchy,
  type PaginatedResultsUserApplicationHierarchyResultsInner,
} from '@/services/api-schema'
import UserApplicationComponent from './UserApplication.vue'
import PaginatedResults from '../PaginatedResults.vue'
import { ref, onMounted, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { routeValue } from '@/services/helpers'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const loading = ref(true)

const filters = ref<GetUserApplicationsQuery>({
  page: 1,
  page_size: 50,
  status: null,
})

const paginatedResults = ref<PaginatedResultsUserApplicationHierarchy | null>(null)

const fetchApplications = () => {
  loading.value = true
  getUserApplications(filters.value)
    .finally(() => (loading.value = false))
    .then((response) => (paginatedResults.value = response))
}

const loadFiltersFromUrl = () => {
  filters.value.page = route.query.page ? parseInt(routeValue(route.query.page)) : 1
}

const onPageChange = (newPage: number) => {
  router.push({ query: { ...route.query, page: String(newPage) } })
}

const applicationUpdated = (app: PaginatedResultsUserApplicationHierarchyResultsInner) => {
  if (!paginatedResults.value) return
  paginatedResults.value.results = paginatedResults.value.results.some((a) => a.id === app.id)
    ? paginatedResults.value.results.map((a) => (a.id === app.id ? app : a))
    : [...paginatedResults.value.results, app]
}

watch(
  () => route.query,
  () => {
    loadFiltersFromUrl()
    fetchApplications()
  },
  { deep: true },
)

onMounted(() => {
  loadFiltersFromUrl()
  fetchApplications()
})
</script>

<style scoped></style>
