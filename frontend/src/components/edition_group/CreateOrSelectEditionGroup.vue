<template>
  <div id="select-edition-group" class="flex gap-2 align-items-center" v-if="action == 'select'">
    <FloatLabel class="select-edition">
      <Select
        v-model="selectedEditionGroup"
        @value-change="editionGroupSelected"
        inputId="edition_group"
        :options="titleGroupStore.edition_groups"
        size="small"
        class="select-existing-edition"
      >
        <template #value="slotProps">
          <span v-if="slotProps.value">{{ getEditionGroupSlug(slotProps.value) }}</span>
        </template>
        <template #option="slotProps">{{ getEditionGroupSlug(slotProps.option) }}</template>
      </Select>
      <label for="edition_group">{{ t('torrent.edition') }}</label>
    </FloatLabel>
    <span>{{ t('general.or') }}</span>
    <Button :label="t('edition_group.new_edition')" size="small" icon="pi pi-plus" @click="action = 'create'" />
  </div>
  <div v-if="action === 'create'">
    <CreateOrEditEditionGroup
      ref="createOrEditEditionGroupRef"
      :titleGroup="titleGroupStore"
      @validated="sendEditionGroup"
      :sending-edition-group="creatingEditionGroup"
    />
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import FloatLabel from 'primevue/floatlabel'
import Select from 'primevue/select'
import Button from 'primevue/button'
import { useTitleGroupStore } from '@/stores/titleGroup'
import CreateOrEditEditionGroup from './CreateOrEditEditionGroup.vue'
import { getEditionGroupSlug } from '@/services/helpers'
import { useI18n } from 'vue-i18n'
import { createEditionGroup, type EditionGroup, type EditionGroupInfoLite, type UserCreatedEditionGroup } from '@/services/api-schema'

const action = ref<'create' | 'select'>('select')

const titleGroupStore = useTitleGroupStore()
const selectedEditionGroup = ref<EditionGroupInfoLite | null>(null)
const creatingEditionGroup = ref(false)

const { t } = useI18n()
const createOrEditEditionGroupRef = ref<InstanceType<typeof CreateOrEditEditionGroup>>()

const emit = defineEmits<{
  done: [editionGroup: EditionGroupInfoLite]
}>()
const editionGroupSelected = () => {
  if (selectedEditionGroup.value) emit('done', selectedEditionGroup.value)
}
const sendEditionGroup = (editionGroupForm?: UserCreatedEditionGroup) => {
  creatingEditionGroup.value = true
  const formattededitionGroupForm: UserCreatedEditionGroup = JSON.parse(JSON.stringify(editionGroupForm))
  if (!formattededitionGroupForm) return
  // otherwise there is a json parse error, last char is "Z"
  // formattededitionGroupForm.release_date = formattededitionGroupForm.release_date.slice(0, -1)

  formattededitionGroupForm.additional_information = formattededitionGroupForm.additional_information
    ? Object.fromEntries(Object.entries(formattededitionGroupForm.additional_information).filter(([, value]) => value !== null && value !== ''))
    : {}
  formattededitionGroupForm.covers = formattededitionGroupForm.covers.filter((cover) => cover.trim() !== '')
  formattededitionGroupForm.external_links = formattededitionGroupForm.external_links.filter((link) => link.trim() !== '')
  formattededitionGroupForm.distributor = formattededitionGroupForm.distributor == '' ? null : formattededitionGroupForm.distributor

  createEditionGroup(formattededitionGroupForm)
    .then((data: EditionGroup) => {
      emit('done', data)
    })
    .finally(() => {
      creatingEditionGroup.value = false
    })
}

const updateEditionGroupForm = (form: UserCreatedEditionGroup) => {
  if (createOrEditEditionGroupRef.value) {
    createOrEditEditionGroupRef.value.updateEditionGroupForm(form)
  }
}

defineExpose({
  updateEditionGroupForm,
  action,
})
</script>
<style scoped>
.select-edition {
  margin-top: 0;
}
.select-existing-edition {
  width: 500px;
}
.validate-button {
  margin-top: 1rem;
}
</style>
