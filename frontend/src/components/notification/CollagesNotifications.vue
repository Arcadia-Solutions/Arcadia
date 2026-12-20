<template>
  <DataTable :sortField :sortOrder @sort="onSort" v-if="notifications.length > 0" :value="notifications" size="small" tableStyle="table-layout: fixed">
    <Column :header="t('collage.collage')" field="collage_name" sortable>
      <template #body="slotProps">
        <div @click="markCollageAsRead(slotProps.data.collage_id)">
          <RouterLink :to="`/collage/${slotProps.data.collage_id}`">
            {{ slotProps.data.collage_name }}
          </RouterLink>
        </div>
        <div class="md:hidden muted">
          <RouterLink :to="`/title-group/${slotProps.data.title_group_id}`">{{ slotProps.data.title_group_name }}</RouterLink>
          · <TimeAgo :date="slotProps.data.created_at" />
        </div>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('title_group.title')" field="title_group_name" sortable>
      <template #body="slotProps">
        <RouterLink :to="`/title-group/${slotProps.data.title_group_id}`">
          {{ slotProps.data.title_group_name }}
        </RouterLink>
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
import { Column, DataTable } from 'primevue'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useNotificationsStore } from '@/stores/notifications'
import { OrderByDirection, type NotificationCollage } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
const props = defineProps<{
  notifications: NotificationCollage[]
}>()
const notificationsStore = useNotificationsStore()
// visiting a collage marks every notification of that collage as read on
// the backend, so the badge is decremented by all of them at once
const readCollageIds = ref(new Set<number>())
function markCollageAsRead(collageId: number) {
  if (readCollageIds.value.has(collageId)) return
  readCollageIds.value.add(collageId)
  notificationsStore.collages -= props.notifications.filter((n) => n.collage_id === collageId && !n.read_status).length
}
const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(['collage_name', 'title_group_name', 'created_at'] as const, null, OrderByDirection.Asc, 'notifications_')
</script>
