<template>
  <DataTable :value="skeletonCount ? [] : collages" size="small" tableStyle="table-layout: fixed">
    <template #empty>
      <SkeletonList v-if="skeletonCount" :count="skeletonCount" height="1.5rem" class="gap-2" />
    </template>
    <Column :header="t('collage.category')" field="category" style="width: 9em" />
    <Column :header="t('general.name')">
      <template #body="slotProps">
        <RouterLink :to="`/collage/${slotProps.data.id}`">{{ slotProps.data.name }}</RouterLink>
      </template>
    </Column>
    <Column :header="t('collage.entry', 2)" field="entries_amount" style="width: 6em" />
    <Column v-if="showTags" :header="t('general.tags')">
      <template #body="slotProps">
        {{ slotProps.data.tags.join(', ') }}
      </template>
    </Column>
    <Column :header="t('general.started_by')" style="width: 12em">
      <template #body="slotProps">
        <UsernameEnriched :user="slotProps.data.created_by" />
      </template>
    </Column>
    <Column :header="t('general.created_at')" style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
    <Column :header="t('collage.last_entry_at')" style="width: 9em">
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
import type { CollageSearchResult } from '@/services/api-schema'

defineProps<{
  collages: CollageSearchResult[]
  showTags?: boolean
  /** Shows this many placeholder rows instead of the results while they load */
  skeletonCount?: number
}>()

const { t } = useI18n()
</script>
<style scoped></style>
