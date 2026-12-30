<template>
  <div class="flex" style="justify-content: center">
    <ContentContainer class="send-invite text-center">
      <div class="mb-3">{{ t('invitation.available_invitations') }}: {{ formatNumber(userStore.invitations) }}</div>
      <Button :label="t('user.send_invitation')" :disabled="userStore.invitations === 0" size="small" @click="showDialog = true" />
    </ContentContainer>
  </div>
  <ContentContainer class="search-form">
    <div class="text-filters">
      <FloatLabel>
        <InputText v-model="searchForm.receiver_username" size="small" class="username-input" />
        <label>{{ t('invitation.receiver_username') }}</label>
      </FloatLabel>
      <FloatLabel v-if="canViewForeignInvitations">
        <InputText v-model="searchForm.inviter_notes" size="small" class="notes-input" />
        <label>{{ t('invitation.notes') }}</label>
      </FloatLabel>
    </div>
    <div v-if="canViewForeignInvitations" class="show-foreign-invites">
      <Checkbox v-model="searchForm.show_foreign_invitations" inputId="show_foreign_invitations" size="small" binary />
      <label for="show_foreign_invitations">{{ t('invitation.show_foreign_invites') }}</label>
    </div>
    <div class="text-center">
      <Button :label="t('general.search')" size="small" :loading="loading" @click="search" />
    </div>
  </ContentContainer>
  <PaginatedResults
    v-if="loading || searchResults.length > 0"
    :totalItems="totalResults"
    :pageSize="searchForm.page_size"
    :initialPage="searchForm.page"
    :totalPages="totalPages"
    @changePage="onPageChange"
  >
    <DataTable
      :value="loading ? [] : searchResults"
      size="small"
      :sortField="searchForm.order_by_column"
      :sortOrder="sortOrder"
      lazy
      @sort="onSort"
      tableStyle="table-layout: fixed"
    >
      <template #empty>
        <!-- a row is as tall as the receiver avatar -->
        <SkeletonList v-if="loading" :count="searchForm.page_size" height="3.4rem" class="gap-2" />
      </template>
      <Column field="receiver_email" :header="t('user.email')" sortable>
        <template #body="slotProps">
          {{ slotProps.data.receiver_email }}
          <div class="md:hidden muted">
            <template v-if="slotProps.data.receiver"><UsernameEnriched :user="slotProps.data.receiver" /> · </template>
            {{ t('invitation.sent_at') }} <TimeAgo :date="slotProps.data.created_at" />
            <template v-if="!slotProps.data.receiver"> · {{ t('invitation.expires_at') }} <TimeAgo :date="slotProps.data.expires_at" /></template>
            <template v-if="foreignInvitesColumnVisible && slotProps.data.sender">
              · {{ t('invitation.invited_by') }} <UsernameEnriched :user="slotProps.data.sender" />
            </template>
            <div v-if="slotProps.data.inviter_notes">{{ slotProps.data.inviter_notes }}</div>
          </div>
        </template>
      </Column>
      <Column class="desktop-only" field="receiver_username" :header="t('user.user')" sortable>
        <template #body="slotProps">
          <div v-if="slotProps.data.receiver" class="flex align-items-center gap-2">
            <LoadingImage noPreview :imageLink="slotProps.data.receiver.avatar" :fallback="defaultUserAvatar" class="avatar" />
            <UsernameEnriched :user="slotProps.data.receiver" displayAllInfo />
          </div>
        </template>
      </Column>
      <Column class="desktop-only" v-if="foreignInvitesColumnVisible" field="inviter_username" :header="t('invitation.invited_by')" sortable>
        <template #body="slotProps">
          <UsernameEnriched v-if="slotProps.data.sender" :user="slotProps.data.sender" />
        </template>
      </Column>
      <Column class="desktop-only" field="inviter_notes" :header="t('invitation.inviter_notes')" sortable style="width: 25em !important">
        <template #body="slotProps">{{ slotProps.data.inviter_notes }}</template>
      </Column>
      <Column class="desktop-only" field="created_at" :header="t('invitation.sent_at')" sortable>
        <template #body="slotProps"><TimeAgo :date="slotProps.data.created_at" /></template>
      </Column>
      <Column class="desktop-only" field="expires_at" :header="t('invitation.expires_at')" sortable>
        <template #body="slotProps">
          <span v-if="!slotProps.data.receiver"><TimeAgo :date="slotProps.data.expires_at" /></span>
        </template>
      </Column>
    </DataTable>
  </PaginatedResults>
  <Dialog v-model:visible="showDialog" :header="t('user.send_invitation')" modal>
    <SendInvitationDialog receiver-email="" @invitation-sent="onInvitationSent" />
  </Dialog>
</template>

<script setup lang="ts">
import defaultUserAvatar from '@/assets/default_user_avatar'
import LoadingImage from '@/components/LoadingImage.vue'
import TimeAgo from '@/components/TimeAgo.vue'
import { onMounted, ref, computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter, useRoute } from 'vue-router'
import { Button, Checkbox, FloatLabel, InputText, DataTable, Column, Dialog } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import UsernameEnriched from '@/components/user/UsernameEnriched.vue'
import SendInvitationDialog from '@/components/user/SendInvitationDialog.vue'
import {
  searchSentInvitations,
  type PaginatedResultsInvitationHierarchyResultsInner,
  InvitationSearchOrderByColumn,
  OrderByDirection,
} from '@/services/api-schema'
import { formatNumber } from '@/services/helpers'
import { useUserStore } from '@/stores/user'
import type { DataTableSortEvent } from 'primevue/datatable'

