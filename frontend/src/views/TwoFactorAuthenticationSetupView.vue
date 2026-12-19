<template>
  <div class="two-factor-authentication-setup flex justify-content-center align-items-center wrapper-center">
    <ContentContainer class="container" :containerTitle="t('user_settings.two_factor_authentication')">
      <div class="two-factor-authentication">
        <template v-if="recoveryCodes">
          <p>{{ t('user_settings.two_factor_authentication_recovery_codes_info') }}</p>
          <pre class="recovery-codes">{{ recoveryCodes.join('\n') }}</pre>
          <div class="wrapper-center mt-3 gap-2">
            <Button :label="t('general.copy')" size="small" severity="secondary" @click="copyRecoveryCodes" />
            <Button :label="t('general.confirm')" size="small" @click="leave" />
          </div>
        </template>
        <template v-else>
          <p v-if="publicSettings.two_factor_authentication_required">{{ t('user_settings.two_factor_authentication_setup_required') }}</p>
          <p>{{ t('user_settings.two_factor_authentication_scan_qr_code') }}</p>
          <template v-if="secret">
            <img class="qr-code block mx-auto my-3" :src="qrCodeSource" alt="QR code" />
            <div>
              <b>{{ t('user_settings.two_factor_authentication_secret') }}:</b> <code>{{ secret.secret }}</code>
            </div>
          </template>
          <FloatLabel class="mt-4">
            <InputText id="two-factor-authentication-code" v-model="code" size="small" fluid autocomplete="one-time-code" />
            <label for="two-factor-authentication-code">{{ t('auth.two_factor_authentication_code') }}</label>
          </FloatLabel>
          <div class="wrapper-center mt-3">
            <Button :label="t('user_settings.enable_two_factor_authentication')" size="small" :disabled="!code || !secret" :loading @click="enable" />
          </div>
        </template>
      </div>
    </ContentContainer>
  </div>
</template>

<script setup lang="ts">
import ContentContainer from '@/components/ContentContainer.vue'
import { useUnsavedChangesGuard } from '@/composables/useUnsavedChangesGuard'
import { showToast } from '@/main'
import { createTwoFactorAuthenticationSecret, enableTwoFactorAuthentication, type TwoFactorAuthenticationSecret } from '@/services/api-schema'
import { storeTokens } from '@/services/api/tokenRefresh'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { useUserStore } from '@/stores/user'
import { Button, FloatLabel, InputText } from 'primevue'
import { renderSVG } from 'uqr'
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'

const { t } = useI18n()
const router = useRouter()
const route = useRoute()
const userStore = useUserStore()
const publicSettings = usePublicArcadiaSettingsStore()

const secret = ref<TwoFactorAuthenticationSecret>()
const code = ref('')
// shown once two factor authentication is enabled, they are never shown again
const recoveryCodes = ref<string[]>()
const loading = ref(false)
let recoveryCodesConfirmed = false
// the recovery codes would be lost by leaving before confirming they were saved
useUnsavedChangesGuard(() => recoveryCodes.value !== undefined && !recoveryCodesConfirmed)

const qrCodeSource = computed(() => (secret.value ? `data:image/svg+xml;utf8,${encodeURIComponent(renderSVG(secret.value.otpauth_url))}` : ''))

// resumes the page the user came from, e.g. an SSO authorization when the setup was required
const leave = () => {
  recoveryCodesConfirmed = true
  const redirect = route.query.redirect
  router.replace(typeof redirect === 'string' ? redirect : '/')
}

const enable = () => {
  loading.value = true
  enableTwoFactorAuthentication({ secret: secret.value?.secret ?? '', code: code.value })
    .then(({ recovery_codes, tokens }) => {
      // enabling two factor authentication closes every session, the returned tokens keep this one open
      storeTokens(tokens)
      showToast('', t('user_settings.two_factor_authentication_enabled'), 'success', 4000)
      recoveryCodes.value = recovery_codes
      userStore.two_factor_authentication_enabled = true
    })
    .finally(() => {
      loading.value = false
    })
}

const copyRecoveryCodes = () => {
  navigator.clipboard.writeText(recoveryCodes.value?.join('\n') ?? '').then(() => {
    showToast('', t('user_settings.two_factor_authentication_recovery_codes_copied'), 'success', 3000)
  })
}

onMounted(() => {
  if (userStore.two_factor_authentication_enabled) {
    leave()
    return
  }
  createTwoFactorAuthenticationSecret().then((createdSecret) => {
    secret.value = createdSecret
  })
})
</script>

<style scoped>
.two-factor-authentication-setup {
  min-height: 100vh;
}
.container {
  width: 80vw;
}
.two-factor-authentication {
  max-width: 30em;
  margin: 0 auto;
}
.qr-code {
  width: 200px;
}
.recovery-codes {
  user-select: all;
}
</style>
