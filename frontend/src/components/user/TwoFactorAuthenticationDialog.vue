<template>
  <div class="two-factor-authentication">
    <template v-if="recoveryCodes">
      <p>{{ t('user_settings.two_factor_authentication_recovery_codes_info') }}</p>
      <pre class="recovery-codes">{{ recoveryCodes.join('\n') }}</pre>
      <div class="wrapper-center mt-3 gap-2">
        <Button :label="t('general.copy')" size="small" severity="secondary" @click="copyRecoveryCodes" />
        <Button :label="t('general.confirm')" size="small" @click="emit('close')" />
      </div>
    </template>
    <template v-else>
      <template v-if="!enabled">
        <p>{{ t('user_settings.two_factor_authentication_scan_qr_code') }}</p>
        <template v-if="secret">
          <img class="qr-code block mx-auto my-3" :src="qrCodeSource" alt="QR code" />
          <div>
            <b>{{ t('user_settings.two_factor_authentication_secret') }}:</b> <code>{{ secret.secret }}</code>
          </div>
        </template>
      </template>
      <FloatLabel v-if="enabled" class="mt-4">
        <Password inputId="two-factor-authentication-password" v-model="password" size="small" :feedback="false" toggleMask fluid />
        <label for="two-factor-authentication-password">{{ t('user.password') }}</label>
      </FloatLabel>
      <FloatLabel class="mt-4">
        <InputText
          id="two-factor-authentication-code"
          v-model="twoFactorAuthentication.code"
          size="small"
          fluid
          :autocomplete="twoFactorAuthentication.is_recovery_code ? 'off' : 'one-time-code'"
        />
        <label for="two-factor-authentication-code">
          {{ twoFactorAuthentication.is_recovery_code ? t('auth.recovery_code') : t('auth.two_factor_authentication_code') }}
        </label>
      </FloatLabel>
      <div v-if="enabled" class="flex align-items-center gap-2 mt-2">
        <Checkbox inputId="two-factor-authentication-is-recovery-code" v-model="twoFactorAuthentication.is_recovery_code" binary size="small" />
        <label for="two-factor-authentication-is-recovery-code">{{ t('auth.this_is_a_recovery_code') }}</label>
      </div>
      <div class="wrapper-center mt-3">
        <Button
          :label="
            !enabled
              ? t('user_settings.enable_two_factor_authentication')
              : publicSettings.two_factor_authentication_required
                ? t('user_settings.reset_two_factor_authentication')
                : t('user_settings.disable_two_factor_authentication')
          "
          :severity="enabled ? 'warn' : undefined"
          size="small"
          :disabled="!twoFactorAuthentication.code || (enabled ? !password : !secret)"
          :loading
          @click="submit"
        />
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { showToast } from '@/main'
import {
  createTwoFactorAuthenticationSecret,
  disableTwoFactorAuthentication,
  enableTwoFactorAuthentication,
  type TwoFactorAuthenticationCode,
  type TwoFactorAuthenticationSecret,
} from '@/services/api-schema'
import { storeTokens } from '@/services/api/tokenRefresh'
import { Button, Checkbox, FloatLabel, InputText, Password } from 'primevue'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { renderSVG } from 'uqr'
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
const publicSettings = usePublicArcadiaSettingsStore()

const props = defineProps<{
  enabled: boolean
}>()

const emit = defineEmits<{
  saved: [enabled: boolean]
  close: []
}>()

const secret = ref<TwoFactorAuthenticationSecret>()
const password = ref('')
const twoFactorAuthentication = ref<TwoFactorAuthenticationCode>({ code: '', is_recovery_code: false })
// shown once two factor authentication is enabled, they are never shown again
const recoveryCodes = ref<string[]>()
const loading = ref(false)

const qrCodeSource = computed(() => (secret.value ? `data:image/svg+xml;utf8,${encodeURIComponent(renderSVG(secret.value.otpauth_url))}` : ''))

const submit = () => {
  loading.value = true
  if (props.enabled) {
    disableTwoFactorAuthentication({ password: password.value, two_factor_authentication: twoFactorAuthentication.value })
      .then(() => {
        showToast('', t('user_settings.two_factor_authentication_disabled'), 'success', 4000)
        emit('saved', false)
        emit('close')
      })
      .finally(() => {
        loading.value = false
      })
    return
  }
  enableTwoFactorAuthentication({ secret: secret.value?.secret ?? '', code: twoFactorAuthentication.value.code })
    .then(({ recovery_codes, tokens }) => {
      // enabling two factor authentication closes every session, the returned tokens keep this one open
      storeTokens(tokens)
      showToast('', t('user_settings.two_factor_authentication_enabled'), 'success', 4000)
      recoveryCodes.value = recovery_codes
      emit('saved', true)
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
  if (!props.enabled) {
    createTwoFactorAuthenticationSecret().then((createdSecret) => {
      secret.value = createdSecret
    })
  }
})
</script>

<style scoped>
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
