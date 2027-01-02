<template>
  <ContentContainer :container-title="t('master_group.other_platforms')">
    <template #top-right>
      <div class="actions">
        <i class="pi pi-upload" v-tooltip.top="t('master_group.upload_other_platform')" @click="emit('uploadOtherPlatformClicked')" />
        <i v-if="canEditTitleGroup" class="pi pi-plus" v-tooltip.top="t('master_group.link_title_group')" @click="linkDialogVisible = true" />
        <i
          v-if="masterGroup && (masterGroup.created_by_id === userStore.id || userStore.permissions.includes('edit_title_group'))"
          class="pi pi-pen-to-square"
          v-tooltip.top="t('master_group.edit')"
          @click="editDialogVisible = true"
        />
        <i
          v-if="titleGroup.master_group_id && canEditTitleGroup"
          class="pi pi-times"
          v-tooltip.top="t('master_group.remove_title_group')"
          @click="confirmAction(t('master_group.confirm_remove_title_group'), removeTitleGroup)"
        />
      </div>
    </template>
    <div v-if="inSameMasterGroup.length > 0" class="platforms">
      <MasterGroupLink v-for="entry in inSameMasterGroup" :key="entry.id" :title_group="entry" />
    </div>
    <div v-else class="text-center">{{ t('master_group.no_other_platform') }}</div>

    <Dialog closeOnEscape modal :header="t('master_group.link_title_group')" v-model:visible="linkDialogVisible" :style="{ width: '30em' }">
      <div class="fields">
        <span>{{ t('master_group.link_title_group_explanation') }}</span>
        <TitleGroupLinkInput
          v-model="titleGroupIdToLink"
          :placeholder="t('master_group.search_title_group')"
          :contentType="ContentType.Software"
          :excludedIds="[titleGroup.id, ...inSameMasterGroup.map(({ id }) => id)]"
        />
        <div class="text-center">
          <Button :label="t('master_group.link_title_group')" size="small" :loading :disabled="titleGroupIdToLink === null" @click="link" />
        </div>
      </div>
    </Dialog>
    <EditMasterGroupDialog v-if="masterGroup" v-model:visible="editDialogVisible" :masterGroup @edited="emit('changed')" />
  </ContentContainer>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Button, Dialog } from 'primevue'
import ContentContainer from '../ContentContainer.vue'
import MasterGroupLink from '../MasterGroupLink.vue'
import EditMasterGroupDialog from './EditMasterGroupDialog.vue'
import TitleGroupLinkInput from './TitleGroupLinkInput.vue'
import { useConfirmAction } from '@/composables/useConfirmAction'
import {
  ContentType,
  linkTitleGroupsInMasterGroup,
  removeTitleGroupFromMasterGroup,
  type MasterGroup,
  type MasterGroupEntry,
  type TitleGroup,
} from '@/services/api-schema'
import { useUserStore } from '@/stores/user'

const props = defineProps<{
  titleGroup: TitleGroup
  masterGroup?: MasterGroup | null
  inSameMasterGroup: MasterGroupEntry[]
}>()

const emit = defineEmits<{
  changed: []
  uploadOtherPlatformClicked: []
}>()

const { t } = useI18n()
const confirmAction = useConfirmAction()
const userStore = useUserStore()

const canEditTitleGroup = computed(() => props.titleGroup.created_by_id === userStore.id || userStore.permissions.includes('edit_title_group'))

const loading = ref(false)
const linkDialogVisible = ref(false)
const editDialogVisible = ref(false)
const titleGroupIdToLink = ref<number | null>(null)

const link = () => {
  if (titleGroupIdToLink.value === null) return
  loading.value = true
  linkTitleGroupsInMasterGroup({ title_group_id: props.titleGroup.id, other_title_group_id: titleGroupIdToLink.value })
    .then(() => {
      linkDialogVisible.value = false
      emit('changed')
    })
    .finally(() => (loading.value = false))
}

const removeTitleGroup = () => {
  removeTitleGroupFromMasterGroup({ title_group_id: props.titleGroup.id }).then(() => emit('changed'))
}
</script>

<style scoped>
.actions {
  display: flex;
  gap: 0.5rem;
  i {
    cursor: pointer;
  }
}
.platforms {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.5rem;
}
.fields {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}
</style>
