<template>
  <DataTable :value="skeletonCount ? [] : searchResults" size="small" tableStyle="table-layout: fixed">
    <template #empty>
      <!-- a row holds a single line -->
      <SkeletonList v-if="skeletonCount" :count="skeletonCount" height="1.9rem" class="gap-2" />
    </template>
    <Column class="desktop-only" :header="t('title_group.title')" style="width: 25%">
      <template #body="slotProps">
        <RouterLink :to="`/title-group/${slotProps.data.title_group_id}`">
          {{ slotProps.data.title_group_name }}
        </RouterLink>
      </template>
    </Column>
    <Column :header="t('general.comment')">
      <template #body="slotProps">
        <div class="flex justify-content-between align-items-center">
          <div class="left overflow-hidden">
            <span class="text-overflow-ellipsis white-space-nowrap overflow-hidden block">
              {{ slotProps.data.content }}
            </span>
            <div class="md:hidden muted">
              <RouterLink :to="`/title-group/${slotProps.data.title_group_id}`">{{ slotProps.data.title_group_name }}</RouterLink>
              ·
              <span class="white-space-nowrap"
                ><TimeAgo :date="slotProps.data.created_at" /> {{ t('general.by') }}
                <RouterLink :to="`/user/${slotProps.data.created_by.id}`">{{ slotProps.data.created_by.username }}</RouterLink></span
              >
            </div>
          </div>
          <div class="desktop-only right text-right" style="width: 10em">
            {{ t('general.by') }}
            <RouterLink :to="`/user/${slotProps.data.created_by.id}`">
              {{ slotProps.data.created_by.username }}
            </RouterLink>
          </div>
        </div>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('general.time')" style="width: 7em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { Column, DataTable } from 'primevue'
import SkeletonList from '@/components/SkeletonList.vue'
import { useI18n } from 'vue-i18n'
import type { TitleGroupCommentSearchResult } from '@/services/api-schema'

const { t } = useI18n()

defineProps<{
  searchResults: TitleGroupCommentSearchResult[]
  /** Shows this many placeholder rows instead of the results while they load */
  skeletonCount?: number
}>()
</script>

<style scoped></style>
