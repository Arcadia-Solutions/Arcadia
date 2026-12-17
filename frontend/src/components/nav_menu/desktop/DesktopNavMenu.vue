<template>
  <div id="desktopNavMenu" class="actions">
    <!-- the title group store is filled on the title group page, if the user clicks on the upload button from there
    it should be emptied as the upload form autofills the title group -->
    <RouterLink to="/upload" v-if="userStore.permissions.includes('upload_torrent')" @click="useTitleGroupStore().$reset()">
      <Button icon="pi pi-upload" size="small" />
    </RouterLink>
    <!-- <Button icon="pi pi-moon" @click="toggleDarkMode()" severity="secondary" size="small" /> -->
    <RouterLink :to="`/user/${user.id}`">
      <Button :onmouseenter="show" :onmouseleave="onLeaveUserIcon" icon="pi pi-user" size="small" />
      <Popover v-if="Popover" :onmouseleave="onLeavePopover" :onmouseenter="() => (isHoveringDropdown = true)" :dismissable="false" ref="op">
        <RouterLink to="/conversations">
          <div class="user-action flex gap-2 px-2">
            <i class="pi pi-envelope" />
            <small class="font-medium">{{ t('conversation.conversation', 2) }}</small>
          </div>
        </RouterLink>
        <RouterLink to="/notifications">
          <div class="user-action flex gap-2 px-2">
            <i class="pi pi-bullseye" />
            <small class="font-medium">{{ t('notification.notification', 2) }}</small>
          </div>
        </RouterLink>
        <RouterLink to="/subscriptions">
          <div class="user-action flex gap-2 px-2">
            <i class="pi pi-bell" />
            <small class="font-medium">{{ t('subscription.subscription', 2) }}</small>
          </div>
        </RouterLink>
        <RouterLink to="/staff-pms">
          <div class="user-action flex gap-2 px-2">
            <i class="pi pi-info-circle" />
            <small class="font-medium">{{ t('staff_pm.staff_pm', 2) }}</small>
          </div>
        </RouterLink>
        <RouterLink to="/invitations">
          <div class="user-action flex gap-2 px-2">
            <i class="pi pi-user-plus" />
            <small class="font-medium">{{ t('invitation.invitation', 2) }}</small>
          </div>
        </RouterLink>
        <RouterLink :to="`/torrents?user_id_bookmarks=${user.id}`">
          <div class="user-action flex gap-2 px-2">
            <i class="pi pi-bookmark" />
            <small class="font-medium">{{ t('general.bookmarks') }}</small>
          </div>
        </RouterLink>
        <RouterLink to="/archive">
          <div class="user-action flex gap-2 px-2">
            <i class="pi pi-box" />
            <small class="font-medium">{{ t('archive.archive') }}</small>
          </div>
        </RouterLink>
        <RouterLink to="/user-settings">
          <div class="user-action flex gap-2 px-2">
            <i class="pi pi-cog" />
            <small class="font-medium">{{ t('user_settings.settings') }}</small>
          </div>
        </RouterLink>
        <div class="danger user-action sign-out flex gap-2 px-2 cursor-pointer" @click="handleLogout">
          <i class="pi pi-sign-out" />
          <small class="font-medium">{{ t('user.logout') }}</small>
        </div>
      </Popover>
    </RouterLink>
  </div>
</template>

<script setup lang="ts">
import { useUserStore } from '@/stores/user'
import { logout } from '@/services/api-schema'
import { Button } from 'primevue'
import { useI18n } from 'vue-i18n'
const { t } = useI18n()
import { nextTick, ref, shallowRef } from 'vue'
import router from '@/router'
import { setLoggedInCookie } from '@/services/helpers'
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
