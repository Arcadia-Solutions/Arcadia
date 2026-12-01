<template>
  <div id="series-sidebar">
    <LoadingImage :imageLink="series.covers[0]" :fallback="defaultCover" class="series-covers full-width" />
    <ContentContainer class="header-wrapper" container-title="Description">
      <div class="description">
        <BBCodeRenderer :content="series.description" />
      </div>
    </ContentContainer>
    <RelatedForumThreads :itemType="SiteHighlightItemType.Series" :itemId="series.id" v-model="relatedThreads" />
    <CatalogStats :titleGroupStats />
  </div>
</template>

<script setup lang="ts">
import defaultCover from '@/assets/default_cover'
import ContentContainer from '@/components/ContentContainer.vue'
import BBCodeRenderer from '@/components/community/BBCodeRenderer.vue'
import RelatedForumThreads from '@/components/forum/RelatedForumThreads.vue'
import CatalogStats from '@/components/stats/CatalogStats.vue'
import LoadingImage from '../LoadingImage.vue'
import { SiteHighlightItemType, type RelatedForumThread, type Series, type TitleGroupStatsResponse } from '@/services/api-schema'

defineProps<{
  series: Series
  titleGroupStats: TitleGroupStatsResponse
}>()

const relatedThreads = defineModel<RelatedForumThread[]>('relatedThreads')
</script>

<style scoped>
#series-sidebar {
  display: flex;
  flex-direction: column;
}
.content-container {
  margin-top: 10px;
}
.catalog-stats {
  margin-top: 10px;
}
</style>
<style>
#series-view .series-covers {
  width: 100%;
}
</style>
