<template>
  <DataTable :value="clients" tableStyle="table-layout: fixed">
    <Column field="first_seen_at" header="First seen" style="width: 8em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.first_seen_at" />
      </template>
    </Column>
    <Column field="last_seen_at" header="Last seen" style="width: 8em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.last_seen_at" />
      </template>
    </Column>
    <Column field="ip" header="IP"></Column>
    <Column field="port" header="Port" style="width: 5em"></Column>
    <Column field="agent" header="User Agent"></Column>
    <Column field="real_downloaded" :header="t('user.real_downloaded')" style="width: 9em">
      <template #body="slotProps">
        {{ bytesToReadable(slotProps.data.real_downloaded) }}
      </template>
    </Column>
    <Column field="real_uploaded" :header="t('user.real_uploaded')" style="width: 9em">
      <template #body="slotProps">
        {{ bytesToReadable(slotProps.data.real_uploaded) }}
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import DataTable from 'primevue/datatable'
import Column from 'primevue/column'
import { bytesToReadable } from '@/services/helpers'
import { useI18n } from 'vue-i18n'
import type { TorrentClient } from '@/services/api-schema'

const { t } = useI18n()

defineProps<{
  clients: TorrentClient[]
}>()
</script>

<style></style>
