<template>
  <ProgressSpinner v-if="loading" />
  <div v-else-if="peers.length === 0">{{ t('torrent.no_peers') }}</div>
  <DataTable
    v-else
    :value="peers"
    :sortField
    :sortOrder
    @sort="onSort"
    scrollable
    v-scroll-shadows
    class="nested-scroll-table"
    tableStyle="table-layout: fixed"
  >
    <Column field="user.username" sortable :header="t('user.user')" style="width: 12em">
      <template #body="slotProps">
        <UsernameEnriched :user="slotProps.data.user" />
      </template>
    </Column>
    <Column field="seeder" sortable :header="t('torrent.status')" style="width: 11em">
      <template #body="slotProps">
        {{ slotProps.data.seeder ? t('torrent.seeding') : t('torrent.leeching') }}
        <span v-if="slotProps.data.archivist">({{ t('archive.archivist') }})</span>
      </template>
    </Column>
    <Column field="uploaded" sortable :header="t('torrent.uploaded_session')" style="width: 8em">
      <template #body="slotProps">
        {{ bytesToReadable(slotProps.data.uploaded) }}
      </template>
    </Column>
    <Column field="downloaded" sortable :header="t('torrent.downloaded_session')" style="width: 9em">
      <template #body="slotProps">
        {{ bytesToReadable(slotProps.data.downloaded) }}
      </template>
    </Column>
    <Column field="agent" sortable :header="t('torrent.user_agent')" style="width: 14em"></Column>
    <Column field="ip" sortable :header="t('torrent.ip')" style="width: 16em">
      <template #body="slotProps">
        {{ slotProps.data.ip ?? '-' }}
      </template>
    </Column>
    <Column field="port" sortable :header="t('torrent.port')" style="width: 5em">
      <template #body="slotProps">
        {{ slotProps.data.port ?? '-' }}
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import DataTable from 'primevue/datatable'
import Column from 'primevue/column'
import ProgressSpinner from 'primevue/progressspinner'
import { bytesToReadable } from '@/services/helpers'
import { useI18n } from 'vue-i18n'
import { getTorrentPeers, OrderByDirection, type PublicPeer } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
import UsernameEnriched from '@/components/user/UsernameEnriched.vue'

const props = defineProps<{
  torrentId: number
}>()

const { t } = useI18n()
const loading = ref(true)
const peers = ref<PublicPeer[]>([])
// shared by the peer tables of every torrent of the page
const { sortField, sortOrder, onSort } = useSortQuery(
  ['user.username', 'seeder', 'uploaded', 'downloaded', 'agent', 'ip', 'port'] as const,
  null,
  OrderByDirection.Asc,
  'peers_',
)

onMounted(() => {
  getTorrentPeers(props.torrentId)
    .then((result) => {
      peers.value = result
    })
    .finally(() => {
      loading.value = false
    })
})
</script>

<style scoped>
/* keeps a column's text clear of the sort arrow of the column before it */
:deep(.p-datatable-column-header-content) {
  margin-left: 0.5rem;
}
</style>
