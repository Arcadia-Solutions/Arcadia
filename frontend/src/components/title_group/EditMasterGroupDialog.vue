<template>
  <Dialog closeOnEscape modal :header="t('master_group.edit')" v-model:visible="visible" @show="reset" :style="{ width: '36em' }">
    <div class="fields">
      <label for="master-group-name">{{ t('general.name') }}</label>
      <InputText v-model="name" id="master-group-name" maxlength="255" size="small" fluid />
      <div class="input-list">
        <label>{{ t('general.external_link', 2) }} ({{ t('master_group.links_explanation') }})</label>
        <div v-for="(link, index) in links" :key="index">
          <InputText v-model="links[index]" :aria-label="t('general.external_link')" size="small" />
          <Button v-if="index === 0" @click="links.push('')" icon="pi pi-plus" size="small" />
          <Button v-if="index !== 0 || links.length > 1" @click="links.splice(index, 1)" icon="pi pi-minus" size="small" />
          <Message v-if="isInvalidLink(link)" severity="error" size="small" variant="simple">{{ t('error.invalid_url') }}</Message>
        </div>
      </div>
      <div class="text-center">
        <Button :label="t('general.save')" size="small" :loading :disabled="name.trim() === '' || links.some(isInvalidLink)" @click="save" />
      </div>
    </div>
  </Dialog>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Button, Dialog, InputText, Message } from 'primevue'
import { editMasterGroup, type MasterGroup } from '@/services/api-schema'
import { isValidUrl } from '@/services/helpers'

const props = defineProps<{
  masterGroup: MasterGroup
}>()

const visible = defineModel<boolean>('visible', { required: true })

const emit = defineEmits<{
  edited: []
}>()

const { t } = useI18n()

const loading = ref(false)
const name = ref('')
const links = ref<string[]>([])
const isInvalidLink = (link: string) => link.trim() !== '' && !isValidUrl(link.trim())

// drops the unsaved changes of the previous opening
const reset = () => {
  name.value = props.masterGroup.name ?? ''
  links.value = props.masterGroup.external_links.length > 0 ? [...props.masterGroup.external_links] : ['']
}

const save = () => {
  const externalLinks = [...new Set(links.value.map((link) => link.trim()).filter((link) => link !== ''))]
  loading.value = true
  editMasterGroup({ id: props.masterGroup.id, name: name.value.trim(), external_links: externalLinks })
    .then(() => {
      visible.value = false
      emit('edited')
    })
    .finally(() => (loading.value = false))
}
</script>

<style scoped>
.fields {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}
.input-list input {
  width: 400px;
  max-width: 100%;
}
</style>
