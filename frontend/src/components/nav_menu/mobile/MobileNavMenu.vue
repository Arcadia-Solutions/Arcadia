<template>
  <Drawer v-if="drawerMounted" v-model:visible="visible" :header="config.site_name" position="right">
    <PanelMenu
      :model="[
        { label: 'Home', icon: 'pi pi-home', url: '/' },
        { label: 'Upload', icon: 'pi pi-upload', url: '/upload' },
        { label: 'Toggle dark mode', icon: 'pi pi-moon', command: toggleDarkMode },
        {
          label: 'Profile',
          items: [
            { label: 'View profile', icon: 'pi pi-user', url: `/user/${user.id}` },
            { label: t('conversation.conversation', 2), icon: 'pi pi-envelope', url: '/conversations' },
            { label: t('general.bookmarks'), icon: 'pi pi-bookmark', url: `/torrents?user_id_bookmarks=${user.id}` },
            { label: t('archive.archive'), icon: 'pi pi-box', url: '/archive' },
            { label: t('user.logout'), icon: 'pi pi-sign-out', command: handleLogout },
          ],
        },
      ]"
    />
    <Divider />
    <PanelMenu
      :model="[
        { label: 'Torrents', url: '/torrents' },
        { label: 'Artists', url: '/artists' },
        ...(user.permissions.includes('search_users') ? [{ label: 'Users', url: '/users' }] : []),
        { label: 'Collages', url: '/collages' },
        { label: 'Requests', url: '/torrent-requests' },
        { label: 'Forum', url: '/forum' },
        { label: 'Rules', url: '/wiki/article/1' },
        { label: 'Wiki', url: '/wiki/article/2' },
        ...(visibleStaffDashboardTabs(user.permissions).length > 0 ? [{ label: 'Staff Dashboard', url: '/staff-dashboard' }] : []),
      ]"
    >
      <template #item="{ item }">
        <RouterLink :to="item.url ?? ''">
          <i :class="item.icon"></i>
          <span>{{ item.label }}</span>
        </RouterLink>
      </template>
    </PanelMenu>
  </Drawer>
  <Button id="mobileMenuTrigger" icon="pi pi-bars" severity="contrast" size="small" @click="onOpenMenu" />
</template>

<script setup lang="ts">
import { Button, Divider } from 'primevue'
import router from '@/router'
import { setLoggedInCookie } from '@/services/helpers'
import { defineAsyncComponent, ref } from 'vue'
import { useUserStore } from '@/stores/user'
import { logout } from '@/services/api-schema'
import { useI18n } from 'vue-i18n'
import { config } from '@/config'
import { visibleStaffDashboardTabs } from '@/services/staffDashboard'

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

const onOpenMenu = () => {
  pendingRetries.splice(0).forEach((retry) => retry())
  drawerMounted.value = true
  visible.value = true
}

const handleLogout = () => {
  logout()
    .catch(() => {
      // Ignore errors (token may already be expired)
    })
    .then(() => {
      localStorage.removeItem('arcadia_token')
      localStorage.removeItem('arcadia_refreshToken')
      localStorage.removeItem('arcadia_user')
      return setLoggedInCookie(false)
    })
    .then(() => {
      user.removeUser()
      router.push('/login')
    })
}

const toggleDarkMode = () => {
  document.documentElement.classList.toggle('dark-theme')
}
</script>
