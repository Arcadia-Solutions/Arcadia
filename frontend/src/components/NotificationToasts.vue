<template>
  <Toast position="bottom-right" group="bottom-right">
    <template #message="slotProps">
      <div class="p-toast-detail notification">
        {{ slotProps.message.detail }}
        <div class="actions">
          <RouterLink :to="viewRoutes[slotProps.message.summary!]"><i v-tooltip.top="t('general.view')" class="pi pi-eye" /></RouterLink>
          <i v-tooltip.top="t('notification.hide_until_page_reload')" class="pi pi-times cursor-pointer" @click="dismiss(slotProps.message)" />
        </div>
      </div>
    </template>
  </Toast>
</template>

<script setup lang="ts">
import { removeToastGroup, showToast } from '@/main'
import { useNotificationsStore } from '@/stores/notifications'
import { useUserStore } from '@/stores/user'
import { Toast, useToast } from 'primevue'
import type { ToastMessageOptions } from 'primevue/toast'
import { computed, nextTick, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'

const notificationsStore = useNotificationsStore()
const userStore = useUserStore()
const { t } = useI18n()
const toast = useToast()
// categories (toast summaries) hidden until the page is reloaded, the counts keep being polled
const dismissedCategories = new Set<string>()

const dismiss = (message: ToastMessageOptions) => {
  dismissedCategories.add(message.summary!)
  toast.remove(message)
}

const show = (category: string, detail: string, severity: string = 'info') => {
  if (!dismissedCategories.has(category)) showToast(category, detail, severity, undefined, false, 'bottom-right')
}

const viewRoutes = computed<Record<string, string>>(() => ({
  announcement: '/forum/sub-category/1',
  conversation: '/conversations',
  forum_sub_category_thread: '/notifications?tab=forum_sub_category_threads',
  forum_thread_post: '/notifications?tab=forum_thread_posts',
  title_group_comment: '/notifications?tab=title_group_comments',
  title_group_torrent: '/notifications?tab=title_group_torrents',
  reseed_request: '/notifications?tab=reseed_requests',
  artist_title_group: '/notifications?tab=artist_title_groups',
  collage: '/notifications?tab=collages',
  torrent_request_comment: '/notifications?tab=torrent_request_comments',
  staff_pm: userStore.permissions.includes('read_staff_pm') ? '/staff-dashboard?tab=staffPms' : '/staff-pms',
  torrent_deletion: '/notifications?tab=torrent_deletions',
  announce_error: '/notifications?tab=announce_errors',
  mention: '/notifications?tab=mentions',
  hit_and_run: '/notifications?tab=hit_and_runs',
}))

watch(
  [
    () => notificationsStore.announcements,
    () => notificationsStore.conversations,
    () => notificationsStore.forum_sub_category_threads,
    () => notificationsStore.forum_thread_posts,
    () => notificationsStore.title_group_comments,
    () => notificationsStore.title_group_torrents,
    () => notificationsStore.reseed_requests,
    () => notificationsStore.artist_title_groups,
    () => notificationsStore.collages,
    () => notificationsStore.torrent_request_comments,
    () => notificationsStore.staff_pm_messages,
    () => notificationsStore.torrent_deletions,
    () => notificationsStore.announce_errors,
    () => notificationsStore.mentions,
    () => notificationsStore.hit_and_runs,
  ],
  ([
    newAnnouncements,
    newConversations,
    newForumSubCategoryThreads,
    newForumThreadPosts,
    newTitleGroupComments,
    newTitleGroupTorrents,
    newReseedRequests,
    newArtistTitleGroups,
    newCollages,
    newTorrentRequestComments,
    newStaffPms,
    newTorrentDeletions,
    newAnnounceErrors,
    newMentions,
    newHitAndRuns,
  ]) => {
    removeToastGroup('bottom-right')
    nextTick().then(() => {
      if (newAnnouncements > 0) {
        show('announcement', t('user.announcements', [newAnnouncements]))
      }

      if (newConversations > 0) {
        show('conversation', t('user.conversations', [newConversations]))
      }

      if (newForumSubCategoryThreads > 0) {
        show('forum_sub_category_thread', t('user.forum_sub_category_threads', [newForumSubCategoryThreads]))
      }

      if (newForumThreadPosts > 0) {
        show('forum_thread_post', t('user.forum_thread_posts', [newForumThreadPosts]))
      }

      if (newTitleGroupComments > 0) {
        show('title_group_comment', t('user.title_group_comments', [newTitleGroupComments]))
      }

      if (newTitleGroupTorrents > 0) {
        show('title_group_torrent', t('user.title_group_torrents', [newTitleGroupTorrents]))
      }

      if (newReseedRequests > 0) {
        show('reseed_request', t('user.reseed_requests', [newReseedRequests]))
      }

      if (newArtistTitleGroups > 0) {
        show('artist_title_group', t('user.artist_title_groups', [newArtistTitleGroups]))
      }

      if (newCollages > 0) {
        show('collage', t('user.collages', [newCollages]))
      }

      if (newTorrentRequestComments > 0) {
        show('torrent_request_comment', t('user.torrent_request_comments', [newTorrentRequestComments]))
      }

      if (newStaffPms > 0) {
        show('staff_pm', t('user.staff_pm_messages', [newStaffPms]))
      }

      if (newTorrentDeletions > 0) {
        show('torrent_deletion', t('user.torrent_deletions', [newTorrentDeletions]))
      }

      if (newMentions > 0) {
        show('mention', t('user.mentions', [newMentions], newMentions))
      }

      if (newHitAndRuns > 0) {
        show('hit_and_run', t('user.hit_and_runs', [newHitAndRuns], newHitAndRuns), 'warn')
      }

      if (newAnnounceErrors > 0) {
        show('announce_error', t('user.announce_errors', [newAnnounceErrors], newAnnounceErrors), 'warn')
      }
    })
  },
  { immediate: true },
)
</script>
<style scoped>
.notification {
  flex: 1;
  margin-bottom: -0.25rem;
  text-align: center;
}
.actions {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 1rem;
  margin-top: 0.25rem;
  color: var(--color-secondary);
}
</style>
