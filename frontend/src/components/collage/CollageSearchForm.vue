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
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { searchCollages, type PaginatedResultsCollageSearchResult, type SearchCollagesQuery } from '@/services/api-schema'

const { t } = useI18n()

const form = ref<SearchCollagesQuery>({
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

const fetchCollages = () => {
  loading.value = true
  searchCollages(form.value)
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
