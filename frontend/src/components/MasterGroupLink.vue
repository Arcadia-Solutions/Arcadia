<template>
  <RouterLink v-tooltip.top="label" :to="`/title-group/${title_group.id}`">
    <img :src="`/logos/platforms/${title_group.platform ?? title_group.content_type}.svg`" :alt="label" />
  </RouterLink>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { MasterGroupEntry } from '@/services/api-schema'

const props = defineProps<{
  title_group: MasterGroupEntry
}>()

const { t } = useI18n()
const label = computed(() => (props.title_group.platform ? t(`title_group.platforms.${props.title_group.platform}`) : props.title_group.name))
</script>
<style scoped>
img {
  width: 30px;
  height: 30px;
  object-fit: contain;
}
a {
  background-color: transparent;
}
</style>
