<template>
  <ContentContainer class="search-form">
    <div class="filters-row">
      <FloatLabel>
        <InputText v-model="searchForm.username" size="small" />
        <label>{{ t('user.username') }}</label>
      </FloatLabel>
      <FloatLabel>
        <DatePicker v-model="searchForm.registered_after" size="small" dateFormat="yy-mm-dd" showButtonBar />
        <label>{{ t('user.registered_after') }}</label>
      </FloatLabel>
      <FloatLabel>
        <DatePicker v-model="searchForm.registered_before" size="small" dateFormat="yy-mm-dd" showButtonBar />
        <label>{{ t('user.registered_before') }}</label>
      </FloatLabel>
      <template v-if="canFilterByPermissions">
        <FloatLabel>
          <MultiSelect
            v-model="searchForm.permissions"
            :options="permissionOptions"
            optionLabel="label"
            optionValue="value"
            size="small"
            display="chip"
            filter
            :maxSelectedLabels="5"
            input-id="permissionsMultiSelect"
            style="min-width: 20em"
          />
          <label for="permissionsMultiSelect">{{ t('user.permissions') }}</label>
        </FloatLabel>
        <FloatLabel>
          <Select
            v-model="searchForm.permissions_match"
            :options="[
              { label: t('user.permissions_match_any'), value: UserPermissionMatchMode.Any },
              { label: t('user.permissions_match_all'), value: UserPermissionMatchMode.All },
            ]"
            optionLabel="label"
            optionValue="value"
            size="small"
            input-id="permissionsMatchSelect"
            style="min-width: 20em"
          />
          <label for="permissionsMatchSelect">{{ t('user.permissions_match') }}</label>
        </FloatLabel>
      </template>
    </div>
    <div class="flex align-items-center gap-2 mt-3">
      <Checkbox v-model="searchForm.hide_banned" binary size="small" inputId="hide-banned" />
      <label for="hide-banned">{{ t('user.hide_banned') }}</label>
    </div>
    <div class="actions">
      <Button :label="t('general.search')" size="small" :loading="loading" @click="search" />
      <div
        v-if="userStore.permissions.includes('send_mass_pm')"
        v-tooltip.top="{ disabled: isSearchUpToDate, value: t('user.mass_action_search_first') }"
        class="flex flex-wrap justify-content-center gap-2"
      >
        <Button
          :label="t('user.mass_pm')"
          size="small"
          severity="secondary"
          icon="pi pi-send"
          :disabled="massActionsDisabled"
          @click="router.push(massPmLink)"
        />
        <Button
          :label="t('user.gift.send_mass_gift')"
          size="small"
          severity="secondary"
          icon="pi pi-gift"
          :disabled="massActionsDisabled"
          @click="massGiftDialogVisible = true"
        />
      </div>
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
      :sortField="searchForm.order_by"
      :sortOrder="sortOrder"
      lazy
      @sort="onSort"
      tableStyle="table-layout: fixed"
    >
      <template #empty>
        <!-- a row is as tall as the user avatar -->
        <SkeletonList v-if="loading" :count="searchForm.page_size" height="3.4rem" class="gap-2" />
      </template>
      <Column style="width: 4em">
        <template #body="slotProps">
          <LoadingImage noPreview :imageLink="slotProps.data.avatar" :fallback="defaultUserAvatar" class="avatar" />
        </template>
      </Column>
      <Column field="username" :header="t('user.username')" sortable>
        <template #body="slotProps">
          <UsernameEnriched :user="slotProps.data" />
          <div class="md:hidden muted">
            {{ slotProps.data.class_name }}
            <template v-if="shouldStatBeDisplayed('last_seen') && slotProps.data.last_seen">
              ·
              <span class="white-space-nowrap"
                ><i class="pi pi-clock" v-tooltip.top="userStatLabel('last_seen')" /> <TimeAgo :date="slotProps.data.last_seen"
              /></span>
            </template>
            <template
              v-for="stat in [
                { key: 'uploaded', icon: 'pi-upload', value: slotProps.data.uploaded != null ? bytesToReadable(slotProps.data.uploaded) : null },
                { key: 'downloaded', icon: 'pi-download', value: slotProps.data.downloaded != null ? bytesToReadable(slotProps.data.downloaded) : null },
                { key: 'torrents', icon: 'pi-file-arrow-up', value: slotProps.data.torrents },
                { key: 'seeding', icon: 'pi-arrow-up', value: slotProps.data.seeding },
                { key: 'forum_posts', icon: 'pi-comments', value: slotProps.data.forum_posts },
                {
                  key: 'bonus_points',
                  icon: 'pi-wallet',
                  value: slotProps.data.bonus_points != null ? formatBp(slotProps.data.bonus_points, publicArcadiaSettings.bonus_points_decimal_places) : null,
                },
              ] as const"
              :key="stat.key"
            >
              <span v-if="shouldStatBeDisplayed(stat.key) && stat.value != null">
                · <span class="white-space-nowrap"><i :class="`pi ${stat.icon}`" v-tooltip.top="userStatLabel(stat.key)" /> {{ stat.value }}</span>
              </span>
            </template>
          </div>
        </template>
      </Column>
      <Column class="desktop-only" field="class_name" sortField="class" :header="t('user.class')" sortable style="width: 7em" />
      <Column
        class="desktop-only"
        v-if="shouldStatBeDisplayed('joined_at')"
        field="created_at"
        :header="userStatLabel('joined_at')"
        sortable
        style="width: 6.5em"
      >
        <template #body="slotProps"><TimeAgo v-if="slotProps.data.created_at" :date="slotProps.data.created_at" /></template>
      </Column>
      <Column
        class="desktop-only"
        v-if="shouldStatBeDisplayed('last_seen')"
        field="last_seen"
        :header="userStatLabel('last_seen')"
        sortable
        style="width: 6.5em"
      >
        <template #body="slotProps"><TimeAgo v-if="slotProps.data.last_seen" :date="slotProps.data.last_seen" /></template>
      </Column>
      <Column class="desktop-only" v-if="shouldStatBeDisplayed('uploaded')" field="uploaded" :header="userStatLabel('uploaded')" sortable style="width: 7em">
        <template #body="slotProps">{{ slotProps.data.uploaded != null ? bytesToReadable(slotProps.data.uploaded) : '' }}</template>
      </Column>
      <Column
        class="desktop-only"
        v-if="shouldStatBeDisplayed('downloaded')"
        field="downloaded"
        :header="userStatLabel('downloaded')"
        sortable
        style="width: 7em"
      >
        <template #body="slotProps">{{ slotProps.data.downloaded != null ? bytesToReadable(slotProps.data.downloaded) : '' }}</template>
      </Column>
      <Column class="desktop-only" v-if="shouldStatBeDisplayed('torrents')" field="torrents" :header="userStatLabel('torrents')" sortable style="width: 6em" />
      <Column
        class="desktop-only"
        v-if="shouldStatBeDisplayed('title_groups')"
        field="title_groups"
        :header="userStatLabel('title_groups')"
        sortable
        style="width: 6em"
      />
      <Column
        class="desktop-only"
        v-if="shouldStatBeDisplayed('title_group_comments')"
        field="title_group_comments"
        :header="userStatLabel('title_group_comments')"
        sortable
        style="width: 6em"
      />
      <Column class="desktop-only" field="title_group_tags_applied" :header="t('user.title_group_tags_applied')" sortable style="width: 6em" />
      <Column
        class="desktop-only"
        v-if="shouldStatBeDisplayed('forum_posts')"
        field="forum_posts"
        :header="userStatLabel('forum_posts')"
        sortable
        style="width: 6em"
      />
      <Column
        class="desktop-only"
        v-if="shouldStatBeDisplayed('forum_threads')"
        field="forum_threads"
        :header="userStatLabel('forum_threads')"
        sortable
        style="width: 6em"
      />
      <Column class="desktop-only" v-if="shouldStatBeDisplayed('seeding')" field="seeding" :header="userStatLabel('seeding')" sortable style="width: 6em" />
      <Column
        class="desktop-only"
        v-if="shouldStatBeDisplayed('bonus_points')"
        field="bonus_points"
        :header="userStatLabel('bonus_points')"
        sortable
        style="width: 7em"
      >
        <template #body="slotProps">{{
          slotProps.data.bonus_points != null ? formatBp(slotProps.data.bonus_points, publicArcadiaSettings.bonus_points_decimal_places) : ''
        }}</template>
      </Column>
    </DataTable>
  </PaginatedResults>
  <Dialog closeOnEscape modal :header="t('user.gift.send_mass_gift')" v-model:visible="massGiftDialogVisible">
    <SendGiftDialog v-if="massGiftDialogVisible" :receiver="{ filter: searchFilter, amount: totalResults }" @sent="massGiftDialogVisible = false" />
  </Dialog>
