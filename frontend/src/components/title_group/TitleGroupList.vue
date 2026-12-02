<template>
  <div v-if="titleGroupPreview === 'cover-only'" class="title-groups-cover-only">
    <template v-if="skeletonCount">
      <CoverSkeleton v-for="n in skeletonCount" :key="n" />
    </template>
    <template v-else>
      <TitleGroupPreviewCoverOnly v-for="title_group in titleGroups" :key="title_group.id" :titleGroup="title_group" />
    </template>
  </div>
  <SkeletonList v-else-if="skeletonCount" :count="skeletonCount" :height="titleGroupPreviewSkeletonHeight" class="gap-1" />
  <template v-else>
    <LazyTitleGroupPreviewTable
      v-for="title_group in titleGroups"
      :key="title_group.id"
      :title_group
      :showDeleteBtn
      :deleteBtnTooltip
      class="preview-table"
      @delete="(titleGroupId) => emit('delete', titleGroupId)"
    />
  </template>
</template>

<script setup lang="ts">
import type { TitleGroupHierarchyLite } from '@/services/api-schema'
import { titleGroupPreview } from './TitleGroupPreviewModeSelect.vue'
import SkeletonList from '../SkeletonList.vue'
import CoverSkeleton from '@/components/CoverSkeleton.vue'
import TitleGroupPreviewCoverOnly from './TitleGroupPreviewCoverOnly.vue'
import LazyTitleGroupPreviewTable, { titleGroupPreviewSkeletonHeight } from './LazyTitleGroupPreviewTable.vue'

defineProps<{
  titleGroups: TitleGroupHierarchyLite[]
  showDeleteBtn?: boolean
  deleteBtnTooltip?: string
  /** Shows this many placeholders instead of the title groups while they load */
  skeletonCount?: number
}>()

const emit = defineEmits<{
  delete: [titleGroupId: number]
}>()
</script>
<style scoped>
.title-groups-cover-only {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 1rem;
}
.preview-table {
  margin-bottom: 0.25rem;
}
</style>
