<template>
  <div class="edit-user">
    <Form :ref="formRef" v-if="isFormReady">
      <BBCodeEditor :initialValue="editedUser.description" :label="t('general.description')" @valueChange="(val: string) => (editedUser.description = val)" />
      <FloatLabel class="input avatar-url">
        <InputText name="avatar" v-model="editedUser.avatar" />
        <label for="avatar">{{ t('user.avatar_url') }}</label>
      </FloatLabel>
      <FloatLabel class="input email">
        <InputText
          name="email"
          v-model="editedUser.email"
          :disabled="userId !== undefined && !userStore.permissions.includes('generate_reset_password_token')"
        />
        <label for="email">{{ t('user.email') }}</label>
        <Button
          v-if="userId === undefined && publicArcadiaSettings.emails_enabled"
          class="ml-1"
          :label="userStore.email_confirmed && editedUser.email === initialUser.email ? t('user.email_already_confirmed') : t('auth.confirm_email')"
          size="small"
          :disabled="userStore.email_confirmed || editedUser.email !== initialUser.email"
          :loading="sendingConfirmationLink"
          @click="sendConfirmationLink"
        />
      </FloatLabel>
      <FloatLabel class="input" v-if="userId === undefined && editedUser.email !== props.initialUser.email">
        <Password name="current_password" v-model="editedUser.current_password" :feedback="false" toggleMask />
        <label for="current_password">{{ t('user.current_password') }}</label>
      </FloatLabel>

      <div class="text-center">
        <Button :label="t('general.confirm')" size="small" :loading @click="sendEdits()" />
      </div>
    </Form>
  </div>
</template>

<script setup lang="ts">
import { showToast } from '@/main'
import { FloatLabel, InputText, Password } from 'primevue'
import { Form } from '@primevue/forms'
import BBCodeEditor from '../community/BBCodeEditor.vue'
import Button from 'primevue/button'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { onMounted } from 'vue'
import type { VNodeRef } from 'vue'
import { nextTick } from 'vue'
import { editUser, sendEmailConfirmationLink, staffEditUser, type EditedUser } from '@/services/api-schema'
import { useUserStore } from '@/stores/user'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'

const { t } = useI18n()
const userStore = useUserStore()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()
const formRef = ref<VNodeRef | null>(null)

const props = defineProps<{
  initialUser: EditedUser
  // set when a staff member edits another user, which doesn't require the user's password to change the email
  userId?: number
}>()

const editedUser = ref<EditedUser>({
  avatar: '',
  description: '',
  email: '',
})
const loading = ref(false)
const sendingConfirmationLink = ref(false)
const isFormReady = ref(false)

const emit = defineEmits<{
  done: [EditedUser]
}>()

const sendEdits = () => {
  loading.value = true
  // the form can still be edited while the request is pending
  const submittedUser = { ...editedUser.value }
  ;(props.userId === undefined ? editUser(submittedUser) : staffEditUser({ id: props.userId, EditedUser: submittedUser }))
    .then(() => {
      if (props.userId === undefined && submittedUser.email !== props.initialUser.email && publicArcadiaSettings.emails_enabled) {
        showToast('', t('user.new_email_confirmation_link_sent', [submittedUser.email]), 'success', 8000)
        // the current email is kept until the new one is confirmed
        submittedUser.email = props.initialUser.email
      } else {
        showToast('Success', t('user.profile_edited_success'), 'success', 4000)
      }
      delete submittedUser.current_password
      emit('done', submittedUser)
    })
    .finally(() => (loading.value = false))
}

const sendConfirmationLink = () => {
  sendingConfirmationLink.value = true
  sendEmailConfirmationLink()
    .then(() => showToast('', t('user.email_confirmation_link_sent', [props.initialUser.email]), 'success', 4000))
    .finally(() => (sendingConfirmationLink.value = false))
}
onMounted(() => {
  Object.assign(editedUser.value, props.initialUser)
  isFormReady.value = true
  nextTick().then(() => formRef.value?.setValues(props.initialUser))
})
</script>

<style scoped>
.edit-user {
  width: 60vw;
}
.input {
  margin-bottom: 1.5rem;
}
.avatar-url {
  width: 60%;
  .p-inputtext {
    width: 100%;
  }
}
</style>
