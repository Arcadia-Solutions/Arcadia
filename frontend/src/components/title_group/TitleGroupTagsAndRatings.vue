<template>
  <div class="tags">
    <span
      v-if="titleGroup.user_rating_average != null"
      v-tooltip.top="`${formatNumber(titleGroup.user_rating_count)} ${t('title_group.vote', titleGroup.user_rating_count)}`"
      class="rating"
    >
      <span v-if="publicArcadiaSettings.user_rating_label">{{ publicArcadiaSettings.user_rating_label }}:</span>
      <UserRatingDisplay :rating="titleGroup.user_rating_average" hideIcon />
    </span>
    <a
      v-for="rating in titleGroup.public_ratings"
      :key="rating.external_link"
      :href="rating.external_link"
      target="_blank"
      v-tooltip.top="`${publicRatingWebsite(rating.external_link).name}: ${formatNumber(rating.votes)} ${t('title_group.vote', rating.votes)}`"
      class="rating"
    >
      {{ publicRatingWebsite(rating.external_link).abbreviation }}:
      {{ rating.rating.toLocaleString(undefined, { maximumFractionDigits: 1 }) }}
    </a>
    <span>
      <template v-for="(tag, index) in titleGroup.tags" :key="tag">
        <RouterLink :to="{ path: '/torrents', query: { title_group_tags: tag } }" @click="scrollToTop">{{ tag }}</RouterLink>
        <template v-if="index < titleGroup.tags.length - 1">, </template>
      </template>
    </span>
  </div>
</template>
<script setup lang="ts">
import type { TitleGroupHierarchyLite } from '@/services/api-schema'
import UserRatingDisplay from './UserRatingDisplay.vue'
import { useI18n } from 'vue-i18n'
import { formatNumber } from '@/services/helpers'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { publicRatingWebsite } from '@/config'

defineProps<{
  titleGroup: TitleGroupHierarchyLite
}>()

const { t } = useI18n()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()

const scrollToTop = () => window.scrollTo({ top: 0, behavior: 'smooth' })
</script>
<style scoped>
.rating {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  padding: 1px 6px;
  background-color: var(--color-background-primary);
  border-radius: 4px;
  font-weight: bold;
  font-style: normal;
  white-space: nowrap;
}
.tags {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  font-size: 0.9em;
  font-style: italic;
}
</style>