</template>

<script setup lang="ts">
import defaultUserAvatar from '@/assets/default_user_avatar'
import LoadingImage from '@/components/LoadingImage.vue'
import TimeAgo from '@/components/TimeAgo.vue'
import { onMounted, ref, computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter, useRoute } from 'vue-router'
import { Button, Checkbox, FloatLabel, InputText, DataTable, Column, DatePicker, Dialog, MultiSelect, Select } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import SendGiftDialog from '@/components/user/SendGiftDialog.vue'
import UsernameEnriched from '@/components/user/UsernameEnriched.vue'
import {
  searchUsers,
  type UserSearchResult,
  UserSearchOrderBy,
  OrderByDirection,
  UserPermission,
  UserPermissionMatchMode,
  type DisplayableUserStats,
} from '@/services/api-schema'
import { bytesToReadable, formatBp } from '@/services/helpers'
import { useUserStatLabel } from '@/composables/useUserStatLabel'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { useUserStore } from '@/stores/user'
import type { DataTableSortEvent } from 'primevue/datatable'
import type { RouteLocationRaw } from 'vue-router'

const { t } = useI18n()
const router = useRouter()
const route = useRoute()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()
const userStore = useUserStore()

const userStatLabel = useUserStatLabel()

const shouldStatBeDisplayed = (stat: DisplayableUserStats) => publicArcadiaSettings.displayable_user_stats.includes(stat)

