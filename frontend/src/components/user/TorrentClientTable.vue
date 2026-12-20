<template>
  <DataTable :value="clients" :sortField :sortOrder @sort="onSort" tableStyle="table-layout: fixed">
    <Column class="desktop-only" field="first_seen_at" sortable header="First seen" style="width: 8em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.first_seen_at" />
      </template>
    </Column>
    <Column class="desktop-only" field="last_seen_at" sortable header="Last seen" style="width: 8em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.last_seen_at" />
      </template>
    </Column>
    <Column field="ip" sortable header="IP">
      <template #body="slotProps">
        {{ slotProps.data.ip }}<span class="md:hidden">:{{ slotProps.data.port }}</span>
        <div class="md:hidden muted">
          <div>{{ slotProps.data.agent }}</div>
          <i class="pi pi-clock" v-tooltip.top="'Last seen'" /> <TimeAgo :date="slotProps.data.last_seen_at" /> ·
          <i class="pi pi-upload" v-tooltip.top="t('user.real_uploaded')" /> {{ bytesToReadable(slotProps.data.real_uploaded) }}
          <i class="pi pi-download ml-1" v-tooltip.top="t('user.real_downloaded')" /> {{ bytesToReadable(slotProps.data.real_downloaded) }}
        </div>
      </template>
    </Column>
    <Column class="desktop-only" field="port" sortable header="Port" style="width: 5em"></Column>
    <Column class="desktop-only" field="agent" sortable header="User Agent"></Column>
    <Column class="desktop-only" field="real_downloaded" sortable :header="t('user.real_downloaded')" style="width: 9em">
      <template #body="slotProps">
        {{ bytesToReadable(slotProps.data.real_downloaded) }}
      </template>
    </Column>
    <Column class="desktop-only" field="real_uploaded" sortable :header="t('user.real_uploaded')" style="width: 9em">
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
import { OrderByDirection, type TorrentClient } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'

const { t } = useI18n()
const { sortField, sortOrder, onSort } = useSortQuery(
  ['first_seen_at', 'last_seen_at', 'ip', 'port', 'agent', 'real_downloaded', 'real_uploaded'] as const,
  null,
  OrderByDirection.Asc,
  'clients_',
)

defineProps<{
  clients: TorrentClient[]
}>()
</script>

<style></style>
