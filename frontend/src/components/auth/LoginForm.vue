<template>
  <Form :initialValues="form" @submit="handleLogin" class="form">
    <template v-if="twoFactorAuthenticationRequired">
      <InputText
        class="form-item"
        name="two_factor_authentication_code"
        v-model="twoFactorAuthentication.code"
        :placeholder="twoFactorAuthentication.is_recovery_code ? t('auth.recovery_code') : t('auth.two_factor_authentication_code')"
        :autocomplete="twoFactorAuthentication.is_recovery_code ? 'off' : 'one-time-code'"
        autofocus
      />
      <div class="checkbox-wrapper">
        <Checkbox inputId="is-recovery-code" v-model="twoFactorAuthentication.is_recovery_code" binary />
        <label for="is-recovery-code"> {{ t('auth.this_is_a_recovery_code') }} </label>
      </div>
    </template>
    <template v-else>
      <InputText class="form-item" name="username" type="text" :placeholder="t('user.username')" v-model="form.username" />
      <Password class="form-item" name="password" v-model="form.password" :placeholder="t('user.password')" :feedback="false" toggleMask />
      <div class="checkbox-wrapper">
        <Checkbox inputId="remember-me" v-model="form.remember_me" binary />
        <label for="remember-me"> {{ t('auth.remember_me') }} </label>
      </div>
      <RouterLink v-if="passwordResetEnabled" class="form-item" to="/reset-password">{{ t('auth.forgot_password') }}</RouterLink>
    </template>
    <Button class="form-item w-full" type="submit" severity="secondary" :label="t('user.login')" :loading />
  </Form>
</template>
<script setup lang="ts">
import InputText from 'primevue/inputtext'
import Password from 'primevue/password'
import { Form } from '@primevue/forms'
import Button from 'primevue/button'
import Checkbox from 'primevue/checkbox'
import { useRouter, useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { ref } from 'vue'
import { isAxiosError } from 'axios'
import { getPasswordResetAvailability, login, type Login, type TwoFactorAuthenticationCode } from '@/services/api-schema'
import { storeTokens } from '@/services/api/tokenRefresh'

const form = ref<Login>({
  username: '',
  password: '',
  remember_me: false,
})
// the backend answers 428 when the account has two factor authentication enabled and no code was sent
const twoFactorAuthenticationRequired = ref(false)
const twoFactorAuthentication = ref<TwoFactorAuthenticationCode>({
  code: '',
  is_recovery_code: false,
})

const router = useRouter()
const route = useRoute()
const loading = ref(false)
const passwordResetEnabled = ref(false)
const { t } = useI18n()

getPasswordResetAvailability().then(({ enabled }) => {
  passwordResetEnabled.value = enabled
})

const handleLogin = () => {
  loading.value = true
  login({ ...form.value, two_factor_authentication: twoFactorAuthenticationRequired.value ? twoFactorAuthentication.value : null })
    .then((tokens) => {
      storeTokens(tokens)
      // honor a ?redirect target (e.g. the SSO authorize page sends the user here to log in)
      const redirect = route.query.redirect
      router.push(typeof redirect === 'string' ? redirect : '/')
    })
    .catch((error) => {
      if (isAxiosError(error) && error.response?.status === 428) {
        twoFactorAuthenticationRequired.value = true
      }
    })
    .finally(() => {
      loading.value = false
    })
}
</script>
<style scoped>
.checkbox-wrapper {
  display: flex;
  gap: 0.5rem;
  margin-top: 0.5rem;
  align-items: center;
}
.form {
  display: flex;
  flex-direction: column;
}
</style>
