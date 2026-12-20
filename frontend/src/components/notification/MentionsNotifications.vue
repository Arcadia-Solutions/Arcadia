<template>
  <DataTable :sortField :sortOrder @sort="onSort" v-if="notifications.length > 0" :value="notifications" size="small" tableStyle="table-layout: fixed">
    <Column class="desktop-only" :header="t('notification.mentioned_by')" field="mentioned_by.username" sortable style="width: 12em">
      <template #body="slotProps">
        <UsernameEnriched :user="slotProps.data.mentioned_by" />
      </template>
    </Column>
    <Column :header="t('notification.mentioned_in')" field="parent_name" sortable>
      <template #body="slotProps">
        <div @click="markParentAsRead(parentPath(slotProps.data))">
          <RouterLink :to="mentionLink(slotProps.data)">{{ slotProps.data.parent_name }}</RouterLink>
        </div>
        <div class="md:hidden muted"><UsernameEnriched :user="slotProps.data.mentioned_by" /> · <TimeAgo :date="slotProps.data.created_at" /></div>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('notification.notified_at')" field="created_at" sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
  </DataTable>
  <div v-else class="text-center">
    {{ t('notification.no_notification') }}
  </div>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import UsernameEnriched from '@/components/user/UsernameEnriched.vue'
import { Column, DataTable } from 'primevue'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useNotificationsStore } from '@/stores/notifications'
import { OrderByDirection, type NotificationMention } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

const props = defineProps<{
  notifications: NotificationMention[]
}>()

const notificationsStore = useNotificationsStore()
const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(
  ['mentioned_by.username', 'parent_name', 'created_at'] as const,
  null,
  OrderByDirection.Asc,
  'notifications_',
)

const parentPath = (mention: NotificationMention): string => {
  if (mention.forum_thread_id) return `/forum/thread/${mention.forum_thread_id}`
  if (mention.title_group_id) return `/title-group/${mention.title_group_id}`
  return `/torrent-request/${mention.torrent_request_id}`
}

const mentionLink = (mention: NotificationMention): string => {
  const itemId = mention.forum_post_id ?? mention.title_group_comment_id ?? mention.torrent_request_comment_id
  return `${parentPath(mention)}?post_id=${itemId}#post-${itemId}`
}

// visiting the page holding a mention marks every mention of that page as read on
// the backend, so the badge is decremented by all of them at once
const readParentPaths = ref(new Set<string>())
const markParentAsRead = (path: string) => {
  if (readParentPaths.value.has(path)) return
  readParentPaths.value.add(path)
  notificationsStore.mentions -= props.notifications.filter((mention) => parentPath(mention) === path && !mention.read_status).length
}
</script>
