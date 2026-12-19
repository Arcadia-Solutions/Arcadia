<template>
  <div class="disable-two-factor-authentication">
    <FloatLabel class="mt-4">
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
    <div class="flex align-items-center gap-2 mt-2">
      <Checkbox inputId="two-factor-authentication-is-recovery-code" v-model="twoFactorAuthentication.is_recovery_code" binary size="small" />
      <label for="two-factor-authentication-is-recovery-code">{{ t('auth.this_is_a_recovery_code') }}</label>
    </div>
    <div class="wrapper-center mt-3">
      <Button
        :label="
          publicSettings.two_factor_authentication_required
            ? t('user_settings.reset_two_factor_authentication')
            : t('user_settings.disable_two_factor_authentication')
        "
        severity="warn"
        size="small"
        :disabled="!twoFactorAuthentication.code || !password"
        :loading
        @click="submit"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { showToast } from '@/main'
import { disableTwoFactorAuthentication, type TwoFactorAuthenticationCode } from '@/services/api-schema'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { Button, Checkbox, FloatLabel, InputText, Password } from 'primevue'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
const publicSettings = usePublicArcadiaSettingsStore()

const emit = defineEmits<{
  disabled: []
}>()

const password = ref('')
const twoFactorAuthentication = ref<TwoFactorAuthenticationCode>({ code: '', is_recovery_code: false })
// lets the parent keep the dialog open until the request settles, the result would be lost otherwise
const loading = defineModel<boolean>('loading', { default: false })

const submit = () => {
  loading.value = true
  disableTwoFactorAuthentication({ password: password.value, two_factor_authentication: twoFactorAuthentication.value })
    .then(() => {
      showToast('', t('user_settings.two_factor_authentication_disabled'), 'success', 4000)
      emit('disabled')
    })
    .finally(() => {
      loading.value = false
    })
}
</script>

<style scoped>
.disable-two-factor-authentication {
  max-width: 30em;
  margin: 0 auto;
}
</style>
