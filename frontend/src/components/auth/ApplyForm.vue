<template>
  <Form
    v-slot="$form"
    :initialValues="form"
    :resolver
    @submit="handleApply"
    validateOnSubmit
    :validateOnValueUpdate="false"
    validateOnBlur
    class="form"
    v-if="!applicationSent"
  >
    <InputText class="form-item" name="email" type="email" :placeholder="t('user.email')" v-model="form.email" />
    <Message v-if="$form.email?.invalid" severity="error" size="small" variant="simple">
      {{ $form.email.error?.message }}
    </Message>
    <Textarea class="form-item" name="body" type="text" rows="15" :placeholder="applyInputMessage" v-model="form.body" />
    <Button class="form-item w-full" type="submit" severity="secondary" :label="t('user.apply')" :loading />
  </Form>
  <span class="mt-2" v-else>{{ applicationSentMessage }}</span>
</template>
<script setup lang="ts">
import { config } from '@/config'
import InputText from 'primevue/inputtext'
import { Message, Textarea } from 'primevue'
import { Form, type FormResolverOptions, type FormSubmitEvent } from '@primevue/forms'
import Button from 'primevue/button'
import { useI18n } from 'vue-i18n'
import { ref } from 'vue'
import { isValidEmail } from '@/services/helpers'
import { createUserApplication, type UserCreatedUserApplication } from '@/services/api-schema'

const form = ref<UserCreatedUserApplication>({
  email: '',
  body: '',
  referral: '',
})

const loading = ref(false)
const applicationSent = ref(false)
const { t } = useI18n()
const applyInputMessage = config.apply_input_message
const applicationSentMessage = config.application_sent_message

const resolver = ({ values }: FormResolverOptions) => {
  const errors: Partial<Record<keyof UserCreatedUserApplication, { message: string }[]>> = {}
  if (!isValidEmail(values.email)) {
    errors.email = [{ message: t('auth_validation.email_invalid') }]
  }
  return { errors }
}

const handleApply = ({ valid }: FormSubmitEvent) => {
  if (!valid) {
    return
  }
  loading.value = true
  createUserApplication(form.value)
    .then(() => {
      form.value.email = ''
      form.value.body = ''
      applicationSent.value = true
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
  width: 70%;
}
</style>
