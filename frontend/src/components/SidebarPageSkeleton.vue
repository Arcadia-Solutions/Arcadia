<template>
  <!-- same layout as the pages with a sidebar, mt-6 stands for the title bar -->
  <div class="with-sidebar" aria-hidden="true">
    <div class="mt-6">
      <slot />
    </div>
    <div class="sidebar flex flex-column gap-3">
      <slot name="sidebar">
        <CoverSkeleton />
        <SkeletonList :count="2" height="10rem" class="gap-3" />
      </slot>
    </div>
  </div>
</template>

<script setup lang="ts">
import CoverSkeleton from './CoverSkeleton.vue'
import SkeletonList from './SkeletonList.vue'
</script>