const permissionOptions = computed(() =>
  Object.values(UserPermission).map((permission) => ({
    value: permission,
    label: t(`user_permissions.${permission}`),
  })),
)

interface SearchForm {
  username: string
  registered_after: Date | null
  registered_before: Date | null
  permissions: UserPermission[]
  permissions_match: UserPermissionMatchMode
  hide_banned: boolean
  order_by: UserSearchOrderBy
  order_by_direction: OrderByDirection
  page: number
  page_size: number
}

const canFilterByPermissions = computed(() => userStore.permissions.includes('set_and_view_user_permissions'))

const searchForm = ref<SearchForm>({
  username: '',
  registered_after: null,
  registered_before: null,
  permissions: [],
  permissions_match: UserPermissionMatchMode.Any,
  hide_banned: false,
  order_by: UserSearchOrderBy.CreatedAt,
  order_by_direction: OrderByDirection.Asc,
  page: 1,
  page_size: 25,
})

const searchResults = ref<UserSearchResult[]>([])
const totalResults = ref(0)
const loading = ref(false)
const massGiftDialogVisible = ref(false)
const totalPages = computed(() => Math.ceil(totalResults.value / searchForm.value.page_size))

const searchFilter = computed(() => ({
  username: searchForm.value.username || undefined,
  registered_after: searchForm.value.registered_after?.toISOString() ?? undefined,
  registered_before: searchForm.value.registered_before?.toISOString() ?? undefined,
  permissions: searchForm.value.permissions.length > 0 ? searchForm.value.permissions : undefined,
  permissions_match: searchForm.value.permissions.length > 0 ? searchForm.value.permissions_match : undefined,
  hide_banned: searchForm.value.hide_banned,
}))

// The total of the results only applies to the filter they were searched with, not to the fields edited since.
const searchedFilter = ref('')
const isSearchUpToDate = computed(() => searchedFilter.value === JSON.stringify(searchFilter.value))
const massActionsDisabled = computed(() => !isSearchUpToDate.value || totalResults.value === 0)

const searchFilterRouteQuery = computed(() => ({
  ...searchFilter.value,
  hide_banned: searchFilter.value.hide_banned ? 'true' : undefined,
}))

