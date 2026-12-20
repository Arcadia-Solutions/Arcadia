<template>
  <div class="actions hidden md:block">
    <!-- the title group store is filled on the title group page, if the user clicks on the upload button from there
    it should be emptied as the upload form autofills the title group -->
    <RouterLink to="/upload" v-if="userStore.permissions.includes('upload_torrent')" @click="useTitleGroupStore().$reset()">
      <Button icon="pi pi-upload" size="small" />
    </RouterLink>
    <!-- <Button icon="pi pi-moon" @click="toggleDarkMode()" severity="secondary" size="small" /> -->
    <RouterLink :to="`/user/${user.id}`">
      <Button :onmouseenter="show" :onmouseleave="onLeaveUserIcon" icon="pi pi-user" size="small" />
      <Popover v-if="Popover" :onmouseleave="onLeavePopover" :onmouseenter="() => (isHoveringDropdown = true)" :dismissable="false" ref="op">
        <RouterLink v-for="item in profileNavItems(user.id)" :key="item.route" :to="item.route">
          <div class="user-action flex gap-2 px-2">
            <i :class="item.icon" />
            <small class="font-medium">{{ item.label }}</small>
          </div>
        </RouterLink>
        <div class="danger user-action sign-out flex gap-2 px-2 cursor-pointer" @click="logOut">
          <i class="pi pi-sign-out" />
          <small class="font-medium">{{ t('user.logout') }}</small>
        </div>
      </Popover>
    </RouterLink>
  </div>
</template>

<script setup lang="ts">
import { useUserStore } from '@/stores/user'
import { Button } from 'primevue'
import { useI18n } from 'vue-i18n'
const { t } = useI18n()
import { nextTick, ref, shallowRef } from 'vue'
import { logOut, profileNavItems } from '../navItems'
import { useTitleGroupStore } from '@/stores/titleGroup'
import type PopoverComponent from 'primevue/popover'

const Popover = shallowRef<typeof PopoverComponent | null>(null)
const op = ref<InstanceType<typeof PopoverComponent> | null>(null)
const userStore = useUserStore()
const user = useUserStore()
const isHoveringDropdown = ref(false)

let isHoveringUserIcon = false

const onLeavePopover = () => {
  isHoveringDropdown.value = false
  op.value?.hide()
}

const show = (event: Event) => {
  isHoveringUserIcon = true
  const target = event.currentTarget
  const showPopover = () => {
    if (isHoveringUserIcon || isHoveringDropdown.value) {
      op.value?.show(event, target)
    }
  }
  if (Popover.value) {
    showPopover()
    return
  }
  // a failed chunk load is retried on the next hover
  import('primevue/popover').then(
    (mod) => {
      Popover.value = mod.default ?? mod
      return nextTick().then(showPopover)
    },
    () => {},
  )
}

// delay a bit so we can know if the user unhovered the user icon,
// to hover the popover or not
const onLeaveUserIcon = () => {
  isHoveringUserIcon = false
  setTimeout(() => {
    if (!isHoveringDropdown.value) {
      op.value?.hide()
    }
  }, 100)
}

// const toggleDarkMode = () => {
//   document.documentElement.classList.toggle('dark-theme')
// }
</script>

<style scoped>
.actions .p-button {
  margin-left: 0.5rem;
}
.user-action {
  padding: 5px 0;
  align-items: center;
  transition: 0.3s ease;
}
</style>
