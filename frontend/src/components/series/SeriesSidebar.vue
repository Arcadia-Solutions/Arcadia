<template>
  <div class="flex flex-column gap-3">
    <LoadingImage :imageLink="series.covers[0]" :fallback="defaultCover" class="series-covers full-width" />
    <ContentContainer class="header-wrapper" container-title="Description">
      <div class="description">
        <BBCodeRenderer :content="series.description" />
      </div>
    </ContentContainer>
    <RelatedForumThreads :itemType="SiteHighlightItemType.Series" :itemId="series.id" v-model="relatedThreads" />
    <CatalogStats :titleGroupStats />
    <TitleGroupTagsAmounts :tags />
  </div>
</template>

<script setup lang="ts">
import defaultCover from '@/assets/default_cover'
import ContentContainer from '@/components/ContentContainer.vue'
import BBCodeRenderer from '@/components/community/BBCodeRenderer.vue'
import RelatedForumThreads from '@/components/forum/RelatedForumThreads.vue'
import CatalogStats from '@/components/stats/CatalogStats.vue'
import TitleGroupTagsAmounts from '@/components/title_group/TitleGroupTagsAmounts.vue'
import LoadingImage from '../LoadingImage.vue'
import { SiteHighlightItemType, type RelatedForumThread, type Series, type TitleGroupStatsResponse } from '@/services/api-schema'

defineProps<{
  series: Series
  tags: { [key: string]: number }
  titleGroupStats: TitleGroupStatsResponse
}>()

const relatedThreads = defineModel<RelatedForumThread[]>('relatedThreads')
</script>

<style>
#series-view .series-covers {
  width: 100%;
}
</style>
