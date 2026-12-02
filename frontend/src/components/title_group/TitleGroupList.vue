<template>
  <ContentContainer v-if="titleGroupPreview === 'cover-only'">
    <!-- row-gap-3 stands for the line of text under each real cover -->
    <div v-if="skeletonCount" class="title-groups-cover-only row-gap-3">
      <CoverSkeleton v-for="n in skeletonCount" :key="n" width="17%" />
    </div>
    <div v-else class="title-groups-cover-only">
      <TitleGroupPreviewCoverOnly v-for="title_group in titleGroups" :key="title_group.id" :titleGroup="title_group" />
    </div>
  </ContentContainer>
  <SkeletonList v-else-if="skeletonCount" :count="skeletonCount" :height="titleGroupPreviewSkeletonHeight" class="gap-1" />
  <template v-else>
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
import SkeletonList from '../SkeletonList.vue'
import CoverSkeleton from '@/components/CoverSkeleton.vue'
import TitleGroupPreviewCoverOnly from './TitleGroupPreviewCoverOnly.vue'
import LazyTitleGroupPreviewTable, { titleGroupPreviewSkeletonHeight } from './LazyTitleGroupPreviewTable.vue'

export type titleGroupPreviewMode = 'table' | 'cover-only'

defineProps<
  {
    showDeleteBtn?: boolean
    deleteBtnTooltip?: string
    /** Shows this many placeholders instead of the title groups while they load */
    skeletonCount?: number
  } & (
    { titleGroups: TitleGroupHierarchyLite[]; titleGroupPreview: 'table' | 'cover-only' } | { titleGroups: TitleGroupLite[]; titleGroupPreview: 'cover-only' }
  )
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
