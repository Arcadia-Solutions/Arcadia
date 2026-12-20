<template>
  <div class="title">{{ t('conversation.conversation', 2) }}</div>
  <ContentContainer class="search-form">
    <div class="search-term">
      <InputText
        v-model="searchForm.search_term"
        size="small"
        :placeholder="searchForm.search_titles_only ? t('conversation.search_subjects') : t('conversation.search_subjects_and_messages')"
        @keyup.enter="updateUrl"
      />
      <div class="search-titles-only">
        <Checkbox v-model="searchForm.search_titles_only" :binary="true" inputId="search-titles-only" />
        <label for="search-titles-only">{{ t('conversation.search_titles_only') }}</label>
      </div>
    </div>
    <UserSearchBar
      v-model="filterUsername"
      :placeholder="t('conversation.with_user')"
      :clearInputOnSelect="false"
      :clickableUserLink="false"
      :initialValue="filterUsername"
      @userSelected="onUserSelected"
    />
    <Button :label="t('general.search')" icon="pi pi-search" size="small" @click="updateUrl" />
  </ContentContainer>
  <PaginatedResults
    v-if="loading || searchResults.length > 0"
    :totalItems="totalResults"
    :pageSize="searchForm.page_size"
    :initialPage="searchForm.page"
    :totalPages="totalPages"
    @changePage="onChangePage"
  >
    <div class="card">
      <DataTable
        :value="loading ? [] : searchResults"
        size="small"
        :rowClass="(conversation) => (isConversationRead(conversation) ? '' : 'bg-unread')"
        :sortField="searchForm.order_by_column"
        :sortOrder="searchForm.order_by_direction === OrderByDirection.Asc ? 1 : -1"
        @sort="onSort"
        removableSort
        tableStyle="table-layout: fixed"
      >
        <template #empty>
          <SkeletonList v-if="loading" :count="searchForm.page_size" height="1.5rem" class="gap-2" />
        </template>
        <Column :header="t('conversation.subject')" sortable :sortField="ConversationSearchOrderByColumn.Subject">
          <template #body="slotProps">
            <RouterLink
              :to="`/conversation/${slotProps.data.conversation_id}`"
              @click="isConversationRead(slotProps.data) ? null : (notificationsStore.conversations -= 1)"
            >
              {{ slotProps.data.subject }}
            </RouterLink>
            <div class="md:hidden muted">
              <UsernameEnriched
                :user="{
                  id: slotProps.data.correspondent_id,
                  username: slotProps.data.correspondent_username,
                  warned: slotProps.data.correspondent_warned,
                  banned: slotProps.data.correspondent_banned,
                }"
              />
              ·
              <span class="white-space-nowrap"
                ><TimeAgo :date="slotProps.data.last_message_created_at" /> {{ t('general.by') }}
                <UsernameEnriched
                  :user="{
                    id: slotProps.data.last_message_created_by_id,
                    username: slotProps.data.last_message_created_by_username,
                    warned: false,
                    banned: false,
                  }"
              /></span>
            </div>
          </template>
        </Column>
        <Column
          class="desktop-only"
          :header="t('conversation.last_message')"
          sortable
          :sortField="ConversationSearchOrderByColumn.LastMessage"
          style="width: 19em"
        >
          <template #body="slotProps">
            <TimeAgo :date="slotProps.data.last_message_created_at" />
            {{ t('general.by') }}
            <UsernameEnriched
              :user="{ id: slotProps.data.last_message_created_by_id, username: slotProps.data.last_message_created_by_username, warned: false, banned: false }"
            />
          </template>
        </Column>
        <Column class="desktop-only" :header="t('general.started')" sortable :sortField="ConversationSearchOrderByColumn.CreatedAt" style="width: 8em">
          <template #body="slotProps">
            <TimeAgo :date="slotProps.data.conversation_created_at" />
          </template>
        </Column>
        <Column class="desktop-only" :header="t('conversation.correspondent')" style="width: 12em">
          <template #body="slotProps">
            <UsernameEnriched
              :user="{
                id: slotProps.data.correspondent_id,
                username: slotProps.data.correspondent_username,
                warned: slotProps.data.correspondent_warned,
                banned: slotProps.data.correspondent_banned,
              }"
            />
          </template>
        </Column>
      </DataTable>
    </div>
  </PaginatedResults>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import DataTable from 'primevue/datatable'
import Column from 'primevue/column'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useUserStore } from '@/stores/user'
import { useNotificationsStore } from '@/stores/notifications'
import { ConversationSearchOrderByColumn, OrderByDirection, type PaginatedResultsConversationSearchResultResultsInner } from '@/services/api-schema'
import UsernameEnriched from '@/components/user/UsernameEnriched.vue'
import UserSearchBar from '@/components/user/UserSearchBar.vue'
import ContentContainer from '@/components/ContentContainer.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import { Button, Checkbox, InputText } from 'primevue'
import { useConversationSearch } from '@/composables/useConversationSearch'

const { t } = useI18n()
const notificationsStore = useNotificationsStore()

const { searchForm, filterUsername, searchResults, totalResults, loading, totalPages, updateUrl, onChangePage, onSort, onUserSelected } =
  useConversationSearch()

const isConversationRead = (c: PaginatedResultsConversationSearchResultResultsInner) => {
  const userId = useUserStore().id
  return (
    c.last_message_created_by_id === userId ||
    (userId === c.receiver_id
      ? c.receiver_last_seen_at != null && new Date(c.receiver_last_seen_at).getTime() > new Date(c.last_message_created_at).getTime()
      : new Date(c.sender_last_seen_at).getTime() > new Date(c.last_message_created_at).getTime())
  )
}
</script>

<style scoped>
.title {
  margin-bottom: 0.5rem;
}
.search-form {
  margin-bottom: 1rem;
}
.search-form :deep(.content-body) {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 0.5rem;
}
.search-term input {
  width: 300px;
  max-width: 100%;
}
.search-titles-only {
  display: flex;
  align-items: center;
  gap: 0.25rem;
  margin-top: 0.25rem;
}
</style>
