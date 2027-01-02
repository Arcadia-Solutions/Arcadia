<template>
  <div class="auth-view">
    <div class="title">{{ siteName }}</div>
    <div class="auth-links">
      <RouterLink to="/apply" v-if="route.path !== '/apply' && route.path !== '/register'">
        {{ t('user.apply') }}
      </RouterLink>
      <RouterLink to="/login" v-if="route.path !== '/login'">{{ t('user.login') }}</RouterLink>
      <a v-if="guestIrcEnabled()" href="#" @click.prevent="openGuestIrcWebchat">{{ t('irc.webchat_help') }}</a>
    </div>
    <LoginForm v-if="route.path.includes('login')" />
    <RegisterForm v-if="route.path.includes('register')" />
    <ApplyForm v-if="route.path.includes('apply')" />
    <template v-if="route.path.includes('reset-password')">
      <ResetPasswordForm v-if="route.query.token" />
      <RequestPasswordResetForm v-else />
    </template>
    <ConfirmEmailForm v-if="route.path.includes('confirm-email')" />
  </div>
</template>
<script lang="ts" setup>
import { config } from '@/config'
import ApplyForm from '@/components/auth/ApplyForm.vue'
import ConfirmEmailForm from '@/components/auth/ConfirmEmailForm.vue'
import LoginForm from '@/components/auth/LoginForm.vue'
import RegisterForm from '@/components/auth/RegisterForm.vue'
import RequestPasswordResetForm from '@/components/auth/RequestPasswordResetForm.vue'
import ResetPasswordForm from '@/components/auth/ResetPasswordForm.vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useRoute } from 'vue-router'
import { guestIrcEnabled, openGuestIrcWebchat } from '@/services/irc'

const route = useRoute()
const { t } = useI18n()
const siteName = config.site_name
</script>

<style>
.auth-view {
  height: 100vh;
  align-items: center;
  display: flex;
  flex-direction: column;
  justify-content: center;
}

.form-item {
  margin-top: 0.5rem;
}

.auth-message {
  max-width: 30rem;
  text-align: center;
}

.auth-links {
  text-align: center;
  margin-bottom: 1rem;
}

.auth-links a + a {
  margin-left: 1rem;
}
</style>
