<template>
  <!-- Fixed size box (5em wide and 2:3 unless the caller overrides them) so the layout does not move
       while the image loads, images with another ratio are centered in it without being cropped. -->
  <div class="loading-image" :class="{ loading: !loaded }">
    <template v-if="imageLink">
      <Skeleton v-if="!loaded" class="image-skeleton" width="100%" height="100%" borderRadius="7px" />
      <img v-if="noPreview" :src="imageLink" :alt loading="lazy" @load="loaded = true" @error="loaded = true" />
      <ImagePreview v-else :imageLink :alt @load="loaded = true" @error="loaded = true" />
    </template>
    <img v-else :src="fallback" :alt />
  </div>
</template>
<script setup lang="ts">
import Skeleton from 'primevue/skeleton'
import { ref, watch } from 'vue'
import ImagePreview from './ImagePreview.vue'

const props = defineProps<{
  imageLink?: string | null
  fallback: string
  alt?: string
  /** Plain image, without the click to zoom preview */
  noPreview?: boolean
}>()

// Without an image there is nothing to wait for (no load/error event would ever fire)
const loaded = ref(!props.imageLink)
// Lists reuse the component for another entry (pagination, sorting), the previous image must not
// stay visible while the new one loads
watch(
  () => props.imageLink,
  (link) => (loaded.value = !link),
)
</script>
<style>
.loading-image {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 5em;
  aspect-ratio: 2 / 3;
  /* Fills the box so the image percentages below resolve against its size */
  .p-image {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    border-radius: 7px;
  }
  .image-skeleton {
    position: absolute;
    inset: 0;
  }
}
/* The image stays rendered (not display: none) while loading, otherwise lazy images never load */
.loading-image.loading .p-image,
.loading-image.loading > img {
  opacity: 0;
}
/* The box only reserves space while loading, then takes the image height so it spans the full width */
.loading-image.full-width:not(.loading) {
  aspect-ratio: auto;
  .p-image {
    position: static;
    width: 100%;
  }
  img {
    width: 100%;
  }
}
</style>
