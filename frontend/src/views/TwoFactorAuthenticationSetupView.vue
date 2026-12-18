<template>
  <div class="wrapper-center">
    <ContentContainer :containerTitle="t('user_settings.two_factor_authentication')">
      <p>{{ t('user_settings.two_factor_authentication_setup_required') }}</p>
      <TwoFactorAuthenticationDialog :enabled="false" @saved="userStore.two_factor_authentication_enabled = true" @close="router.replace('/')" />
    </ContentContainer>
  </div>
</template>

<script setup lang="ts">
import ContentContainer from '@/components/ContentContainer.vue'
import TwoFactorAuthenticationDialog from '@/components/user/TwoFactorAuthenticationDialog.vue'
import { useUserStore } from '@/stores/user'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'

const { t } = useI18n()
const router = useRouter()
const userStore = useUserStore()
</script>
