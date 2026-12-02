<template>
  <div v-if="cssSheet">
    <div class="title">{{ isEditMode ? t('css_sheet.edit_sheet') : t('css_sheet.create_sheet') }}</div>
    <div class="line">
      <FloatLabel class="css-name" variant="in">
        <InputText v-model="cssSheet.name" name="name" :format="false" />
        <label for="name">{{ t('general.name') }}</label>
      </FloatLabel>
      <FloatLabel class="css-preview-url" variant="in">
        <InputText v-model="cssSheet.preview_image_url" name="preview_image_url" :format="false" />
        <label for="preview_image_url">{{ t('css_sheet.preview_image_url') }}</label>
      </FloatLabel>
    </div>
    <FloatLabel class="css-content" variant="in">
      <Textarea v-model="cssSheet.css" name="css" class="textarea pre-style" rows="30" />
      <label for="css">{{ t('css_sheet.css_content') }}</label>
    </FloatLabel>
    <div class="wrapper-center">
      <Button :label="isEditMode ? t('css_sheet.save') : t('css_sheet.create_sheet')" :loading @click="submitSheet" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, FloatLabel, InputText, Textarea } from 'primevue'
import { createCSSSheet, editCSSSheet, getCSSSheet, type EditedCssSheet, type UserCreatedCssSheet } from '@/services/api-schema'
import { routeValue } from '@/services/helpers'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const isEditMode = computed(() => route.path.endsWith('/edit'))

const loading = ref(false)
const cssSheet = ref<EditedCssSheet | UserCreatedCssSheet>()

const submitSheet = () => {
  if (!cssSheet.value) return
  loading.value = true
  if ('old_name' in cssSheet.value) {
    editCSSSheet(cssSheet.value)
      .then(() => {
        router.push(router.options.history.state.back ? router.options.history.state.back.toString() : '/')
      })
      .catch(() => (loading.value = false))
  } else {
    createCSSSheet(cssSheet.value)
      .then(() => {
        router.push(router.options.history.state.back ? router.options.history.state.back.toString() : '/')
      })
      .catch(() => (loading.value = false))
  }
}

onMounted(() => {
  if (route.name === 'EditCssSheet') {
    getCSSSheet(routeValue(route.params.name)).then((sheet) => {
      cssSheet.value = { ...sheet, old_name: sheet.name }
    })
  } else {
    cssSheet.value = {
      name: '',
      css: '',
      preview_image_url: '',
    }
  }
})
</script>

<style scoped>
.css-name,
.css-preview-url {
  margin-bottom: 1rem;
  input {
    width: 100%;
  }
}
.css-content {
  margin-bottom: 1rem;
  textarea {
    width: 100%;
  }
}
.actions {
  margin-top: 1rem;
}
</style>
