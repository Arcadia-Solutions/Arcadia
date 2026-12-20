<template>
  <div v-if="visibleNotifications.length > 0">
    <Button
      :label="t('notification.mark_selected_as_read')"
      icon="pi pi-check"
      size="small"
      :disabled="selected.length === 0"
      class="mb-2"
      @click="clearSelected"
    />
    <DataTable
      :sortField
      :sortOrder
      @sort="onSort"
      v-model:selection="selected"
      :value="visibleNotifications"
      data-key="torrent_id"
      size="small"
      tableStyle="table-layout: fixed"
    >
      <Column selection-mode="multiple" header-style="width: 3rem" />
      <Column :header="t('title_group.title')" field="title_group_name" sortable>
        <template #body="slotProps">
          {{ slotProps.data.title_group_name }}
          <div class="md:hidden muted">
            {{ t(`notification.deletion_reason_${slotProps.data.deletion_reason}`) }}
            <template v-if="slotProps.data.replacement_torrent_id">
              · {{ t('notification.replacement') }}
              <RouterLink :to="`/torrent/${slotProps.data.replacement_torrent_id}`">#{{ slotProps.data.replacement_torrent_id }}</RouterLink>
            </template>
            · <TimeAgo :date="slotProps.data.deleted_at" />
            <div v-if="slotProps.data.extra_information">{{ slotProps.data.extra_information }}</div>
          </div>
        </template>
      </Column>
      <Column class="desktop-only" :header="t('notification.deletion_reason')" field="deletion_reason" sortable style="width: 8em">
        <template #body="slotProps">
          {{ t(`notification.deletion_reason_${slotProps.data.deletion_reason}`) }}
        </template>
      </Column>
      <Column class="desktop-only" :header="t('notification.extra_information')" field="extra_information" sortable>
        <template #body="slotProps">
          {{ slotProps.data.extra_information ?? '' }}
        </template>
      </Column>
      <Column class="desktop-only" :header="t('notification.replacement')" field="replacement_torrent_id" sortable style="width: 9em">
        <template #body="slotProps">
          <RouterLink v-if="slotProps.data.replacement_torrent_id" :to="`/torrent/${slotProps.data.replacement_torrent_id}`">
            #{{ slotProps.data.replacement_torrent_id }}
          </RouterLink>
        </template>
      </Column>
      <Column class="desktop-only" :header="t('notification.deleted_at')" field="deleted_at" sortable style="width: 9em">
        <template #body="slotProps">
          <TimeAgo :date="slotProps.data.deleted_at" />
        </template>
      </Column>
    </DataTable>
  </div>
  <div v-else class="text-center">
    {{ t('notification.no_notification') }}
  </div>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { Button, Column, DataTable } from 'primevue'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useNotificationsStore } from '@/stores/notifications'
import { OrderByDirection, markTorrentDeletionNotificationsAsRead, type NotificationTorrentDeletion } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

const props = defineProps<{
  notifications: NotificationTorrentDeletion[]
}>()

const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(
  ['title_group_name', 'deletion_reason', 'extra_information', 'replacement_torrent_id', 'deleted_at'] as const,
  null,
  OrderByDirection.Asc,
  'notifications_',
)
const notificationsStore = useNotificationsStore()

const dismissed = ref<Set<number>>(new Set())
const selected = ref<NotificationTorrentDeletion[]>([])

const visibleNotifications = computed(() => props.notifications.filter((n) => !dismissed.value.has(n.torrent_id)))

const clearSelected = () => {
  const selectedItems = selected.value
  if (selectedItems.length === 0) return

  const torrentIds = selectedItems.map((n) => n.torrent_id)
  const unreadCount = selectedItems.filter((n) => !n.read_status).length

  markTorrentDeletionNotificationsAsRead({ torrent_ids: torrentIds }).then(() => {
    selectedItems.forEach((item) => {
      item.read_status = true
      dismissed.value.add(item.torrent_id)
    })
    notificationsStore.torrent_deletions = Math.max(0, notificationsStore.torrent_deletions - unreadCount)
    selected.value = []
  })
}
</script>
