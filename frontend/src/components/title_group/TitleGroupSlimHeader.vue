<template>
  <div>
    <span v-if="titleGroup.platform">
      <component :is="linkTag" v-bind="linkProps(`/platform?name=${titleGroup.platform}`)" :class="{ prefix: true, bold }">
        {{ $t('title_group.platforms.' + titleGroup.platform) }}
      </component>
      -
    </span>
    <span v-if="series && series?.id && titleGroup.content_type !== 'movie' && !hideSeriesName">
      <component :is="linkTag" v-bind="linkProps(`/series/${series.id}`)" :class="{ prefix: true, bold }">{{ series.name }} </component>
      -
    </span>
    <template v-if="titleGroup.content_type !== 'tv_show'">
      <!-- if there are more than 2 artists, the backend can return a dummy artist instead of all of them, in the torrent search for example -->
      <span v-if="affiliatedArtists.length > 2 || (affiliatedArtists.length > 0 && affiliatedArtists[0].artist_id === 0)">
        <span :class="{ prefix: true, bold }">Various Artists</span>
        -
      </span>
      <span v-else-if="affiliatedArtists.length > 0">
        <template v-for="(artist, index) in affiliatedArtists" :key="artist.artist_id">
          <component :is="linkTag" v-bind="linkProps(`/artist/${artist.artist_id}`)" :class="{ prefix: true, bold }">
            {{ artist.name }}
          </component>
          <span v-if="index === 0 && affiliatedArtists.length === 2"> & </span>
        </template>
        -
      </span>
    </template>
    <RouterLink :class="{ 'title-group-name': true, bold }" v-if="nameLink" :to="`/title-group/${titleGroup.id}`">
      {{ titleGroup.name }}
    </RouterLink>
    <span :class="{ 'title-group-name': true, bold }" v-else>{{ titleGroup.name }}</span>
    <span class="year" v-if="titleGroup.original_release_date">({{ titleGroup.original_release_date.substring(0, 4) }})</span>
  </div>
</template>
<script setup lang="ts">
import { RouterLink } from 'vue-router'
import type { AffiliatedArtistLite, SeriesLite, TitleGroup, TitleGroupHeader, TitleGroupHierarchyLite, TitleGroupLite } from '@/services/api-schema'

const props = defineProps<{
  titleGroup: TitleGroup | TitleGroupLite | TitleGroupHierarchyLite | TitleGroupHeader
  series?: SeriesLite | null
  affiliatedArtists: AffiliatedArtistLite[]
  nameLink?: boolean
  bold?: boolean
  hideSeriesName?: boolean
  // renders the platform, series and artists as text, for a header that is itself inside a link
  plain?: boolean
}>()

const linkTag = props.plain ? 'span' : RouterLink
const linkProps = (to: string) => (props.plain ? {} : { to })
</script>
<style scoped>
.title-group-name {
  margin-right: 0.25rem;
}
</style>
