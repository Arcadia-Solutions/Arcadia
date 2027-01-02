<template>
  <Button severity="secondary" size="small" :label="t('auth.confirm_email')" :loading @click="confirm" />
</template>
<script setup lang="ts">
import Button from 'primevue/button'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { showToast } from '@/main'
import { confirmEmail } from '@/services/api-schema'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const loading = ref(false)

// not done when the page opens, as mail scanners open the links of the emails
const confirm = () => {
  loading.value = true
  confirmEmail({ token: String(route.query.token) })
    .then(() => {
      showToast('', t('auth.email_confirmed'), 'success', 4000)
      // the link may be opened by a user who is already logged in
      router.push(localStorage.getItem('arcadia_token') ? '/user-settings' : '/login')
    })
    .finally(() => {
      loading.value = false
    })
}
</script>
