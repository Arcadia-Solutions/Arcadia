<template>
  <DataTable :sortField :sortOrder @sort="onSort" v-if="notifications.length > 0" :value="notifications" size="small" tableStyle="table-layout: fixed">
    <Column :header="t('title_group.title')" field="title_group_name" sortable>
      <template #body="slotProps">
        <div @click="markTitleGroupAsRead(slotProps.data.title_group_id)">
          <RouterLink :to="`/title-group/${slotProps.data.title_group_id}`">
            {{ slotProps.data.title_group_name }}
          </RouterLink>
          <RouterLink :to="`/title-group/${slotProps.data.title_group_id}?torrent_id=${slotProps.data.torrent_id}`">
            <i class="pi pi-arrow-right ml-1" style="color: var(--p-text-color); font-size: 0.7em" />
          </RouterLink>
        </div>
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
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useNotificationsStore } from '@/stores/notifications'
import { OrderByDirection, type NotificationTitleGroupTorrent } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

const props = defineProps<{
  notifications: NotificationTitleGroupTorrent[]
}>()

const notificationsStore = useNotificationsStore()

// visiting a title group marks every notification of that title group as read on
// the backend, so the badge is decremented by all of them at once
const readTitleGroupIds = ref(new Set<number>())
function markTitleGroupAsRead(titleGroupId: number) {
  if (readTitleGroupIds.value.has(titleGroupId)) return
  readTitleGroupIds.value.add(titleGroupId)
  notificationsStore.title_group_torrents -= props.notifications.filter((n) => n.title_group_id === titleGroupId && !n.read_status).length
}
const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(['title_group_name', 'created_at'] as const, null, OrderByDirection.Asc, 'notifications_')
</script>
