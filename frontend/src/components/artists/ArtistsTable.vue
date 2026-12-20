<template>
  <DataTable :value="skeletonCount ? [] : artists" size="small" tableStyle="table-layout: fixed" id="artists-table" lazy :sortField :sortOrder @sort="onSort">
    <template #empty>
      <!-- a row is as tall as the artist picture -->
      <SkeletonList v-if="skeletonCount" :count="skeletonCount" height="7.75rem" class="gap-2" />
    </template>
    <Column style="width: 6.5em">
      <template #body="slotProps">
        <LoadingImage :imageLink="slotProps.data.pictures[0]" :fallback="defaultArtistPicture" />
      </template>
    </Column>
    <Column :header="t('general.name')" field="name" sortable>
      <template #body="slotProps">
        <RouterLink :to="`/artist/${slotProps.data.id}`">{{ slotProps.data.name }}</RouterLink>
        <div v-if="slotProps.data.aliases.length > 0" class="aliases">
          <i>{{ t('artist.aka') }} {{ slotProps.data.aliases.join(', ') }}</i>
        </div>
        <div class="md:hidden muted">
          <i class="pi pi-folder" v-tooltip.top="t('artist.title_groups')" /> {{ slotProps.data.title_groups_amount }} ·
          <TimeAgo :date="slotProps.data.created_at" />
        </div>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('artist.title_groups')" field="title_groups_amount" sortable style="width: 9em" />
    <Column class="desktop-only" :header="t('general.created_at')" field="created_at" sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import defaultArtistPicture from '@/assets/default_artist_picture'
import TimeAgo from '@/components/TimeAgo.vue'
import { Column, DataTable } from 'primevue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import LoadingImage from '../LoadingImage.vue'
import SkeletonList from '../SkeletonList.vue'
import type { ArtistSearchResult, ArtistSearchOrderByColumn } from '@/services/api-schema'
import type { DataTableSortEvent } from 'primevue/datatable'

defineProps<{
  artists: ArtistSearchResult[]
  sortField: ArtistSearchOrderByColumn
  sortOrder: 1 | -1
  /** Shows this many placeholder rows instead of the results while they load */
  skeletonCount?: number
}>()

const emit = defineEmits<{
  sort: [event: DataTableSortEvent]
}>()

const onSort = (event: DataTableSortEvent) => {
  emit('sort', event)
}

const { t } = useI18n()
</script>
