<template>
  <span class="user-rating">
    <template v-if="rating !== null">
      <img v-if="icon && !hideIcon" :src="icon.icon_url" alt="rating icon" class="icon" />
      <span>{{ Math.round(rating) }}%</span>
    </template>
    <span v-else class="no-rating">{{ t('title_group.no_ratings') }}</span>
  </span>
</template>
<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { getRatingIcon } from '@/services/helpers'

const props = defineProps<{
  rating: number | null
  hideIcon?: boolean
}>()

const { t } = useI18n()
const settings = usePublicArcadiaSettingsStore()

const icon = computed(() => getRatingIcon(settings.rating_icons, props.rating))
</script>
<style scoped>
.user-rating {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
}
.user-rating span {
  font-weight: inherit;
}
.icon {
  height: 1.2em;
}
.no-rating {
  opacity: 0.7;
}
</style>
