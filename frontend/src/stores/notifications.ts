import type { NotificationCounts } from '@/services/api-schema'
import { defineStore } from 'pinia'

export const useNotificationsStore = defineStore('notifications', {
  state: (): NotificationCounts => ({
    announcements: 0,
    conversations: 0,
    forum_sub_category_threads: 0,
    forum_thread_posts: 0,
    title_group_comments: 0,
    title_group_torrents: 0,
    reseed_requests: 0,
    artist_title_groups: 0,
    torrent_request_comments: 0,
    staff_pm_messages: 0,
    torrent_deletions: 0,
    collages: 0,
    announce_errors: 0,
    mentions: 0,
    hit_and_runs: 0,
  }),
})
