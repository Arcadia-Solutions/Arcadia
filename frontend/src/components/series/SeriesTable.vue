<template>
  <DataTable
    :value="skeletonCount ? [] : series"
    size="small"
    id="series-table"
    tableStyle="table-layout: fixed"
    :sortField
    :sortOrder
    lazy
    @sort="(e: DataTableSortEvent) => emit('sort', e)"
  >
    <template #empty>
      <!-- a row is as tall as the series cover -->
      <SkeletonList v-if="skeletonCount" :count="skeletonCount" height="7.75rem" class="gap-2" />
    </template>
    <Column style="width: 6em">
      <template #body="slotProps">
        <LoadingImage :imageLink="slotProps.data.covers[0]" :fallback="defaultCover" />
      </template>
    </Column>
    <Column :header="t('general.name')" field="name" sortable>
      <template #body="slotProps">
        <RouterLink :to="`/series/${slotProps.data.id}`">{{ slotProps.data.name }}</RouterLink>
      </template>
    </Column>
    <Column :header="t('series.entry', 2)" field="title_groups_amount" sortable style="width: 7em" />
    <Column :header="t('general.tags')">
      <template #body="slotProps">
        {{ slotProps.data.tags.join(', ') }}
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import defaultCover from '@/assets/default_cover'
import { Column, DataTable } from 'primevue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import LoadingImage from '../LoadingImage.vue'
import SkeletonList from '../SkeletonList.vue'
import type { SeriesSearchResult } from '@/services/api-schema'
import type { DataTableSortEvent } from 'primevue/datatable'

defineProps<{
  series: SeriesSearchResult[]
  sortField: string
  sortOrder: number
  /** Shows this many placeholder rows instead of the results while they load */
  skeletonCount?: number
}>()

const emit = defineEmits<{
  sort: [event: DataTableSortEvent]
}>()

const { t } = useI18n()
</script>
