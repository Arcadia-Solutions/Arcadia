<template>
  <div id="staff-dashboard">
    <Tabs :value="currentTab" scrollable @update:value="tabChanged">
      <TabList>
        <Tab v-for="tab in tabs" :key="tab.value" :value="tab.value">{{ tab.labelPlural ? t(tab.labelKey, 2) : t(tab.labelKey) }}</Tab>
      </TabList>
      <!-- tabs are loaded only if they are focused -->
      <TabPanels>
        <template v-for="tab in tabs" :key="tab.value">
          <TabPanel v-if="currentTab === tab.value" :value="tab.value">
            <component :is="tab.component" v-bind="tab.props" />
          </TabPanel>
        </template>
      </TabPanels>
    </Tabs>
  </div>
</template>

<script setup lang="ts">
import Tabs from 'primevue/tabs'
import TabList from 'primevue/tablist'
import Tab from 'primevue/tab'
import TabPanels from 'primevue/tabpanels'
import TabPanel from 'primevue/tabpanel'
import { useI18n } from 'vue-i18n'
import { useUserStore } from '@/stores/user'
import { useRouter } from 'vue-router'
import { computed, onMounted, ref, watch } from 'vue'
import { routeValue } from '@/services/helpers'
import { visibleStaffDashboardTabs } from '@/services/staffDashboard'

const { t } = useI18n()
const userStore = useUserStore()
const router = useRouter()

const currentTab = ref('')

const tabs = computed(() => visibleStaffDashboardTabs(userStore.permissions))

const tabChanged = (tab: string | number) => {
  router.push({ query: { tab } })
}

onMounted(() => {
  if (router.currentRoute.value.query.tab) {
    currentTab.value = routeValue(router.currentRoute.value.query.tab)
  } else {
    currentTab.value = tabs.value[0]?.value ?? ''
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
#staff-dashboard {
  /* The tabs themselves have transparent backgrounds and take their colour
     from the tablist. When scrollable, the tablist box stays at the viewport
     width while the tabs overflow past it, so the scrolled-off edges have no
     background and the page shows through. Force the tablist to span all of
     its tabs so it stays opaque end to end. Centering still applies when the
     tabs fit; once they overflow there is no free space, so they pack and the
     viewport scrolls. */
  :deep(.p-tablist-tab-list) {
    min-width: max-content;
    justify-content: center;
  }
}
</style>
