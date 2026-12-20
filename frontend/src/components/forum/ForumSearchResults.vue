<template>
  <DataTable :value="skeletonCount ? [] : searchResults" size="small" tableStyle="table-layout: fixed">
    <template #empty>
      <!-- a row holds the thread name and a line of the post -->
      <SkeletonList v-if="skeletonCount" :count="skeletonCount" height="2.9rem" class="gap-2" />
    </template>
    <Column class="desktop-only" :header="`${t('forum.category')} > ${t('forum.subcategory')}`" style="width: 17%">
      <template #body="slotProps">
        <RouterLink to="/forum">
          {{ slotProps.data.category_name }}
        </RouterLink>
        &gt;
        <RouterLink :to="`/forum/sub-category/${slotProps.data.sub_category_id}`">
          {{ slotProps.data.sub_category_name }}
        </RouterLink>
      </template>
    </Column>
    <Column :header="t('forum.thread')">
      <template #body="slotProps">
        <div class="flex justify-content-between align-items-center">
          <div class="left overflow-hidden" style="min-width: 0">
            <div class="top">
              <ForumThreadName :threadId="slotProps.data.thread_id" :threadName="slotProps.data.thread_name" :postId="slotProps.data.post_id" />
            </div>
            <div class="bottom text-overflow-ellipsis white-space-nowrap overflow-hidden" style="font-size: 0.8em">
              {{ slotProps.data.post }}
            </div>
            <div class="md:hidden muted">
              <RouterLink :to="`/forum/sub-category/${slotProps.data.sub_category_id}`">{{ slotProps.data.sub_category_name }}</RouterLink>
              ·
              <span class="white-space-nowrap"
                ><TimeAgo :date="slotProps.data.post_created_at" /> {{ t('general.by') }}
                <RouterLink :to="`/user/${slotProps.data.post_created_by_id}`">{{ slotProps.data.post_created_by_username }}</RouterLink></span
              >
            </div>
          </div>
          <div class="desktop-only right text-right white-space-nowrap overflow-hidden text-overflow-ellipsis flex-shrink-0" style="max-width: 12em">
            {{ t('general.by') }}
            <RouterLink :to="`/user/${slotProps.data.post_created_by_id}`">
              {{ slotProps.data.post_created_by_username }}
            </RouterLink>
          </div>
        </div>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('general.time')" style="width: 7em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.post_created_at" />
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { Column, DataTable } from 'primevue'
import { useI18n } from 'vue-i18n'
import ForumThreadName from './ForumThreadName.vue'
import type { ForumSearchResult } from '@/services/api-schema'
import SkeletonList from '../SkeletonList.vue'

const { t } = useI18n()

defineProps<{
  searchResults: ForumSearchResult[]
  /** Shows this many placeholder rows instead of the results while they load */
  skeletonCount?: number
}>()
</script>

<style scoped></style>
