<template>
  <DataTable :value="skeletonCount ? [] : collages" size="small" tableStyle="table-layout: fixed" lazy :sortField :sortOrder @sort="emit('sort', $event)">
    <template #empty>
      <SkeletonList v-if="skeletonCount" :count="skeletonCount" height="1.5rem" class="gap-2" />
    </template>
    <Column :header="t('collage.category')" field="category" :sortable style="width: 9em" />
    <Column :header="t('general.name')" field="name" :sortable>
      <template #body="slotProps">
        <RouterLink :to="`/collage/${slotProps.data.id}`">{{ slotProps.data.name }}</RouterLink>
      </template>
    </Column>
    <Column :header="t('collage.entry', 2)" field="entries_amount" :sortable style="width: 6em" />
    <Column v-if="showTags" :header="t('general.tags')">
      <template #body="slotProps">
        {{ slotProps.data.tags.join(', ') }}
      </template>
    </Column>
    <Column :header="t(addedBy ? 'general.added_by' : 'general.started_by')" sortField="created_by" :sortable style="width: 12em">
      <template #body="slotProps">
        <UsernameEnriched :user="addedBy ? slotProps.data.added_by : slotProps.data.created_by" />
      </template>
    </Column>
    <Column :header="t('general.created_at')" field="created_at" :sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
    <Column :header="t('collage.last_entry_at')" field="last_entry_at" :sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo v-if="slotProps.data.last_entry_at" :date="slotProps.data.last_entry_at" />
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { Column, DataTable } from 'primevue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import UsernameEnriched from '../user/UsernameEnriched.vue'
import SkeletonList from '../SkeletonList.vue'
import type { CollageSearchOrderByColumn, CollageSearchResult, TitleGroupCollage } from '@/services/api-schema'
import type { DataTableSortEvent } from 'primevue/datatable'

defineProps<{
  collages: CollageSearchResult[] | TitleGroupCollage[]
  showTags?: boolean
  /** Shows who added the title group into each collage instead of who started it */
  addedBy?: boolean
  /** Shows this many placeholder rows instead of the results while they load */
  skeletonCount?: number
  sortable?: boolean
  sortField?: CollageSearchOrderByColumn
  sortOrder?: 1 | -1
}>()

const emit = defineEmits<{
  sort: [event: DataTableSortEvent]
}>()

const { t } = useI18n()
</script>
<style scoped></style>
