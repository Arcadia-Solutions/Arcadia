<template>
  <Message severity="info" size="small" style="margin-bottom: 15px">{{ t('subscription.page_description') }}</Message>
  <Tabs :value="currentTab" @update:value="tabChanged" scrollable>
    <TabList>
      <Tab value="forum_sub_category_threads">{{ t('subscription.forum_sub_category_threads') }}</Tab>
      <Tab value="forum_thread_posts">{{ t('subscription.forum_thread_posts') }}</Tab>
      <Tab value="title_group_comments">{{ t('subscription.title_group_comments') }}</Tab>
      <Tab value="title_group_torrents">{{ t('subscription.title_group_torrents') }}</Tab>
      <Tab value="artist_title_groups">{{ t('subscription.artist_title_groups') }}</Tab>
      <Tab value="collages">{{ t('subscription.collages') }}</Tab>
      <Tab value="torrent_request_comments">{{ t('subscription.torrent_request_comments') }}</Tab>
    </TabList>
    <TabPanels>
      <TabPanel value="forum_sub_category_threads" v-if="currentTab === 'forum_sub_category_threads'">
        <ForumSubCategoryThreadsSubscriptionTable />
      </TabPanel>
      <TabPanel value="forum_thread_posts" v-if="currentTab === 'forum_thread_posts'">
        <ForumThreadPostsSubscriptionTable />
      </TabPanel>
      <TabPanel value="title_group_comments" v-if="currentTab === 'title_group_comments'">
        <TitleGroupSubscriptionTable :fetchFunction="getTitleGroupCommentsSubscriptions" :unsubscribeFunction="removeTitleGroupCommentsSubscription" />
      </TabPanel>
      <TabPanel value="title_group_torrents" v-if="currentTab === 'title_group_torrents'">
        <TitleGroupSubscriptionTable :fetchFunction="getTitleGroupTorrentsSubscriptions" :unsubscribeFunction="removeTitleGroupTorrentsSubscription" />
      </TabPanel>
      <TabPanel value="artist_title_groups" v-if="currentTab === 'artist_title_groups'">
        <ArtistSubscriptionTable />
      </TabPanel>
      <TabPanel value="collages" v-if="currentTab === 'collages'">
        <CollageSubscriptionTable />
      </TabPanel>
      <TabPanel value="torrent_request_comments" v-if="currentTab === 'torrent_request_comments'">
        <TorrentRequestCommentsSubscriptionTable />
      </TabPanel>
    </TabPanels>
  </Tabs>
</template>

<script setup lang="ts">
import { Message, Tab, TabList, TabPanel, TabPanels, Tabs } from 'primevue'
import ForumSubCategoryThreadsSubscriptionTable from '@/components/subscription/ForumSubCategoryThreadsSubscriptionTable.vue'
import ForumThreadPostsSubscriptionTable from '@/components/subscription/ForumThreadPostsSubscriptionTable.vue'
import TitleGroupSubscriptionTable from '@/components/subscription/TitleGroupSubscriptionTable.vue'
import TorrentRequestCommentsSubscriptionTable from '@/components/subscription/TorrentRequestCommentsSubscriptionTable.vue'
import ArtistSubscriptionTable from '@/components/subscription/ArtistSubscriptionTable.vue'
import CollageSubscriptionTable from '@/components/subscription/CollageSubscriptionTable.vue'
import { useI18n } from 'vue-i18n'
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  getTitleGroupCommentsSubscriptions,
  getTitleGroupTorrentsSubscriptions,
  removeTitleGroupCommentsSubscription,
  removeTitleGroupTorrentsSubscription,
} from '@/services/api-schema'
import { routeValue } from '@/services/helpers'

const { t } = useI18n()
const router = useRouter()

const currentTab = ref('forum_sub_category_threads')

const tabChanged = (tab: string | number) => {
  router.push({ query: { tab } })
}

onMounted(() => {
  if (router.currentRoute.value.query.tab) {
    currentTab.value = routeValue(router.currentRoute.value.query.tab)
  }
})

watch(
  () => router.currentRoute.value.query.tab,
  (newTab) => {
    if (newTab) {
      currentTab.value = routeValue(newTab)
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
