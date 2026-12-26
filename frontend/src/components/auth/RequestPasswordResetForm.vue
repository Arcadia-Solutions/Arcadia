<template>
  <Message v-if="!enabled" severity="error" size="small">{{ t('auth.reset_password_token_missing') }}</Message>
  <div v-else-if="requested" class="requested">
    <p>{{ t('auth.password_reset_requested') }}</p>
    <p>{{ t('auth.password_reset_not_received') }}</p>
  </div>
  <Form v-else v-slot="$form" :initialValues="form" :resolver @submit="submit" validateOnSubmit :validateOnValueUpdate="false" validateOnBlur class="form">
    <InputText class="form-item" name="email" type="email" :placeholder="t('user.email')" v-model="form.email" />
    <Message v-if="$form.email?.invalid" severity="error" size="small" variant="simple">
      {{ $form.email.error?.message }}
    </Message>
    <Button class="form-item w-full" type="submit" severity="secondary" size="small" :label="t('auth.send_reset_link')" :loading />
  </Form>
</template>
<script setup lang="ts">
import InputText from 'primevue/inputtext'
import { Message } from 'primevue'
import { Form, type FormResolverOptions, type FormSubmitEvent } from '@primevue/forms'
import Button from 'primevue/button'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { getPasswordResetAvailability, requestPasswordReset } from '@/services/api-schema'
import { isValidEmail } from '@/services/helpers'

const { t } = useI18n()

const enabled = ref(true)
const form = ref({ email: '' })
const loading = ref(false)
const requested = ref(false)

getPasswordResetAvailability().then((availability) => {
  enabled.value = availability.enabled
})

const resolver = ({ values }: FormResolverOptions) => ({
  errors: isValidEmail(values.email) ? {} : { email: [{ message: t('auth_validation.email_invalid') }] },
})

const submit = ({ valid }: FormSubmitEvent) => {
  if (!valid) {
    return
  }
  loading.value = true
  requestPasswordReset(form.value)
    .then(() => {
      requested.value = true
    })
    .finally(() => {
      loading.value = false
    })
}
</script>
<style scoped>
.form {
  display: flex;
  flex-direction: column;
}
.requested {
  max-width: 30rem;
  text-align: center;
}
.requested p + p {
  margin-top: 1rem;
}
</style>
