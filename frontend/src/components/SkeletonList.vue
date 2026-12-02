<template>
  <!-- spacing between the placeholders comes from a gap class set by the caller, to match the real list -->
  <div class="flex flex-column" aria-hidden="true">
    <Skeleton v-for="n in count" :key="n" :height borderRadius="10px" />
  </div>
</template>

<script setup lang="ts">
import Skeleton from 'primevue/skeleton'

defineProps<{
  count: number
  height: string
}>()
</script>
