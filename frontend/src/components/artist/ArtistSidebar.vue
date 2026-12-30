<template>
  <div class="artist-sidebar flex flex-column gap-3">
    <LoadingImage class="artist-pictures full-width" :imageLink="artist.pictures[0]" :fallback="defaultArtistPicture" />
    <ContentContainer v-if="artist.description" :container-title="t('general.description')">
      <div class="description">
        <BBCodeRenderer :content="artist.description" />
      </div>
    </ContentContainer>
    <ContentContainer v-if="artist.aliases.length > 0" :container-title="t('general.alias', 2)">
      <div class="aliases">{{ artist.aliases.join(', ') }}</div>
    </ContentContainer>
    <ContentContainer v-if="artist.external_links.length > 0" :container-title="t('general.link', 2)">
      <div class="external-links">
        <ExternalLink v-for="link in artist.external_links" :key="link" :link="link" />
      </div>
    </ContentContainer>
    <ContentContainer :container-title="t('community.statistics')">
      <div>{{ t('artist.title_groups') }}: {{ formatNumber(artist.title_groups_amount) }}</div>
      <div>{{ t('edition_group.edition_group', 2) }}: {{ formatNumber(artist.edition_groups_amount) }}</div>
      <div>{{ t('statistics.torrents') }}: {{ formatNumber(artist.torrents_amount) }}</div>
      <div>{{ t('torrent.seeders') }}: {{ formatNumber(artist.seeders_amount) }}</div>
      <div>{{ t('torrent.leecher', 2) }}: {{ formatNumber(artist.leechers_amount) }}</div>
      <div>{{ t('user.snatches') }}: {{ formatNumber(artist.snatches_amount) }}</div>
      <div>{{ t('stats.total_size') }}: {{ bytesToReadable(artist.total_size) }}</div>
    </ContentContainer>
    <CatalogStats :titleGroupStats />
    <TitleGroupTagsAmounts :tags />
    <RelatedForumThreads :itemType="SiteHighlightItemType.Artist" :itemId="artist.id" v-model="relatedThreads" />
  </div>
</template>
<script setup lang="ts">
import defaultArtistPicture from '@/assets/default_artist_picture'
import ContentContainer from '@/components/ContentContainer.vue'
import ExternalLink from '@/components/ExternalLink.vue'
import BBCodeRenderer from '@/components/community/BBCodeRenderer.vue'
import RelatedForumThreads from '@/components/forum/RelatedForumThreads.vue'
import CatalogStats from '@/components/stats/CatalogStats.vue'
import TitleGroupTagsAmounts from '@/components/title_group/TitleGroupTagsAmounts.vue'
import { useI18n } from 'vue-i18n'
import LoadingImage from '../LoadingImage.vue'
import { SiteHighlightItemType, type Artist, type RelatedForumThread, type TitleGroupStatsResponse } from '@/services/api-schema'
import { formatNumber, bytesToReadable } from '@/services/helpers'

const { t } = useI18n()

defineProps<{
  artist: Artist
  tags: { [key: string]: number }
  titleGroupStats: TitleGroupStatsResponse
}>()

const relatedThreads = defineModel<RelatedForumThread[]>('relatedThreads')
</script>
<style scoped>
.description {
  max-height: 50vh;
  overflow-y: scroll;
}
.external-links {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.25rem;
}
</style>
<style>
.artist-sidebar .artist-pictures {
  width: 100%;
  aspect-ratio: 1;
}
</style>
