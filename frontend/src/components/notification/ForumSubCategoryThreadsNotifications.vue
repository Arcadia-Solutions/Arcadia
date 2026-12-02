<template>
  <DataTable :sortField :sortOrder @sort="onSort" v-if="notifications.length > 0" :value="notifications" size="small" tableStyle="table-layout: fixed">
    <Column :header="t('forum.thread_name')" field="forum_thread_name" sortable>
      <template #body="slotProps">
        <RouterLink
          :to="`/forum/thread/${slotProps.data.forum_thread_id}`"
          @click="slotProps.data.read_status ? null : (notificationsStore.forum_sub_category_threads -= 1)"
        >
          {{ slotProps.data.forum_thread_name }}
        </RouterLink>
        <span class="sub-category-label">
          {{ t('general.in') }}
          <RouterLink :to="`/forum/sub-category/${slotProps.data.forum_sub_category_id}`">
            {{ slotProps.data.forum_sub_category_name }}
          </RouterLink>
        </span>
      </template>
    </Column>
    <Column :header="t('notification.notified_at')" field="created_at" sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
  </DataTable>
  <div v-else class="wrapper-center">
    {{ t('notification.no_notification') }}
  </div>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { Column, DataTable } from 'primevue'
import { useI18n } from 'vue-i18n'
import { useNotificationsStore } from '@/stores/notifications'
import { OrderByDirection, type NotificationForumSubCategoryThread } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

defineProps<{
  notifications: NotificationForumSubCategoryThread[]
}>()

const notificationsStore = useNotificationsStore()
const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(['forum_thread_name', 'created_at'] as const, null, OrderByDirection.Asc, 'notifications_')
</script>

<style scoped>
.sub-category-label {
  margin-left: 0.25rem;
  opacity: 0.7;
}
</style>
