<template>
  <DataTable :value="skeletonCount ? [] : collages" size="small" tableStyle="table-layout: fixed" lazy :sortField :sortOrder @sort="emit('sort', $event)">
    <template #empty>
      <SkeletonList v-if="skeletonCount" :count="skeletonCount" height="1.5rem" class="gap-2" />
    </template>
    <Column class="desktop-only" :header="t('collage.category')" field="category" :sortable style="width: 9em" />
    <Column :header="t('general.name')" field="name" :sortable>
      <template #body="slotProps">
        <RouterLink :to="`/collage/${slotProps.data.id}`">{{ slotProps.data.name }}</RouterLink>
        <div class="md:hidden muted">
          {{ slotProps.data.category }} · <i class="pi pi-images" v-tooltip.top="t('collage.entry', 2)" /> {{ slotProps.data.entries_amount }}
          <template v-if="showTags && slotProps.data.tags.length > 0"> · {{ slotProps.data.tags.join(', ') }}</template>
          ·
          <span class="white-space-nowrap"
            ><TimeAgo :date="slotProps.data.created_at" /> {{ t('general.by') }}
            <UsernameEnriched :user="addedBy ? slotProps.data.added_by : slotProps.data.created_by"
          /></span>
          <template v-if="slotProps.data.last_entry_at">
            · <i class="pi pi-plus" v-tooltip.top="t('collage.last_entry_at')" /> <TimeAgo :date="slotProps.data.last_entry_at" />
          </template>
        </div>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('collage.entry', 2)" field="entries_amount" :sortable style="width: 6em" />
    <Column class="desktop-only" v-if="showTags" :header="t('general.tags')">
      <template #body="slotProps">
        {{ slotProps.data.tags.join(', ') }}
      </template>
    </Column>
    <Column class="desktop-only" :header="t(addedBy ? 'general.added_by' : 'general.started_by')" sortField="created_by" :sortable style="width: 12em">
      <template #body="slotProps">
        <UsernameEnriched :user="addedBy ? slotProps.data.added_by : slotProps.data.created_by" />
      </template>
    </Column>
    <Column class="desktop-only" :header="t('general.created_at')" field="created_at" :sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
    <Column class="desktop-only" :header="t('collage.last_entry_at')" field="last_entry_at" :sortable style="width: 9em">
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
