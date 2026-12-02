<template>
  <div class="title-group-preview-cover-only">
    <RouterLink :to="`/title-group/${titleGroup.id}`">
      <Skeleton v-if="!coverLoaded" style="position: absolute; inset: 0" width="100%" height="100%" borderRadius="7px" />
      <img
        ref="cover"
        :class="{ 'cover-loading': !coverLoaded }"
        @load="coverLoaded = true"
        @error="coverLoaded = true"
        class="title-group-cover"
        :src="titleGroup.covers[0] ?? defaultCover"
        :loading="loading"
        :fetchpriority="priority ? 'high' : undefined"
        alt="Title Group Cover"
        @mouseenter="hoveredCoverTop = cover?.offsetTop ?? null"
        @mouseleave="hoveredCoverTop = null"
      />
    </RouterLink>
    <div v-if="hoveredCoverTop !== null" class="hover-card flex flex-column gap-2" :style="{ top: `${hoveredCoverTop}px` }">
      <TitleGroupSlimHeader :titleGroup :series="titleGroup.series" :affiliatedArtists="titleGroup.affiliated_artists" class="hover-header" />
      <TitleGroupTagsAndRatings :titleGroup />
    </div>
    <div v-if="showUploader && latestTorrent" class="latest-torrent-info">
      <TimeAgo :date="latestTorrent.created_at" />
      <span class="ml-1">
        {{ t('general.by') }}
        <UsernameEnriched :user="latestTorrent.created_by" />
      </span>
    </div>
  </div>
</template>
<script setup lang="ts">
import defaultCover from '@/assets/default_cover'
import TimeAgo from '@/components/TimeAgo.vue'
import type { TitleGroupHierarchyLite, TorrentHierarchyLite } from '@/services/api-schema'
import UsernameEnriched from '../user/UsernameEnriched.vue'
import TitleGroupSlimHeader from './TitleGroupSlimHeader.vue'
import TitleGroupTagsAndRatings from './TitleGroupTagsAndRatings.vue'
import Skeleton from 'primevue/skeleton'
import { computed, ref, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()

const props = withDefaults(
  defineProps<{
    titleGroup: TitleGroupHierarchyLite
    /** Shows when the latest torrent was uploaded and by whom under the cover */
    showUploader?: boolean
    /** Marks an above-the-fold cover so it loads with a high priority hint (used for the LCP image). */
    priority?: boolean
    /** Native `loading` mode. Above-the-fold rows should use `eager`; large grids default to `lazy`. */
    loading?: 'eager' | 'lazy'
  }>(),
  { loading: 'lazy' },
)

// Without a cover there is nothing to wait for (no load/error event would ever fire)
const coverLoaded = ref(!props.titleGroup.covers[0])
// Covers that are wider than 2:3 are vertically centered in their box, so the hover card is placed from the image's own top
const hoveredCoverTop = ref<number | null>(null)
const cover = useTemplateRef('cover')

const latestTorrent = computed(() =>
  props.titleGroup.edition_groups
    .flatMap((editionGroup) => editionGroup.torrents)
    .reduce<TorrentHierarchyLite | null>((latest, torrent) => (latest === null || torrent.created_at > latest.created_at ? torrent : latest), null),
)
</script>
<style scoped>
.hover-header {
  font-size: 1.2em;
}
.latest-torrent-info {
  text-align: center;
}
</style>
<style>
/* Reserve a 2:3 box so the row does not grow while covers load, covers with another ratio are
   centered in it without being cropped. */
.title-group-preview-cover-only > a {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  aspect-ratio: 2 / 3;
}
.title-group-preview-cover-only .title-group-cover {
  width: 100%;
  max-height: 100%;
  object-fit: contain;
  border-radius: 7px;
}
/* The image stays rendered (not display: none) while loading, otherwise lazy images never load */
.title-group-preview-cover-only .cover-loading {
  opacity: 0;
}
.title-group-preview-cover-only {
  position: relative;
}
/* pointer-events: none keeps it from catching the hover or clicks meant for the covers it overlaps */
.title-group-preview-cover-only .hover-card {
  position: absolute;
  left: 50%;
  transform: translate(-50%, calc(-100% - 0.5rem));
  z-index: 10;
  width: max-content;
  max-width: 25rem;
  padding: 0.75rem;
  border: 1px solid var(--color-border);
  border-radius: 10px;
  background-color: var(--color-background-secondary);
  pointer-events: none;
}
.title-group-preview-cover-only a:hover {
  background-color: transparent;
}
</style>
