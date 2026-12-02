<template>
  <DataTable v-if="notifications.length > 0" :value="notifications" size="small" tableStyle="table-layout: fixed">
    <Column :header="t('title_group.title')">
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
    <Column :header="t('notification.notified_at')" style="width: 9em">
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
import type { NotificationTitleGroupComment } from '@/services/api-schema'

defineProps<{
  notifications: NotificationTitleGroupComment[]
}>()

const notificationsStore = useNotificationsStore()
const { t } = useI18n()
</script>
