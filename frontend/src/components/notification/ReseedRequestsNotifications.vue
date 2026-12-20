<template>
  <DataTable
    :sortField
    :sortOrder
    @sort="onSort"
    v-if="visibleNotifications.length > 0"
    :value="visibleNotifications"
    data-key="torrent_id"
    size="small"
    tableStyle="table-layout: fixed"
  >
    <Column :header="t('title_group.title')" field="title_group_name" sortable>
      <template #body="slotProps">
        <div>
          <RouterLink :to="`/title-group/${slotProps.data.title_group_id}`">
            {{ slotProps.data.title_group_name }}
          </RouterLink>
          <RouterLink :to="`/title-group/${slotProps.data.title_group_id}?torrentId=${slotProps.data.torrent_id}`">
            <i class="pi pi-arrow-right ml-1" style="color: var(--p-text-color); font-size: 0.7em" />
          </RouterLink>
        </div>
        <div class="md:hidden muted">
          {{ t('reseed_request.requested_by') }}
          <span v-for="(user, index) in slotProps.data.requested_by" :key="user.id">
            <UsernameEnriched :user="user" /><span v-if="index !== slotProps.data.requested_by.length - 1">, </span>
          </span>
          · <TimeAgo :date="slotProps.data.created_at" />
        </div>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('reseed_request.requested_by')">
      <template #body="slotProps">
        <span v-for="(user, index) in slotProps.data.requested_by" :key="user.id">
          <UsernameEnriched :user="user" /><span v-if="index !== slotProps.data.requested_by.length - 1">, </span>
        </span>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('notification.notified_at')" field="created_at" sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
    <Column style="width: 3em">
      <template #body="slotProps">
        <i v-tooltip.top="t('notification.mark_as_read')" class="pi pi-eye mark-as-read" @click="markAsRead(slotProps.data.torrent_id)" />
      </template>
    </Column>
  </DataTable>
  <div v-else class="text-center">
    {{ t('notification.no_notification') }}
  </div>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { Column, DataTable } from 'primevue'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useNotificationsStore } from '@/stores/notifications'
import UsernameEnriched from '../user/UsernameEnriched.vue'
import { OrderByDirection, markReseedRequestNotificationsAsRead, type NotificationReseedRequest } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

const props = defineProps<{
  notifications: NotificationReseedRequest[]
}>()

// marking a reseed request as read only hides it for this recipient, the row is kept in the
// database and removed by the backend once the torrent is seeded again
const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(['title_group_name', 'created_at'] as const, null, OrderByDirection.Asc, 'notifications_')
const notificationsStore = useNotificationsStore()

const dismissed = ref<Set<number>>(new Set())

const visibleNotifications = computed(() => props.notifications.filter((n) => !dismissed.value.has(n.torrent_id)))

const markAsRead = (torrentId: number) => {
  markReseedRequestNotificationsAsRead(torrentId).then(() => {
    dismissed.value.add(torrentId)
    notificationsStore.reseed_requests = Math.max(0, notificationsStore.reseed_requests - 1)
  })
}
</script>

<style scoped>
.mark-as-read {
  cursor: pointer;
}
</style>
