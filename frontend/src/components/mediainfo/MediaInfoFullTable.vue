<template>
  <pre class="mediainfo">{{ mediainfo }}</pre>
</template>

<script setup lang="ts">
defineProps<{
  mediainfo: string
}>()
</script>

<style scoped>
.mediainfo {
  white-space: pre-wrap;
  word-break: break-word;
  font-size: 0.8125rem;
  font-family: 'Courier New', Courier, monospace;
  max-height: 400px;
  overflow: auto;
}
</style>
