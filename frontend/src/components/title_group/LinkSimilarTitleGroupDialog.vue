<template>
  <Dialog :visible="visible" @update:visible="$emit('update:visible', $event)" modal :header="t('title_group.link_similar_title')" :style="{ width: '30em' }">
    <div class="fields">
      <TitleGroupLinkInput
        v-model="titleGroupIdToLink"
        :placeholder="t('title_group.search_title_to_link')"
        :contentType="null"
        :excludedIds="[titleGroupId, ...linkedTitleGroupIds]"
      />
      <InputText v-model="note" :placeholder="t('title_group.similar_title_note')" size="small" fluid />
      <div class="text-center">
        <Button :label="t('title_group.link_similar_title')" size="small" :loading :disabled="titleGroupIdToLink === null" @click="link" />
      </div>
    </div>
  </Dialog>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Button, Dialog, InputText } from 'primevue'
import TitleGroupLinkInput from './TitleGroupLinkInput.vue'
import { getTitleGroupInfoLite, linkSimilarTitleGroups, type SimilarTitleGroupLite } from '@/services/api-schema'
import { showToast } from '@/main'

const props = defineProps<{
  visible: boolean
  titleGroupId: number
  linkedTitleGroupIds: number[]
}>()

const emit = defineEmits<{
  'update:visible': [boolean]
  linked: [SimilarTitleGroupLite]
}>()

const { t } = useI18n()

const titleGroupIdToLink = ref<number | null>(null)
const note = ref('')
const loading = ref(false)

const link = () => {
  const id = titleGroupIdToLink.value
  if (id === null) return
  loading.value = true
  getTitleGroupInfoLite(id)
    .then((titleGroups) => {
      const titleGroup = titleGroups[0]
      if (!titleGroup) return
      return linkSimilarTitleGroups({
        group_1: props.titleGroupId,
        group_2: id,
        note: note.value || null,
      }).then(() => {
        showToast('Success', t('title_group.similar_title_linked'), 'success', 4000)
        emit('linked', {
          id: titleGroup.id,
          name: titleGroup.name,
          cover: titleGroup.covers[0] ?? null,
          note: note.value || null,
          original_release_date: titleGroup.original_release_date,
        })
        emit('update:visible', false)
        note.value = ''
      })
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
</style>
