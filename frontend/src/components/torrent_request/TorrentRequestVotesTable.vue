<template>
  <DataTable :value="votes" size="small" :sortField :sortOrder @sort="onSort" tableStyle="table-layout: fixed">
    <Column :header="t('torrent_request.voter')" field="created_by.username" sortable>
      <template #body="slotProps">
        <UsernameEnriched :user="slotProps.data.created_by" />
        <div class="md:hidden muted">
          <template v-if="publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.Upload)">
            <i class="pi pi-upload" v-tooltip.top="t('user.upload')" /> {{ bytesToReadable(slotProps.data.bounty_upload) }}
          </template>
          <template v-if="publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.BonusPoints)">
            <i
              class="pi pi-wallet"
              :class="{ 'ml-1': publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.Upload) }"
              v-tooltip.top="publicArcadiaSettings.bonus_points_alias"
            />
            {{ formatBp(slotProps.data.bounty_bonus_points, publicArcadiaSettings.bonus_points_decimal_places) }}
          </template>
          · <TimeAgo :date="slotProps.data.created_at" />
        </div>
      </template>
    </Column>
    <Column
      class="desktop-only"
      v-if="publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.Upload)"
      :header="t('user.upload')"
      field="bounty_upload"
      sortable
      style="width: 8em"
    >
      <template #body="slotProps">
        {{ bytesToReadable(slotProps.data.bounty_upload) }}
      </template>
    </Column>
    <Column
      class="desktop-only"
      v-if="publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.BonusPoints)"
      :header="publicArcadiaSettings.bonus_points_alias"
      field="bounty_bonus_points"
      sortable
      style="width: 10em"
    >
      <template #body="slotProps">
        {{ formatBp(slotProps.data.bounty_bonus_points, publicArcadiaSettings.bonus_points_decimal_places) }}
      </template>
    </Column>
    <Column class="desktop-only" :header="t('torrent_request.voted_at')" field="created_at" sortable style="width: 8em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { Column, DataTable } from 'primevue'
import UsernameEnriched from '../user/UsernameEnriched.vue'
import { bytesToReadable, formatBp } from '@/services/helpers'
import { useI18n } from 'vue-i18n'
import { OrderByDirection, TorrentRequestVoteCurrency, type TorrentRequestVoteHierarchy } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'

const { t } = useI18n()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()
const { sortField, sortOrder, onSort } = useSortQuery(
  ['created_by.username', 'bounty_upload', 'bounty_bonus_points', 'created_at'] as const,
  null,
  OrderByDirection.Asc,
  'votes_',
)

defineProps<{
  votes: TorrentRequestVoteHierarchy[]
}>()
</script>
<style scoped></style>
