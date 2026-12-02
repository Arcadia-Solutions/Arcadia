<template>
  <Tabs :value="currentTab" size="small" scrollable @update:value="tabChanged">
    <TabList>
      <Tab v-for="tab in tabs" :key="tab" :value="tab">
        {{ t(`notification.${tab}`) }}
        <Badge v-if="unreadCounts[tab] > 0" :value="unreadCounts[tab]" severity="danger" class="ml-2" />
      </Tab>
    </TabList>
    <TabPanels v-if="isPageReady">
      <TabPanel value="mentions"> <MentionsNotifications :notifications="notifications.mentions" /> </TabPanel>
      <TabPanel value="forum_sub_category_threads">
        <ForumSubCategoryThreadsNotifications :notifications="notifications.forum_sub_category_threads" />
      </TabPanel>
      <TabPanel value="forum_thread_posts"> <ForumThreadPostsNotifications :notifications="notifications.forum_thread_posts" /> </TabPanel>
      <TabPanel value="title_group_comments"> <TitleGroupCommentsNotifications :notifications="notifications.title_group_comments" /> </TabPanel>
      <TabPanel value="title_group_torrents"> <TitleGroupTorrentsNotifications :notifications="notifications.title_group_torrents" /> </TabPanel>
      <TabPanel value="reseed_requests"> <ReseedRequestsNotifications :notifications="notifications.reseed_requests" /> </TabPanel>
      <TabPanel value="artist_title_groups"> <ArtistTitleGroupsNotifications :notifications="notifications.artist_title_groups" /> </TabPanel>
      <TabPanel value="collages"> <CollagesNotifications :notifications="notifications.collages" /> </TabPanel>
      <TabPanel value="torrent_request_comments"> <TorrentRequestCommentsNotifications :notifications="notifications.torrent_request_comments" /> </TabPanel>
      <TabPanel value="torrent_deletions"> <TorrentDeletionsNotifications :notifications="notifications.torrent_deletions" /> </TabPanel>
      <TabPanel value="announce_errors"> <AnnounceErrorsNotifications :notifications="notifications.announce_errors" /> </TabPanel>
    </TabPanels>
    <TabPanels v-else>
      <SkeletonList :count="10" height="1.5rem" class="gap-2" />
    </TabPanels>
  </Tabs>
</template>

<script setup lang="ts">
import { Badge, Tab, TabList, TabPanel, TabPanels, Tabs } from 'primevue'
import MentionsNotifications from '@/components/notification/MentionsNotifications.vue'
import ForumSubCategoryThreadsNotifications from '@/components/notification/ForumSubCategoryThreadsNotifications.vue'
import ForumThreadPostsNotifications from '@/components/notification/ForumThreadPostsNotifications.vue'
import TitleGroupCommentsNotifications from '@/components/notification/TitleGroupCommentsNotifications.vue'
import TitleGroupTorrentsNotifications from '@/components/notification/TitleGroupTorrentsNotifications.vue'
import ReseedRequestsNotifications from '@/components/notification/ReseedRequestsNotifications.vue'
import ArtistTitleGroupsNotifications from '@/components/notification/ArtistTitleGroupsNotifications.vue'
import CollagesNotifications from '@/components/notification/CollagesNotifications.vue'
import TorrentRequestCommentsNotifications from '@/components/notification/TorrentRequestCommentsNotifications.vue'
import TorrentDeletionsNotifications from '@/components/notification/TorrentDeletionsNotifications.vue'
import AnnounceErrorsNotifications from '@/components/notification/AnnounceErrorsNotifications.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import { useI18n } from 'vue-i18n'
import { onMounted, computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { getNotifications, type Notifications } from '@/services/api-schema'

const { t } = useI18n()
const router = useRouter()

const tabs = [
  'mentions',
  'forum_sub_category_threads',
  'forum_thread_posts',
  'title_group_comments',
  'title_group_torrents',
  'reseed_requests',
  'artist_title_groups',
  'collages',
  'torrent_request_comments',
  'torrent_deletions',
  'announce_errors',
] as const
const isPageReady = ref(false)
const currentTab = ref<(typeof tabs)[number]>('mentions')
const isTab = (value: unknown): value is (typeof tabs)[number] => tabs.some((tab) => tab === value)

const tabChanged = (tab: string | number) => {
  router.push({ query: { tab } })
}

const notifications = ref<Notifications>({
  forum_sub_category_threads: [],
  forum_thread_posts: [],
  title_group_comments: [],
  title_group_torrents: [],
  reseed_requests: [],
  artist_title_groups: [],
  torrent_request_comments: [],
  staff_pm_messages: [],
  torrent_deletions: [],
  collages: [],
  announce_errors: [],
  mentions: [],
})

const unreadCounts = computed(() => ({
  mentions: notifications.value.mentions.filter((n) => !n.read_status).length,
  forum_sub_category_threads: notifications.value.forum_sub_category_threads.filter((n) => !n.read_status).length,
  forum_thread_posts: notifications.value.forum_thread_posts.filter((n) => !n.read_status).length,
  title_group_comments: notifications.value.title_group_comments.filter((n) => !n.read_status).length,
  title_group_torrents: notifications.value.title_group_torrents.filter((n) => !n.read_status).length,
  reseed_requests: notifications.value.reseed_requests.filter((n) => !n.read_status).length,
  artist_title_groups: notifications.value.artist_title_groups.filter((n) => !n.read_status).length,
  collages: notifications.value.collages.filter((n) => !n.read_status).length,
  torrent_request_comments: notifications.value.torrent_request_comments.filter((n) => !n.read_status).length,
  torrent_deletions: notifications.value.torrent_deletions.filter((n) => !n.read_status).length,
  // announce errors have no read status, they are removed once resolved
  announce_errors: notifications.value.announce_errors.length,
}))

onMounted(() => {
  const tab = router.currentRoute.value.query.tab
  if (isTab(tab)) {
    currentTab.value = tab
  }

  getNotifications(false).then((data) => {
    notifications.value = data
    isPageReady.value = true
  })
})

watch(
  () => router.currentRoute.value.query.tab,
  (newTab) => {
    if (isTab(newTab)) {
      currentTab.value = newTab
    }
  },
)
</script>

<style scoped>
:deep(.p-tablist-tab-list) {
  min-width: max-content;
  justify-content: center;
}
</style>
