<template>
  <div class="edit-collage flex flex-column gap-4">
    <FloatLabel>
      <InputText name="name" v-model="editedCollage.name" class="w-full" />
      <label for="name">{{ t('general.name') }}</label>
    </FloatLabel>
    <FloatLabel>
      <Select v-model="editedCollage.category" inputId="category" :options="getCollageCategories()" class="w-full" size="small" />
      <label for="category">{{ t('general.category') }}</label>
    </FloatLabel>
    <BBCodeEditor
      :initialValue="initialCollage.description"
      :label="t('general.description')"
      @valueChange="(val: string) => (editedCollage.description = val)"
    />
    <FloatLabel>
      <InputText name="cover" v-model="editedCollage.cover" class="w-full" />
      <label for="cover">{{ t('collage.cover_url') }}</label>
    </FloatLabel>
    <div class="text-center">
      <Button :label="t('general.confirm')" size="small" :loading="loading" @click="sendEdits()" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { FloatLabel, InputText, Select } from 'primevue'
import Button from 'primevue/button'
import { ref, onMounted, toRaw } from 'vue'
import { useI18n } from 'vue-i18n'
import BBCodeEditor from '../community/BBCodeEditor.vue'
import { editCollage, type Collage, type EditedCollage } from '@/services/api-schema'
import { getCollageCategories } from '@/services/helpers'

const { t } = useI18n()

const props = defineProps<{
  initialCollage: EditedCollage
}>()

const editedCollage = ref<EditedCollage>({
  id: 0,
  name: '',
  description: '',
  category: 'Personal',
  cover: null,
  tags: [],
})
const loading = ref(false)

const emit = defineEmits<{
  done: [Collage]
}>()

const sendEdits = () => {
  loading.value = true
  editCollage({ ...editedCollage.value, cover: editedCollage.value.cover?.trim() || null })
    .then((newCollage) => {
      emit('done', newCollage)
    })
    .finally(() => (loading.value = false))
}

onMounted(() => {
  editedCollage.value = structuredClone(toRaw(props.initialCollage))
})
</script>

<style scoped>
.edit-collage {
  width: 50vw;
}
</style>
