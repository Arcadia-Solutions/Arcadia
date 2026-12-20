<template>
  <Drawer v-if="drawerMounted" v-model:visible="visible" :header="config.site_name" position="right">
    <SearchBars class="drawer-search-bars" />
    <template v-for="(model, i) in [accountItems, mainNavItems(user.permissions)]" :key="i">
      <Divider />
      <PanelMenu :model>
        <template #item="{ item, hasSubmenu }">
          <component :is="item.route ? RouterLink : 'a'" :to="item.route" class="no-color flex align-items-center gap-2 px-3 py-2 cursor-pointer">
            <i :class="item.icon" />
            <span>{{ item.label }}</span>
            <i v-if="hasSubmenu" class="pi pi-angle-down ml-auto" />
          </component>
        </template>
      </PanelMenu>
    </template>
  </Drawer>
  <Button class="md:hidden" icon="pi pi-bars" severity="contrast" size="small" @click="onOpenMenu" />
</template>

<script setup lang="ts">
import { Button, Divider } from 'primevue'
import { computed, defineAsyncComponent, ref, watch } from 'vue'
import { useUserStore } from '@/stores/user'
import { useTitleGroupStore } from '@/stores/titleGroup'
import { useI18n } from 'vue-i18n'
import { config } from '@/config'
import { logOut, mainNavItems, profileNavItems } from '../navItems'
import SearchBars from '@/components/SearchBars.vue'
import { RouterLink, useRoute } from 'vue-router'

// The Drawer (and the PanelMenus inside it) is only needed once the user opens the mobile menu,
// so keep it out of the entry bundle and mount it on first use.
// A failed chunk load is parked until the next tap on the menu button, which retries it.
const pendingRetries: (() => void)[] = []
const Drawer = defineAsyncComponent({ loader: () => import('primevue/drawer'), onError: (_err, retry) => pendingRetries.push(retry) })
const PanelMenu = defineAsyncComponent({ loader: () => import('primevue/panelmenu'), onError: (_err, retry) => pendingRetries.push(retry) })

const { t } = useI18n()
const user = useUserStore()
const visible = ref(false)
const drawerMounted = ref(false)
const route = useRoute()

// the drawer covers the page it links to, so it closes once a link or a search navigates
watch(
  () => route.fullPath,
  () => (visible.value = false),
)

const onOpenMenu = () => {
  pendingRetries.splice(0).forEach((retry) => retry())
  drawerMounted.value = true
  visible.value = true
}

const toggleDarkMode = () => {
  document.documentElement.classList.toggle('dark-theme')
}

const accountItems = computed(() => [
  { label: t('nav.home'), icon: 'pi pi-home', route: '/' },
  // the title group store is filled on the title group page, it is emptied so the upload form doesn't autofill it
  ...(user.permissions.includes('upload_torrent')
    ? [{ label: t('nav.upload'), icon: 'pi pi-upload', route: '/upload', command: () => useTitleGroupStore().$reset() }]
    : []),
  { label: t('nav.toggle_dark_mode'), icon: 'pi pi-moon', command: toggleDarkMode },
  {
    label: t('nav.profile'),
    icon: 'pi pi-user',
    items: [
      { label: t('nav.view_profile'), icon: 'pi pi-user', route: `/user/${user.id}` },
      ...profileNavItems(user.id),
      { label: t('user.logout'), icon: 'pi pi-sign-out', command: logOut },
    ],
  },
])
</script>

<style scoped>
.drawer-search-bars {
  flex-direction: column;
}
.drawer-search-bars :deep(input) {
  width: 100%;
}
</style>
