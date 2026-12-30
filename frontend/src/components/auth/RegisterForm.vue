<template>
  <p v-if="emailConfirmationRequired" class="email-confirmation-required">{{ t('auth.email_confirmation_required') }}</p>
  <Form
    v-else
    class="form"
    v-slot="$form"
    :initialValues="form"
    :resolver="resolver"
    @submit="handleRegister"
    validateOnSubmit
    :validateOnValueUpdate="false"
    validateOnBlur
    ref="formRef"
  >
    <InputText class="form-item" name="email" type="email" :placeholder="t('user.email')" v-model="form.email" />
    <Message v-if="$form.email?.invalid" severity="error" size="small" variant="simple">
      {{ $form.email.error?.message }}
    </Message>

    <InputText class="form-item" name="username" type="text" :placeholder="t('user.username')" v-model="form.username" />
    <Message v-if="$form.username?.invalid" severity="error" size="small" variant="simple">
      {{ $form.username.error?.message }}
    </Message>

    <Password class="form-item" name="password" :placeholder="t('user.password')" v-model="form.password" toggleMask />
    <Message v-if="$form.password?.invalid" severity="error" size="small" variant="simple">
      {{ $form.password.error?.message }}
    </Message>

    <Password class="form-item" name="password_verify" :placeholder="t('user.password_verify')" v-model="form.password_verify" toggleMask />
    <Message v-if="$form.password_verify?.invalid" severity="error" size="small" variant="simple">
      {{ $form.password_verify.error?.message }}
    </Message>

    <Button class="form-item w-full" type="submit" severity="secondary" :loading="loading" :label="t('user.register')" />
  </Form>
</template>
<script setup lang="ts">
import InputText from 'primevue/inputtext'
import Password from 'primevue/password'
import Button from 'primevue/button'
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import { Form, type FormResolverOptions, type FormSubmitEvent } from '@primevue/forms'
import { Message } from 'primevue'
import { register, type Register } from '@/services/api-schema'
import { isValidEmail, routeValue, validatePasswordStrength } from '@/services/helpers'

const formRef = ref()

const { t } = useI18n()
const router = useRouter()
const route = useRoute()

const form = ref<Register>({
  email: '',
  username: '',
  password: '',
  password_verify: '',
})

const loading = ref(false)
const emailConfirmationRequired = ref(false)

const handleRegister = ({ valid }: FormSubmitEvent) => {
  if (!valid) {
    return
  }
  loading.value = true
  register(form.value, { params: { invitation_key: routeValue(route.query.invitation_key) } })
    .then(({ email_confirmation_required }) => {
      if (email_confirmation_required) {
        emailConfirmationRequired.value = true
      } else {
        router.push('/login')
      }
    })
    .catch((error) => {
      console.error('Registration failed:', error)
    })
    .finally(() => {
      loading.value = false
    })
}

// (alphanumeric, underscore, dash, 4-15 chars)
const usernameRegex = /^[a-zA-Z0-9_-]{4,15}$/
// Reserved for the anonymous IRC guests, whose nicknames ergo formats as `Guest-<number>`
const ircGuestNicknameRegex = /^guest-/i

const resolver = ({ values }: FormResolverOptions) => {
  const errors: Partial<Record<keyof Register, { message: string }[]>> = {}

  // Email validation
  if (!isValidEmail(values.email)) {
    errors.email = [{ message: t('auth_validation.email_invalid') }]
  }

  // Username validation
  if (!usernameRegex.test(values.username)) {
    errors.username = [{ message: t('auth_validation.username_invalid') }]
  } else if (ircGuestNicknameRegex.test(values.username)) {
    errors.username = [{ message: t('auth_validation.username_reserved_for_irc_guests') }]
  }

  // Password validation
  const passwordValidation = validatePasswordStrength(values.password, t)
  if (!passwordValidation.isValid) {
    errors.password = [{ message: passwordValidation.message }]
  }

  // Password verification
  if (values.password !== values.password_verify) {
    errors.password_verify = [{ message: t('auth_validation.password_mismatch') }]
  }

  return {
    errors,
  }
}
</script>
<style scoped>
.form {
  display: flex;
  flex-direction: column;
}
.email-confirmation-required {
  max-width: 30rem;
  text-align: center;
}
</style>
