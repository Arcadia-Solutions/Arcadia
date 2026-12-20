<template>
  <span class="inline-flex align-items-center gap-1">
    <span v-if="releaseDate" class="white-space-nowrap">{{ releaseDate }} -</span>
    <EditionGroupIcons :editionGroup :followedByText="text !== ''" />
    <span>{{ text }}</span>
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { getEditionGroupAttributes } from '@/services/helpers'
import EditionGroupIcons from './EditionGroupIcons.vue'
import type { EditionGroupInfoLite } from '@/services/api-schema'

const props = defineProps<{
  editionGroup: EditionGroupInfoLite
}>()

// release_date isn't always mandatory
const releaseDate = computed(() => {
  const { release_date, release_date_only_year_known } = props.editionGroup
  return release_date && release_date_only_year_known ? release_date.substring(0, 4) : release_date
})

const text = computed(() => {
  const { name, distributor } = props.editionGroup
  const { record_label, catalogue_number, isbn_13, location } = getEditionGroupAttributes(props.editionGroup.details)
  return [name, distributor, record_label, catalogue_number, isbn_13, location].filter(Boolean).join(' / ')
})
</script>
