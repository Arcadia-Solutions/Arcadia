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
        <RouterLink :to="`/title-group/${slotProps.data.title_group_id}?torrentId=${slotProps.data.torrent_id}`">
          {{ slotProps.data.title_group_name }}
        </RouterLink>
        <div class="md:hidden muted">
          <template v-if="!slotProps.data.confirmed">
            {{ t('hit_and_run.missing_seed_time') }}: {{ secondsToReadable(slotProps.data.missing_seed_time) }} ·
          </template>
          <TimeAgo :date="slotProps.data.confirmation_at" />
        </div>
      </template>
    </Column>
    <Column :header="t('hit_and_run.status')" field="confirmed" sortable style="width: 8em">
      <template #body="slotProps">
        <Tag :value="t(slotProps.data.confirmed ? 'hit_and_run.confirmed' : 'hit_and_run.pending')" :severity="slotProps.data.confirmed ? 'danger' : 'warn'" />
      </template>
    </Column>
    <Column class="desktop-only" :header="t('hit_and_run.missing_seed_time')" field="missing_seed_time" sortable style="width: 11em">
      <template #body="slotProps">{{ slotProps.data.confirmed ? '' : secondsToReadable(slotProps.data.missing_seed_time) }}</template>
    </Column>
    <Column class="desktop-only" :header="t('hit_and_run.confirmation')" field="confirmation_at" sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.confirmation_at" />
      </template>
    </Column>
    <Column class="desktop-only" :header="t('notification.notified_at')" field="created_at" sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
    <Column style="width: 3em">
      <template #body="slotProps">
        <i v-tooltip.top="t('notification.mark_as_read')" class="pi pi-eye cursor-pointer" @click="markAsRead(slotProps.data)" />
      </template>
    </Column>
  </DataTable>
  <div v-else class="text-center">
    {{ t('notification.no_notification') }}
  </div>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { Column, DataTable, Tag } from 'primevue'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useNotificationsStore } from '@/stores/notifications'
import { OrderByDirection, markHitAndRunNotificationAsRead, type NotificationHitAndRun } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
import { secondsToReadable } from '@/services/helpers'

const props = defineProps<{
  notifications: NotificationHitAndRun[]
}>()

const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(
  ['title_group_name', 'confirmed', 'missing_seed_time', 'confirmation_at', 'created_at'] as const,
  null,
  OrderByDirection.Asc,
  'notifications_',
)
const notificationsStore = useNotificationsStore()

const visibleNotifications = computed(() => props.notifications.filter((n) => !n.read_status))

const markAsRead = (notification: NotificationHitAndRun) => {
  markHitAndRunNotificationAsRead(notification.torrent_id).then(() => {
    notification.read_status = true
    notificationsStore.hit_and_runs = Math.max(0, notificationsStore.hit_and_runs - 1)
  })
}
</script>
