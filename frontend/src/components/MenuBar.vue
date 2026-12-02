<template>
  <div class="menu-bar">
    <RouterLink v-for="item in menuItems" :key="item.label" class="item" :to="item.route">
      <Button :label="item.label" :icon="item.icon" size="small" />
    </RouterLink>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { Button } from 'primevue'
import { onMounted } from 'vue'
import { useUserStore } from '@/stores/user'
import type { UserPermission } from '@/services/api-schema'

const userStore = useUserStore()

const menuItems = ref([
  { label: 'Torrents', icon: 'pi pi-list', route: '/torrents' },
  { label: 'Artists', icon: 'pi pi-users', route: '/artists' },
  { label: 'Series', icon: 'pi pi-th-large', route: '/series' },
  { label: 'Collages', icon: 'pi pi-images', route: '/collages' },
  { label: 'Requests', icon: 'pi pi-shopping-cart', route: '/torrent-requests' },
  { label: 'Forum', icon: 'pi pi-comments', route: '/forum' },
  // { label: 'IRC', route: '' },
  // { label: 'Top', route: '' },
  { label: 'Rules', icon: 'pi pi-book', route: '/wiki/article/1' },
  { label: 'Wiki', icon: 'pi pi-info-circle', route: '/wiki/article/2' },
  { label: 'Tags', icon: 'pi pi-tags', route: '/title-group-tags' },
])

onMounted(() => {
  if (userStore.permissions.includes('search_users')) {
    menuItems.value.splice(6, 0, { label: 'Users', icon: 'pi pi-id-card', route: '/users' })
  }
  // if the user can do one of those actions, they can access the staff dashboard
  const permissionsToSeeStaffDashboard: UserPermission[] = [
    'create_css_sheet',
    'edit_css_sheet',
    'get_user_application',
    'read_staff_pm',
    'create_donation',
    'search_donation',
    'search_unauthorized_access',
    'manage_advent_calendars',
  ]
  if (permissionsToSeeStaffDashboard.some((x: UserPermission) => userStore.permissions.includes(x))) {
    menuItems.value.push({ label: 'Staff Dashboard', icon: 'pi pi-shield', route: '/staff-dashboard' })
  }
})
</script>

<style scoped>
/* on mobile, the menu items here appear in MobileNavMenu.vue */
.menu-bar {
  display: none;
}

.item {
  margin: 0 0.5rem;
}

@media only screen and (min-width: 768px) {
  .menu-bar {
    display: flex;
    justify-content: center;
  }
}
</style>
