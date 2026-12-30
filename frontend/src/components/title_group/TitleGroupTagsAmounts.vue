<template>
  <ContentContainer v-if="sortedTags.length > 0" :container-title="t('general.tags')">
    <div class="tags">
      <span v-for="[name, count] in sortedTags" :key="name" class="tag">
        <RouterLink :to="{ path: '/torrents', query: { title_group_tags: name } }">{{ name }}</RouterLink>
        ({{ formatNumber(count) }})
      </span>
    </div>
  </ContentContainer>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import ContentContainer from '@/components/ContentContainer.vue'
import { formatNumber } from '@/services/helpers'

const { t } = useI18n()

const props = defineProps<{
  /** The amount of title groups each tag is applied to */
  tags: { [key: string]: number }
}>()

const sortedTags = computed(() => Object.entries(props.tags).sort((a, b) => b[1] - a[1]))
</script>

<style scoped>
.tags {
  display: flex;
  flex-wrap: wrap;
  gap: 0.25rem;
}
.tag {
  background: var(--p-content-hover-background);
  padding: 2px 6px;
  border-radius: 4px;
}
</style>