const { t } = useI18n()
const router = useRouter()
const route = useRoute()
const userStore = useUserStore()

interface SearchForm {
  receiver_username: string
  inviter_notes: string
  order_by_column: InvitationSearchOrderByColumn
  order_by_direction: OrderByDirection
  page: number
  page_size: number
  show_foreign_invitations: boolean
}

const searchForm = ref<SearchForm>({
  receiver_username: '',
  inviter_notes: '',
  order_by_column: InvitationSearchOrderByColumn.CreatedAt,
  order_by_direction: OrderByDirection.Desc,
  page: 1,
  page_size: 25,
  show_foreign_invitations: false,
})

const searchResults = ref<PaginatedResultsInvitationHierarchyResultsInner[]>([])
const totalResults = ref(0)
const loading = ref(false)
const showDialog = ref(false)
const totalPages = computed(() => Math.ceil(totalResults.value / searchForm.value.page_size))

const orderByColumnValues: string[] = Object.values(InvitationSearchOrderByColumn)
const isOrderByColumn = (value: unknown): value is InvitationSearchOrderByColumn => typeof value === 'string' && orderByColumnValues.includes(value)

const orderByDirectionValues: string[] = Object.values(OrderByDirection)
const isOrderByDirection = (value: unknown): value is OrderByDirection => typeof value === 'string' && orderByDirectionValues.includes(value)

const sortOrder = computed(() => (searchForm.value.order_by_direction === OrderByDirection.Asc ? 1 : -1))

const canViewForeignInvitations = computed(() => userStore.permissions.includes('view_foreign_invitations'))
const foreignInvitesColumnVisible = computed(() => canViewForeignInvitations.value && route.query.show_foreign_invitations === 'true')

const onSort = (event: DataTableSortEvent) => {
  if (typeof event.sortField === 'string' && isOrderByColumn(event.sortField)) {
    searchForm.value.order_by_column = event.sortField
    searchForm.value.order_by_direction = event.sortOrder === 1 ? OrderByDirection.Asc : OrderByDirection.Desc
    updateUrl()
  }
}

const onPageChange = (pagination: { page: number }) => {
  searchForm.value.page = pagination.page
  updateUrl()
}

const search = () => {
  searchForm.value.page = 1
  updateUrl()
}

const updateUrl = () => {
  router.push({
    query: {
      receiver_username: searchForm.value.receiver_username || undefined,
      inviter_notes: searchForm.value.inviter_notes || undefined,
      order_by_column: searchForm.value.order_by_column,
      order_by_direction: searchForm.value.order_by_direction,
      page: searchForm.value.page.toString(),
      show_foreign_invitations: String(searchForm.value.show_foreign_invitations),
    },
  })
}

const fetchSearchResults = () => {
  const orderByColumn = route.query.order_by_column
  const orderByDirection = route.query.order_by_direction

  searchForm.value.page = route.query.page ? parseInt(route.query.page.toString()) : 1
  searchForm.value.receiver_username = route.query.receiver_username?.toString() ?? ''
  searchForm.value.inviter_notes = canViewForeignInvitations.value ? (route.query.inviter_notes?.toString() ?? '') : ''
  searchForm.value.order_by_column = isOrderByColumn(orderByColumn) ? orderByColumn : InvitationSearchOrderByColumn.CreatedAt
  searchForm.value.order_by_direction = isOrderByDirection(orderByDirection) ? orderByDirection : OrderByDirection.Desc
  searchForm.value.show_foreign_invitations = canViewForeignInvitations.value && route.query.show_foreign_invitations === 'true'

  loading.value = true
  searchSentInvitations({
    receiver_username: searchForm.value.receiver_username || undefined,
    inviter_notes: searchForm.value.inviter_notes,
    order_by_column: searchForm.value.order_by_column,
    order_by_direction: searchForm.value.order_by_direction,
    page: searchForm.value.page,
    page_size: searchForm.value.page_size,
    show_foreign_invitations: searchForm.value.show_foreign_invitations,
  })
    .then((response) => {
      searchResults.value = response.results
      totalResults.value = response.total_items
    })
    .finally(() => {
      loading.value = false
    })
}

const onInvitationSent = () => {
  userStore.invitations--
  fetchSearchResults()
}

onMounted(() => fetchSearchResults())

watch(
  () => route.query,
  () => fetchSearchResults(),
  { deep: true },
)
</script>

<style scoped>
.send-invite {
  margin-bottom: 1rem;
  width: 20em;
  max-width: 100%;
}
.search-form {
  margin-bottom: 1rem;
  display: flex;
  gap: 1rem;
  flex-wrap: wrap;
  align-items: center;
}
.text-filters {
  display: flex;
  gap: 1rem;
  max-width: 100%;
}
.username-input {
  width: 15em;
  max-width: 100%;
}
.notes-input {
  width: 30em;
  max-width: 100%;
}
.show-foreign-invites {
  display: flex;
  align-items: center;
  gap: 0.25rem;
}
.avatar {
  width: 50px;
  aspect-ratio: 1;
}
:deep(td) {
  word-wrap: break-word;
  overflow-wrap: break-word;
}
</style>
