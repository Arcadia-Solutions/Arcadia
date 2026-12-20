<template>
  <div class="menu-bar">
    <RouterLink v-for="item in mainNavItems(userStore.permissions)" :key="item.label" class="item" :to="item.route">
      <Button :label="item.label" :icon="item.icon" size="small" />
    </RouterLink>
  </div>
</template>

<script setup lang="ts">
import { Button } from 'primevue'
import { useUserStore } from '@/stores/user'
import { mainNavItems } from './nav_menu/navItems'

const userStore = useUserStore()
</script>

<style scoped>
.menu-bar {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  row-gap: 0.5rem;
}

.item {
  margin: 0 0.5rem;
}
</style>
