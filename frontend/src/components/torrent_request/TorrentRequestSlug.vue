<template>
  <span>
    <!-- Edition information -->
    <span v-for="(item, itemIndex) in computedSecondSlug" :key="itemIndex">
      <span class="slash" v-if="itemIndex > 0"> / </span>
      <span>{{ item }}</span>
    </span>
    <span class="separator" v-if="computedSlug.some((part) => part.length > 0) && computedSecondSlug.length > 0"> | </span>
    <!-- Torrent information -->
    <template v-for="(part, partIndex) in computedSlug" :key="partIndex">
      <template v-if="part.length > 0">
        <span v-for="(item, itemIndex) in part" :key="itemIndex">
          <span class="slash" v-if="itemIndex > 0 || (partIndex > 0 && computedSlug[partIndex].length > 0)"> / </span>
          <span>{{ item }}</span>
        </span>
      </template>
    </template>
  </span>
</template>

<script lang="ts" setup>
import { useI18n } from 'vue-i18n'
import { computed } from 'vue'
import type { TorrentRequest } from '@/services/api-schema'

const { t } = useI18n()

const props = defineProps<{
  torrentRequest: TorrentRequest
}>()

function addIfPresent(arr: string[], value: string | string[] | undefined | null, specify_any: boolean, name?: string, prefix?: string) {
  if (value && (typeof value === 'string' || value.length > 0)) {
    arr.push(Array.isArray(value) ? value.join(', ') : value)
  } else if (specify_any && value && typeof value === 'object' && value.length === 0) {
    arr.push(t(`${prefix}.any_${name}`))
  }
}

const computedSlug = computed<string[][]>(() => {
  const firstPart: string[] = []
  const features: string[] = []
  const releaseGroup: string[] = []

  if (props.torrentRequest.book_format) {
    firstPart.push(props.torrentRequest.book_format)
  }
  const media = props.torrentRequest.media
  if ('video_resolution' in media) {
    if (media.video_resolution.includes('Other') && media.video_resolution_other_x && media.video_resolution_other_y) {
      firstPart.push(`${media.video_resolution_other_x}x${media.video_resolution_other_y}`)
    } else if (media.video_resolution.length > 0) {
      firstPart.push(media.video_resolution.join(', '))
    }
  }
  if ('video_codec' in media) {
    addIfPresent(firstPart, media.video_codec, false, 'video_codec', 'torrent')
  }
  // the container of music is usually the same as its codec (flac), only the codec is shown
  if (media.media_kind !== 'music') {
    addIfPresent(firstPart, props.torrentRequest.container, false, 'container', 'torrent')
  }
  if ('audio_codec' in media) {
    addIfPresent(firstPart, media.audio_codec, false, 'audio_codec', 'torrent')
  }
  if ('audio_channels' in media) {
    addIfPresent(firstPart, media.audio_channels, false, 'audio_channels', 'torrent')
  }
  if ('audio_bitrate_sampling' in media) {
    addIfPresent(firstPart, media.audio_bitrate_sampling, false, 'audio_bitrate_sampling', 'torrent')
  }
  if ('languages' in media) {
    if (media.languages.length === 1 && media.languages[0] !== 'English') {
      firstPart.push(media.languages[0])
    }
    if (media.languages.length > 1) {
      firstPart.push(t('torrent.multi_language'))
    }
  }

  if (props.torrentRequest.features) {
    props.torrentRequest.features.forEach((feature) => features.push(feature))
  }

  if (props.torrentRequest.release_group) {
    releaseGroup.push(props.torrentRequest.release_group)
  }

  return [firstPart, features, releaseGroup]
})

const computedSecondSlug = computed<string[]>(() => {
  const slug: string[] = []

  addIfPresent(slug, props.torrentRequest.edition_name, false, undefined, 'edition_group')
  addIfPresent(slug, props.torrentRequest.source, true, 'source', 'edition_group')

  return slug
})
</script>

<style scoped>
.slash {
  font-weight: 300;
}
.separator {
  margin: 0 0.25rem;
}
</style>
