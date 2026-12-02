<template>
  <ContentContainer>
    <div id="donation-search-inputs">
      <div class="line">
        <FloatLabel>
          <InputNumber size="small" v-model="searchForm.donated_by_id" name="donated_by_id" />
          <label for="donated_by_id">{{ t('donation.donated_by') }} ID</label>
        </FloatLabel>
        <FloatLabel>
          <InputNumber size="small" v-model="searchForm.created_by_id" name="created_by_id" />
          <label for="created_by_id">{{ t('general.created_by') }} ID</label>
        </FloatLabel>
      </div>
      <div class="line">
        <FloatLabel>
          <InputNumber size="small" v-model="searchForm.min_amount" name="min_amount" :min="0" :minFractionDigits="2" :maxFractionDigits="2" />
          <label for="min_amount">{{ t('donation.min_amount') }}</label>
        </FloatLabel>
        <FloatLabel>
          <InputNumber size="small" v-model="searchForm.max_amount" name="max_amount" :min="0" :minFractionDigits="2" :maxFractionDigits="2" />
          <label for="max_amount">{{ t('donation.max_amount') }}</label>
        </FloatLabel>
      </div>
      <div class="flex justify-content-center mt-3">
        <Button :loading :label="t('general.search')" @click="search" />
      </div>
    </div>
  </ContentContainer>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import ContentContainer from '@/components/ContentContainer.vue'
import { InputNumber, FloatLabel, Button } from 'primevue'
import type { SearchDonationsRequest } from '@/services/api-schema'

const { t } = useI18n()
const router = useRouter()

const props = defineProps<{
  loading: boolean
  initialForm: SearchDonationsRequest
}>()

const searchForm = ref<SearchDonationsRequest>({
  page: 1,
  page_size: 20,
  donated_by_id: null,
  created_by_id: null,
  min_amount: null,
  max_amount: null,
  donated_at_start: null,
  donated_at_end: null,
  order_by_column: 'donated_at',
  order_by_direction: 'desc',
})

const changePage = (page: number) => {
  searchForm.value.page = page
  search()
}

const search = () => {
  router.push({
    query: {
      tab: 'donations',
      ...Object.fromEntries(Object.entries(searchForm.value).filter(([, v]) => v !== null)),
    },
  })
}

defineExpose({
  searchForm,
  changePage,
})

onMounted(() => {
  searchForm.value = props.initialForm
})

watch(
  () => searchForm.value,
  (newVal, oldVal) => {
    if (newVal.page === oldVal.page) {
      searchForm.value.page = 1
    }
  },
  { deep: true },
)
</script>

<style scoped>
.line {
  display: flex;
  gap: 1rem;
  margin-bottom: 1rem;
}
</style>
