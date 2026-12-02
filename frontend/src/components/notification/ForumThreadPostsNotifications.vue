<template>
  <DataTable :sortField :sortOrder @sort="onSort" v-if="notifications.length > 0" :value="notifications" size="small" tableStyle="table-layout: fixed">
    <Column :header="t('forum.thread_name')" field="forum_thread_name" sortable>
      <template #body="slotProps">
        <ForumThreadName
          :threadName="slotProps.data.forum_thread_name"
          :threadId="slotProps.data.forum_thread_id"
          :postId="slotProps.data.forum_post_id"
          @click="slotProps.data.is_read ? null : (notificationsStore.forum_thread_posts -= 1)"
        />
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
import ForumThreadName from '../forum/ForumThreadName.vue'
import { useNotificationsStore } from '@/stores/notifications'
import { OrderByDirection, type NotificationForumThreadPost } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

defineProps<{
  notifications: NotificationForumThreadPost[]
}>()

const notificationsStore = useNotificationsStore()
const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(['forum_thread_name', 'created_at'] as const, null, OrderByDirection.Asc, 'notifications_')
</script>
