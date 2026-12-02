<template>
  <ContentContainer>
    <div id="user-edit-logs-search-inputs">
      <div class="line">
        <FloatLabel>
          <InputNumber size="small" v-model="searchForm.user_id" name="user_id" />
          <label for="user_id">{{ t('user.user') }} ID</label>
        </FloatLabel>
        <FloatLabel>
          <InputText size="small" v-model="searchForm.item_type" name="item_type" />
          <label for="item_type">{{ t('user_edit_log.item_type') }}</label>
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
import { InputNumber, InputText, FloatLabel, Button } from 'primevue'
import { UserEditChangeLogSortByColumn, type SearchUserEditChangeLogsRequest } from '@/services/api-schema'

const { t } = useI18n()
const router = useRouter()

const props = defineProps<{
  loading: boolean
  initialForm: SearchUserEditChangeLogsRequest
}>()

const searchForm = ref<SearchUserEditChangeLogsRequest>({
  page: 1,
  page_size: 20,
  user_id: undefined,
  item_type: undefined,
  sort_by_column: UserEditChangeLogSortByColumn.EditedAt,
  sort_by_direction: 'desc',
})

const changePage = (page: number) => {
  searchForm.value.page = page
  search()
}

const search = () => {
  const { sort_by_column, sort_by_direction, ...filters } = searchForm.value
  router.push({
    query: {
      tab: 'userEditLogs',
      ...Object.fromEntries(Object.entries(filters).filter(([, v]) => v !== null && v !== undefined)),
      // the table reads its sorting from the url keys used by useSortQuery
      order_by_column: sort_by_column,
      order_by_direction: sort_by_direction,
    },
  })
}

defineExpose({
  searchForm,
  changePage,
})

onMounted(() => {
  searchForm.value = { ...props.initialForm }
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
  align-items: end;
  gap: 1rem;
  margin-bottom: 1rem;
}
</style>
