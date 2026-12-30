<template>
  <Tabs class="top-tabs" :value="currentTab" @update:value="router.push({ query: { ...route.query, tab: $event } })">
    <TabList>
      <Tab v-for="tab in topTabs" :key="tab" :value="tab">{{ t(`top.${tab}.tab`) }}</Tab>
    </TabList>
    <TabPanels>
      <template v-for="tab in topTabs" :key="tab">
        <TabPanel v-if="tab === currentTab" :value="tab">
          <div class="flex flex-column gap-3">
            <slot :tab :topComponent="topComponents[tab]"></slot>
          </div>
        </TabPanel>
      </template>
    </TabPanels>
  </Tabs>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { Tab, TabList, TabPanel, TabPanels, Tabs } from 'primevue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import TopArtists from './TopArtists.vue'
import TopTitleGroups from './TopTitleGroups.vue'

const topTabs = ['titles', 'artists'] as const
const topComponents = { titles: TopTitleGroups, artists: TopArtists }

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const currentTab = computed(() => topTabs.find((tab) => tab === route.query.tab) ?? 'titles')
</script>

<style scoped>
/* lets the hover card of the covers go past the edges of the tabs, which then round their own corners */
.top-tabs.p-tabs {
  overflow: visible;
}
.top-tabs :deep(.p-tablist-tab-list) {
  border-radius: 7px 7px 0 0;
}
.top-tabs > :deep(.p-tabpanels) {
  border-radius: 0 0 7px 7px;
}
</style>