// Reuses the "new conversation" page in mass mode, passing the current filter along.
const massPmLink = computed<RouteLocationRaw>(() => ({
  path: '/conversation/new',
  query: {
    mass: 'true',
    ...searchFilterRouteQuery.value,
  },
}))

const userSearchOrderByValues: string[] = Object.values(UserSearchOrderBy)
const isUserSearchOrderBy = (value: unknown): value is UserSearchOrderBy => typeof value === 'string' && userSearchOrderByValues.includes(value)

const orderByDirectionValues: string[] = Object.values(OrderByDirection)
const isOrderByDirection = (value: unknown): value is OrderByDirection => typeof value === 'string' && orderByDirectionValues.includes(value)

const userPermissionValues: string[] = Object.values(UserPermission)
const isUserPermission = (value: unknown): value is UserPermission => typeof value === 'string' && userPermissionValues.includes(value)

const userPermissionMatchModeValues: string[] = Object.values(UserPermissionMatchMode)
const isUserPermissionMatchMode = (value: unknown): value is UserPermissionMatchMode =>
  typeof value === 'string' && userPermissionMatchModeValues.includes(value)

// Vue router exposes a repeated query parameter as a string or as an array, depending on its count.
const readPermissionsFromRoute = (): UserPermission[] => {
  const value = route.query.permissions
  return (Array.isArray(value) ? value : [value]).filter(isUserPermission)
}

const sortOrder = computed(() => (searchForm.value.order_by_direction === OrderByDirection.Asc ? 1 : -1))

const onSort = (event: DataTableSortEvent) => {
  if (typeof event.sortField === 'string' && isUserSearchOrderBy(event.sortField)) {
    searchForm.value.order_by = event.sortField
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
      ...searchFilterRouteQuery.value,
      order_by: searchForm.value.order_by,
      order_by_direction: searchForm.value.order_by_direction,
      page: searchForm.value.page.toString(),
    },
  })
}

const fetchSearchResults = () => {
  const orderBy = route.query.order_by
  const orderByDirection = route.query.order_by_direction
  const registeredAfter = route.query.registered_after
  const registeredBefore = route.query.registered_before
  const permissionsMatch = route.query.permissions_match

  searchForm.value.page = route.query.page ? parseInt(route.query.page.toString()) : 1
  searchForm.value.username = route.query.username?.toString() ?? ''
  searchForm.value.registered_after = registeredAfter ? new Date(registeredAfter.toString()) : null
  searchForm.value.registered_before = registeredBefore ? new Date(registeredBefore.toString()) : null
  // Permissions may only be searched on by staff, so a hand-crafted URL cannot grant access to them.
  searchForm.value.permissions = canFilterByPermissions.value ? readPermissionsFromRoute() : []
  searchForm.value.permissions_match = isUserPermissionMatchMode(permissionsMatch) ? permissionsMatch : UserPermissionMatchMode.Any
  searchForm.value.hide_banned = route.query.hide_banned === 'true'
  searchForm.value.order_by = isUserSearchOrderBy(orderBy) ? orderBy : UserSearchOrderBy.CreatedAt
  searchForm.value.order_by_direction = isOrderByDirection(orderByDirection) ? orderByDirection : OrderByDirection.Desc

  const requestedFilter = JSON.stringify(searchFilter.value)

  loading.value = true
  searchUsers({
    ...searchFilter.value,
    order_by: searchForm.value.order_by,
    order_by_direction: searchForm.value.order_by_direction,
    page: searchForm.value.page,
    page_size: searchForm.value.page_size,
  })
    .then((response) => {
      searchResults.value = response.results
      totalResults.value = response.total_items
      searchedFilter.value = requestedFilter
    })
    .finally(() => {
      loading.value = false
    })
}

onMounted(() => fetchSearchResults())

watch(
  () => route.query,
  () => fetchSearchResults(),
  { deep: true },
)
</script>

<style scoped>
.search-form {
  margin-bottom: 1rem;
  display: flex;
  gap: 1rem;
  flex-wrap: wrap;
  align-items: center;
}
.filters-row {
  display: flex;
  gap: 1rem;
  align-items: center;
  flex-wrap: wrap;
}
.actions {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.5rem;
  margin-top: 0.5rem;
}
.avatar {
  width: 50px;
  aspect-ratio: 1;
}
</style>
