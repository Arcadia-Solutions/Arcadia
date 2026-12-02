<template>
  <ContentContainer v-if="titleGroupPreview === 'cover-only'">
    <div class="title-groups-cover-only">
      <TitleGroupPreviewCoverOnly v-for="title_group in titleGroups" :key="title_group.id" :titleGroup="title_group" />
    </div>
  </ContentContainer>
  <template v-if="titleGroupPreview === 'table'">
    <LazyTitleGroupPreviewTable
      v-for="title_group in titleGroups"
      :key="title_group.id"
      :title_group="title_group as TitleGroupHierarchyLite"
      :showDeleteBtn
      :deleteBtnTooltip
      class="preview-table"
      @delete="(titleGroupId) => emit('delete', titleGroupId)"
    />
  </template>
</template>

<script setup lang="ts">
import type { TitleGroupHierarchyLite, TitleGroupLite } from '@/services/api-schema'
import ContentContainer from '../ContentContainer.vue'
import TitleGroupPreviewCoverOnly from './TitleGroupPreviewCoverOnly.vue'
import LazyTitleGroupPreviewTable from './LazyTitleGroupPreviewTable.vue'

export type titleGroupPreviewMode = 'table' | 'cover-only'

defineProps<
  | {
      titleGroups: TitleGroupHierarchyLite[]
      titleGroupPreview: 'table' | 'cover-only'
      showDeleteBtn?: boolean
      deleteBtnTooltip?: string
    }
  | {
      titleGroups: TitleGroupLite[]
      titleGroupPreview: 'cover-only'
      showDeleteBtn?: boolean
      deleteBtnTooltip?: string
    }
>()

const emit = defineEmits<{
  delete: [titleGroupId: number]
}>()
</script>
<style scoped>
.title-groups-cover-only {
  display: flex;
  align-items: center;
  justify-content: space-around;
  flex-wrap: wrap;
}
.preview-table {
  margin-bottom: 0.25rem;
}
</style>
