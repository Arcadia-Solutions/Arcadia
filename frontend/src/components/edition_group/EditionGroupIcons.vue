<template>
  <template v-if="userStore.show_slug_icons">
    <i v-for="item in items" :key="item.label" v-bind="iconAttributes(item)" v-tooltip.top="item.label" />
  </template>
  <template v-else>
    <template v-for="(item, index) in items" :key="item.label">
      <span v-if="index > 0">/</span>
      <span :style="{ color: item.color }">{{ item.label }}</span>
    </template>
    <span v-if="followedByText && items.length > 0">/</span>
  </template>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { bookFormatIcons, getEditionGroupAttributes, iconAttributes, sourceIcons } from '@/services/helpers'
import { useUserStore } from '@/stores/user'
import type { EditionGroupInfoLite } from '@/services/api-schema'

const props = defineProps<{
  editionGroup: EditionGroupInfoLite
  // separates the source and format from the text after them when they are shown as text
  followedByText: boolean
}>()

const userStore = useUserStore()

const items = computed(() => {
  const { book_format } = getEditionGroupAttributes(props.editionGroup.details)
  return [
    ...(props.editionGroup.source ? [{ label: props.editionGroup.source, ...sourceIcons[props.editionGroup.source] }] : []),
    ...(book_format ? [{ label: book_format, ...bookFormatIcons[book_format] }] : []),
  ]
})
</script>
