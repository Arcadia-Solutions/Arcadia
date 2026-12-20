<template>
  <Message severity="info" icon="pi pi-info-circle" :closable="false">
    {{ t('notification.announce_errors_info') }}
  </Message>
  <DataTable :sortField :sortOrder @sort="onSort" v-if="notifications.length > 0" :value="notifications" size="small" tableStyle="table-layout: fixed">
    <Column :header="t('title_group.title')" field="title_group_name" sortable>
      <template #body="slotProps">
        <RouterLink v-if="slotProps.data.title_group_id" :to="`/title-group/${slotProps.data.title_group_id}`">
          {{ slotProps.data.title_group_name }}
        </RouterLink>
        <template v-else-if="slotProps.data.title_group_name">{{ slotProps.data.title_group_name }}</template>
        <template v-else>{{ t('notification.unknown_torrent', [slotProps.data.info_hash]) }}</template>
        <div class="md:hidden muted">
          <div>{{ t(`notification.announce_error_${slotProps.data.error_code}`, [publicArcadiaSettings.bonus_points_alias]) }}</div>
          <i class="pi pi-replay" v-tooltip.top="t('notification.occurrences')" /> {{ slotProps.data.occurrences }} · {{ t('notification.last_seen_at') }}
          <TimeAgo :date="slotProps.data.last_seen_at" />
        </div>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('notification.announce_error')" field="error_code" sortable>
      <template #body="slotProps">
        {{ t(`notification.announce_error_${slotProps.data.error_code}`, [publicArcadiaSettings.bonus_points_alias]) }}
      </template>
    </Column>
    <Column class="desktop-only" :header="t('notification.occurrences')" sortable field="occurrences" style="width: 8em" />
    <Column class="desktop-only" :header="t('notification.first_seen_at')" field="first_seen_at" sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.first_seen_at" />
      </template>
    </Column>
    <Column class="desktop-only" :header="t('notification.last_seen_at')" field="last_seen_at" sortable style="width: 9em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.last_seen_at" />
      </template>
    </Column>
  </DataTable>
  <div v-else class="text-center">
    {{ t('notification.no_notification') }}
  </div>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { Column, DataTable, Message } from 'primevue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { OrderByDirection, type NotificationAnnounceError } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'

defineProps<{
  notifications: NotificationAnnounceError[]
}>()

const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(
  ['title_group_name', 'error_code', 'occurrences', 'first_seen_at', 'last_seen_at'] as const,
  null,
  OrderByDirection.Asc,
  'notifications_',
)
const publicArcadiaSettings = usePublicArcadiaSettingsStore()
</script>
