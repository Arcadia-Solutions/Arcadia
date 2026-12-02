<template>
  <DataTable :sortField :sortOrder @sort="onSort" v-if="notifications.length > 0" :value="notifications" size="small" tableStyle="table-layout: fixed">
    <Column :header="t('title_group.title')" field="title_group_name" sortable>
      <template #body="slotProps">
        <div @click="slotProps.data.read_status ? null : (notificationsStore.title_group_comments -= 1)">
          <RouterLink :to="`/title-group/${slotProps.data.title_group_id}`">
            {{ slotProps.data.title_group_name }}
          </RouterLink>
          <RouterLink
            :to="
              slotProps.data.title_group_rating_id
                ? `/title-group/${slotProps.data.title_group_id}#rating-${slotProps.data.title_group_rating_id}`
                : `/title-group/${slotProps.data.title_group_id}?post_id=${slotProps.data.title_group_comment_id}#post-${slotProps.data.title_group_comment_id}`
            "
          >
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
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useNotificationsStore } from '@/stores/notifications'
import { OrderByDirection, type NotificationTitleGroupComment } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

defineProps<{
  notifications: NotificationTitleGroupComment[]
}>()

const notificationsStore = useNotificationsStore()
const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(['title_group_name', 'created_at'] as const, null, OrderByDirection.Asc, 'notifications_')
</script>
