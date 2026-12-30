<template>
  <ContentContainer>
    <Form @submit="search">
      <FloatLabel>
        <InputText v-model="name" name="name" size="small" />
        <label for="name">{{ t('general.name') }}</label>
      </FloatLabel>
      <div class="text-center mt-3">
        <Button :label="t('general.search')" type="submit" :loading />
      </div>
    </Form>
  </ContentContainer>
</template>
<script lang="ts">
export const collageSearchPageSize = 50
</script>

<script setup lang="ts">
import ContentContainer from '../ContentContainer.vue'
import { InputText, Button, FloatLabel } from 'primevue'
import { Form } from '@primevue/forms'
import { onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { searchCollages, type CollageSearchOrderByColumn, type OrderByDirection, type PaginatedResultsCollageSearchResult } from '@/services/api-schema'
import { routeValue } from '@/services/helpers'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const props = defineProps<{
  page: number
  orderByColumn: CollageSearchOrderByColumn
  orderByDirection: OrderByDirection
}>()

const name = ref('')
const loading = defineModel<boolean>('loading', { default: false })
const collageSearchResponse = ref<PaginatedResultsCollageSearchResult>()

onMounted(() => {
  fetchCollages()
})

watch(
  () => [route.query.name, props.page, props.orderByColumn, props.orderByDirection],
  () => fetchCollages(),
)

const search = () => {
  router.push({ query: { ...route.query, name: name.value || undefined, page: undefined } })
}

const fetchCollages = () => {
  name.value = routeValue(route.query.name)
  loading.value = true
  searchCollages({
    name: name.value,
    tags: [],
    page: props.page,
    page_size: collageSearchPageSize,
    order_by_column: props.orderByColumn,
    order_by_direction: props.orderByDirection,
  })
    .finally(() => (loading.value = false))
    .then((response) => {
      collageSearchResponse.value = response
      emit('gotResults', response)
    })
}

const emit = defineEmits<{
  gotResults: [PaginatedResultsCollageSearchResult]
}>()

// defineProps<{
//   collage: Collage
// }>()
</script>
<style scoped></style>
