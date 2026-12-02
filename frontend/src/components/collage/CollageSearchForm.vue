<template>
  <ContentContainer>
    <Form @submit="fetchCollages">
      <FloatLabel>
        <InputText v-model="form.name" name="name" size="small" />
        <label for="name">{{ t('general.name') }}</label>
      </FloatLabel>
      <div class="wrapper-center mt-3">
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
import {
  searchCollages,
  type CollageSearchOrderByColumn,
  type OrderByDirection,
  type PaginatedResultsCollageSearchResult,
  type SearchCollagesQuery,
} from '@/services/api-schema'

const { t } = useI18n()

const props = defineProps<{
  orderByColumn: CollageSearchOrderByColumn
  orderByDirection: OrderByDirection
}>()

const form = ref<Omit<SearchCollagesQuery, 'order_by_column' | 'order_by_direction'>>({
  name: '',
  page: 1,
  page_size: collageSearchPageSize,
  tags: [],
})
const loading = defineModel<boolean>('loading', { default: false })
const collageSearchResponse = ref<PaginatedResultsCollageSearchResult>()

onMounted(() => {
  fetchCollages()
})

watch(
  () => [props.orderByColumn, props.orderByDirection],
  () => fetchCollages(),
)

const fetchCollages = () => {
  loading.value = true
  searchCollages({ ...form.value, order_by_column: props.orderByColumn, order_by_direction: props.orderByDirection })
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
