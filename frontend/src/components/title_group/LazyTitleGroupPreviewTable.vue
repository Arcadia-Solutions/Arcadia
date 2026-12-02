<template>
  <div ref="containerRef">
    <Skeleton v-if="!visible" :height="titleGroupPreviewSkeletonHeight" borderRadius="10px" aria-hidden="true" />
    <TitleGroupPreviewTable v-else :title_group :hideSeriesName :showDeleteBtn :deleteBtnTooltip @delete="(titleGroupId) => emit('delete', titleGroupId)" />
  </div>
</template>

<script lang="ts">
// cover (7em wide, 2:3) plus the container paddings, the real previews can be taller with many torrents
export const titleGroupPreviewSkeletonHeight = 'calc(10.5em + 25px)'
</script>

<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount } from 'vue'
import { Skeleton } from 'primevue'
import TitleGroupPreviewTable from './TitleGroupPreviewTable.vue'
import type { TitleGroupHierarchyLite } from '@/services/api-schema'

defineProps<{
  title_group: TitleGroupHierarchyLite
  hideSeriesName?: boolean
  showDeleteBtn?: boolean
  deleteBtnTooltip?: string
}>()

const emit = defineEmits<{
  delete: [titleGroupId: number]
}>()

const containerRef = ref<HTMLElement>()
const visible = ref(false)
let observer: IntersectionObserver | undefined

onMounted(() => {
  if (!containerRef.value) return
  observer = new IntersectionObserver(
    ([entry]) => {
      if (entry.isIntersecting) {
        visible.value = true
        observer?.disconnect()
      }
    },
    { rootMargin: '200px' },
  )
  observer.observe(containerRef.value)
})

onBeforeUnmount(() => {
  observer?.disconnect()
})
</script>
