<template>
  <div class="artist-sidebar">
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
    <ContentContainer v-if="sortedTags.length > 0" :container-title="t('general.tags')">
      <div class="tags">
        <span v-for="[name, count] in sortedTags" :key="name" class="tag">
          <RouterLink :to="{ path: '/torrents', query: { title_group_tags: name } }">{{ name }}</RouterLink>
          ({{ formatNumber(count) }})
        </span>
      </div>
    </ContentContainer>
    <RelatedForumThreads :itemType="SiteHighlightItemType.Artist" :itemId="artist.id" v-model="relatedThreads" />
  </div>
</template>
<script setup lang="ts">
import defaultArtistPicture from '@/assets/default_artist_picture'
import { computed } from 'vue'
import ContentContainer from '@/components/ContentContainer.vue'
import ExternalLink from '@/components/ExternalLink.vue'
import BBCodeRenderer from '@/components/community/BBCodeRenderer.vue'
import RelatedForumThreads from '@/components/forum/RelatedForumThreads.vue'
import CatalogStats from '@/components/stats/CatalogStats.vue'
import { useI18n } from 'vue-i18n'
import LoadingImage from '../LoadingImage.vue'
import { SiteHighlightItemType, type Artist, type RelatedForumThread, type TitleGroupStatsResponse } from '@/services/api-schema'
import { formatNumber, bytesToReadable } from '@/services/helpers'

const { t } = useI18n()

const props = defineProps<{
  artist: Artist
  tags: { [key: string]: number }
  titleGroupStats: TitleGroupStatsResponse
}>()

const relatedThreads = defineModel<RelatedForumThread[]>('relatedThreads')

const sortedTags = computed(() => Object.entries(props.tags).sort((a, b) => b[1] - a[1]))
</script>
<style scoped>
.artist-sidebar {
  display: flex;
  flex-direction: column;
  align-items: center;
}
.content-container {
  margin-top: 10px;
  width: 100%;
}
.catalog-stats {
  margin-top: 10px;
}
.description {
  max-height: 50vh;
  overflow-y: scroll;
}
.tags {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}
.external-links {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 5px;
}
.tag {
  background: var(--p-content-hover-background);
  padding: 2px 6px;
  border-radius: 4px;
}
</style>
<style>
.artist-sidebar .artist-pictures {
  width: 100%;
  aspect-ratio: 1;
}
</style>
