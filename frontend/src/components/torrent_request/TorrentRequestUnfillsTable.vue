<template>
  <ContentContainer :containerTitle="t('torrent_request.unfill', 2)">
    <DataTable :value="unfills" size="small" tableStyle="table-layout: fixed">
      <Column class="desktop-only" :header="t('torrent_request.unfilled_by')" style="width: 12em">
        <template #body="slotProps">
          <UsernameEnriched :user="slotProps.data.unfilled_by" />
        </template>
      </Column>
      <Column class="desktop-only" :header="t('torrent_request.unfilled_at')" style="width: 8em">
        <template #body="slotProps">
          <TimeAgo :date="slotProps.data.unfilled_at" />
        </template>
      </Column>
      <Column :header="t('general.reason')" field="reason">
        <template #body="slotProps">
          {{ slotProps.data.reason }}
          <div class="md:hidden muted">
            {{ t('torrent_request.unfilled_by') }} <UsernameEnriched :user="slotProps.data.unfilled_by" /> <TimeAgo :date="slotProps.data.unfilled_at" /> ·
            <RouterLink :to="`/torrent/${slotProps.data.filled_by_torrent_id}`">#{{ slotProps.data.filled_by_torrent_id }}</RouterLink>
            {{ t('torrent_request.filled_by') }} <UsernameEnriched :user="slotProps.data.filled_by_user" /> <TimeAgo :date="slotProps.data.filled_at" />
          </div>
        </template>
      </Column>
      <Column class="desktop-only" :header="t('torrent.torrent')" style="width: 7em">
        <template #body="slotProps">
          <RouterLink :to="`/torrent/${slotProps.data.filled_by_torrent_id}`">#{{ slotProps.data.filled_by_torrent_id }}</RouterLink>
        </template>
      </Column>
      <Column class="desktop-only" :header="t('torrent_request.filled_by')" style="width: 12em">
        <template #body="slotProps">
          <UsernameEnriched :user="slotProps.data.filled_by_user" />
        </template>
      </Column>
      <Column class="desktop-only" :header="t('torrent_request.filled_at')" style="width: 8em">
        <template #body="slotProps">
          <TimeAgo :date="slotProps.data.filled_at" />
        </template>
      </Column>
    </DataTable>
  </ContentContainer>
</template>

<script setup lang="ts">
import ContentContainer from '@/components/ContentContainer.vue'
import TimeAgo from '@/components/TimeAgo.vue'
import UsernameEnriched from '@/components/user/UsernameEnriched.vue'
import type { TorrentRequestUnfillHierarchy } from '@/services/api-schema'
import { Column, DataTable } from 'primevue'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()

defineProps<{
  unfills: TorrentRequestUnfillHierarchy[]
}>()
</script>
