<template>
  <div class="two-factor-authentication-setup flex justify-content-center align-items-center wrapper-center">
    <ContentContainer class="container" :containerTitle="t('user_settings.two_factor_authentication')">
      <p v-if="publicSettings.two_factor_authentication_required">{{ t('user_settings.two_factor_authentication_setup_required') }}</p>
      <TwoFactorAuthenticationDialog v-if="!alreadyEnabled" :enabled="false" @saved="userStore.two_factor_authentication_enabled = true" @close="leave" />
    </ContentContainer>
  </div>
</template>

<script setup lang="ts">
import ContentContainer from '@/components/ContentContainer.vue'
import TwoFactorAuthenticationDialog from '@/components/user/TwoFactorAuthenticationDialog.vue'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { useUserStore } from '@/stores/user'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'

const { t } = useI18n()
const router = useRouter()
const route = useRoute()
const userStore = useUserStore()
const publicSettings = usePublicArcadiaSettingsStore()

// resumes the page the user came from, e.g. an SSO authorization when the setup was required
const leave = () => {
  const redirect = route.query.redirect
  router.replace(typeof redirect === 'string' ? redirect : '/')
}

// read once, as enabling it on this page sets it while the recovery codes still have to be shown
const alreadyEnabled = userStore.two_factor_authentication_enabled
if (alreadyEnabled) {
  leave()
}
</script>

<style scoped>
.two-factor-authentication-setup {
  min-height: 100vh;
}
.container {
  width: 80vw;
}
</style>
