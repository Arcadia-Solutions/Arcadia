<template>
  <ContentContainer class="search-form">
    <FloatLabel>
      <InputText v-model="searchForm.thread_name" size="small" />
      <label for="name">{{ t('forum.thread_name') }}</label>
    </FloatLabel>
    <div class="text-center">
      <Button :label="t('general.search')" size="small" @click="search" />
    </div>
  </ContentContainer>
  <PaginatedResults
    v-if="loading || searchResults.length > 0"
    :totalItems="totalResults"
    :pageSize="searchForm.page_size"
    :initialPage="searchForm.page"
    :totalPages="totalPages"
    @changePage="onPageChange"
  >
    <ForumSearchResults :searchResults :skeletonCount="loading ? searchForm.page_size : 0" />
  </PaginatedResults>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'
import { ref } from 'vue'
import ForumSearchResults from '@/components/forum/ForumSearchResults.vue'
import { useI18n } from 'vue-i18n'
import { Button, FloatLabel, InputText } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { useRoute } from 'vue-router'
import { watch } from 'vue'
import { nextTick } from 'vue'
import { searchForum, type ForumSearchQuery, type ForumSearchResult } from '@/services/api-schema'
import { routeValue } from '@/services/helpers'

const { t } = useI18n()
const router = useRouter()
const route = useRoute()

const loading = ref(false)
const searchForm = ref<ForumSearchQuery>({ thread_name: '', page: 1, page_size: 20 })
const searchResults = ref<ForumSearchResult[]>([])
const totalResults = ref<number>(0)
const totalPages = computed(() => Math.ceil(totalResults.value / searchForm.value.page_size))

const search = () => {
  searchForm.value.page = 1
  updateUrl()
}

const onPageChange = (pagination: { page: number }) => {
  searchForm.value.page = pagination.page
  updateUrl()
}

const updateUrl = () => {
  router.push({
    query: {
      thread_name: searchForm.value.thread_name,
      page: searchForm.value.page.toString(),
      page_size: searchForm.value.page_size.toString(),
    },
  })
}

const fetchSearchResultsFromUrl = () => {
  loading.value = true
  searchForm.value.page = route.query.page ? parseInt(routeValue(route.query.page)) : 1
  searchForm.value.page_size = route.query.page_size ? parseInt(routeValue(route.query.page_size)) : 20
  searchForm.value.thread_name = routeValue(route.query.thread_name)
  searchForum(searchForm.value)
    .then((response) => {
      // resets the pagination component
      searchResults.value.length = 0
      return nextTick().then(() => {
        searchResults.value = response.results
        totalResults.value = response.total_items
      })
    })
    .finally(() => (loading.value = false))
}

onMounted(() => {
  fetchSearchResultsFromUrl()
})

watch(
  () => route.query,
  () => {
    fetchSearchResultsFromUrl()
  },
  { deep: true },
)
</script>

<style scoped>
.search-form {
  margin-bottom: 1rem;
}
</style>
