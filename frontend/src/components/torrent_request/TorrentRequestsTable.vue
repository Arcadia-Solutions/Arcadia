<template>
  <DataTable :value="skeletonCount ? [] : torrentRequests" size="small" :sortField :sortOrder lazy @sort="onSort" tableStyle="table-layout: fixed">
    <template #empty>
      <!-- a row holds the title group and the request details -->
      <SkeletonList v-if="skeletonCount" :count="skeletonCount" height="2.9rem" class="gap-2" />
    </template>
    <Column :header="t('torrent_request.request')">
      <template #body="slotProps">
        <template v-if="displayTitleGroup">
          <RouterLink class="request-link" :to="`/torrent-request/${getTorrentRequest(slotProps.data).torrent_request.id}`">
            <TitleGroupSlimHeader
              :titleGroup="slotProps.data.title_group"
              :series="slotProps.data.series"
              :affiliatedArtists="slotProps.data.affiliated_artists"
            />
          </RouterLink>
          <TorrentRequestSlug class="light-slug" :torrentRequest="getTorrentRequest(slotProps.data).torrent_request" />
        </template>
        <template v-else>
          <RouterLink class="request-link" :to="`/torrent-request/${getTorrentRequest(slotProps.data).torrent_request.id}`">
            <TorrentRequestSlug :torrentRequest="getTorrentRequest(slotProps.data).torrent_request" />
          </RouterLink>
        </template>
        <div class="md:hidden muted">
          <template v-if="publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.Upload)">
            <i class="pi pi-upload" v-tooltip.top="t('user.upload')" /> {{ bytesToReadable(getTorrentRequest(slotProps.data).bounty.upload) }}
          </template>
          <template v-if="publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.BonusPoints)">
            <i
              class="pi pi-wallet"
              :class="{ 'ml-1': publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.Upload) }"
              v-tooltip.top="publicArcadiaSettings.bonus_points_alias"
            />
            {{ formatBp(getTorrentRequest(slotProps.data).bounty.bonus_points, publicArcadiaSettings.bonus_points_decimal_places) }}
          </template>
          <i
            class="pi pi-users"
            :class="{ 'ml-1': publicArcadiaSettings.torrent_request_vote_currencies.length > 0 }"
            v-tooltip.top="t('torrent_request.voter', 2)"
          />
          {{ formatNumber(getTorrentRequest(slotProps.data).user_votes_amount) }} ·
          <span class="white-space-nowrap"
            ><TimeAgo :date="getTorrentRequest(slotProps.data).torrent_request.created_at" /> {{ t('general.by') }}
            <UsernameEnriched :user="getTorrentRequest(slotProps.data).created_by"
          /></span>
          <template v-if="displayFilled && getTorrentRequest(slotProps.data).torrent_request.filled_at">
            · <i class="pi pi-check" v-tooltip.top="t('torrent_request.filled_at')" />
            <span class="white-space-nowrap">
              <TimeAgo :date="getTorrentRequest(slotProps.data).torrent_request.filled_at!" />
              <template v-if="getTorrentRequest(slotProps.data).filled_by">
                {{ t('general.by') }} <UsernameEnriched :user="getTorrentRequest(slotProps.data).filled_by" />
              </template>
            </span>
          </template>
        </div>
      </template>
    </Column>
    <Column
      class="desktop-only"
      v-if="publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.Upload)"
      field="upload"
      :header="t('user.upload')"
      :sortable="sortable"
      style="width: 8em"
    >
      <template #body="slotProps">{{ bytesToReadable(getTorrentRequest(slotProps.data).bounty.upload) }}</template>
    </Column>
    <Column
      class="desktop-only"
      v-if="publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.BonusPoints)"
      field="bonus_points"
      :header="publicArcadiaSettings.bonus_points_alias"
      :sortable="sortable"
      style="width: 8em"
    >
      <template #body="slotProps">{{
        formatBp(getTorrentRequest(slotProps.data).bounty.bonus_points, publicArcadiaSettings.bonus_points_decimal_places)
      }}</template>
    </Column>
    <Column class="desktop-only" field="voters" :header="t('torrent_request.voter', 2)" :sortable="sortable" style="width: 6em">
      <template #body="slotProps">{{ formatNumber(getTorrentRequest(slotProps.data).user_votes_amount) }}</template>
    </Column>
    <Column class="desktop-only" field="created_at" :header="t('general.created_at')" :sortable="sortable" style="width: 9em">
      <template #body="slotProps"><TimeAgo :date="getTorrentRequest(slotProps.data).torrent_request.created_at" /></template>
    </Column>
    <Column class="desktop-only" field="requested_by" :header="t('torrent_request.requested_by')" :sortable="sortable" style="width: 11em">
      <template #body="slotProps">
        <UsernameEnriched :user="getTorrentRequest(slotProps.data).created_by" />
      </template>
    </Column>
    <Column class="desktop-only" v-if="displayFilled" field="filled_at" :header="t('torrent_request.filled_at')" :sortable="sortable" style="width: 8em">
      <template #body="slotProps">
        <TimeAgo v-if="getTorrentRequest(slotProps.data).torrent_request.filled_at" :date="getTorrentRequest(slotProps.data).torrent_request.filled_at!" />
      </template>
    </Column>
    <Column class="desktop-only" v-if="displayFilled" field="filled_by" :header="t('torrent_request.filled_by')" :sortable="sortable" style="width: 11em">
      <template #body="slotProps">
        <UsernameEnriched v-if="getTorrentRequest(slotProps.data).filled_by" :user="getTorrentRequest(slotProps.data).filled_by" />
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { Column, DataTable } from 'primevue'
import TorrentRequestSlug from './TorrentRequestSlug.vue'
import TitleGroupSlimHeader from '../title_group/TitleGroupSlimHeader.vue'
import UsernameEnriched from '../user/UsernameEnriched.vue'
import SkeletonList from '../SkeletonList.vue'
import { RouterLink } from 'vue-router'
import { bytesToReadable, formatBp, formatNumber } from '@/services/helpers'
import { useI18n } from 'vue-i18n'
import type { TorrentRequestHierarchyLite, TorrentRequestWithTitleGroupLite, TorrentRequestSearchOrderBy } from '@/services/api-schema'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { TorrentRequestVoteCurrency } from '@/services/api-schema'
import type { DataTableSortEvent } from 'primevue/datatable'

defineProps<{
  torrentRequests: TorrentRequestHierarchyLite[] | TorrentRequestWithTitleGroupLite[]
  displayTitleGroup?: boolean
  displayFilled?: boolean
  sortable?: boolean
  sortField?: TorrentRequestSearchOrderBy
  sortOrder?: number
  /** Shows this many placeholder rows instead of the results while they load */
  skeletonCount?: number
}>()

// this component accepts 2 types. one of which contains title group information, and the other does not.
const getTorrentRequest = (row: TorrentRequestHierarchyLite | TorrentRequestWithTitleGroupLite): TorrentRequestHierarchyLite => {
  if ('title_group' in row) {
    return row.torrent_request
  }
  return row
}

const emit = defineEmits<{
  sort: [event: DataTableSortEvent]
}>()

const onSort = (event: DataTableSortEvent) => {
  emit('sort', event)
}

const { t } = useI18n()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()
</script>
<style scoped>
.request-link :deep(a) {
  pointer-events: none;
}

.light-slug :deep(span) {
  font-weight: 300;
}
</style>
