<template>
  <span v-if="sortedBy !== 'edition'" class="inline-flex align-items-center gap-1">
    <EditionGroupIcons :editionGroup :followedByText="!!editionGroup.name" />
    <span v-if="editionGroup.name">{{ editionGroup.name }}</span>
    <span class="m-2">|</span>
  </span>

  <span class="font-bold" v-if="torrent.extras.length > 0">
    {{ t('torrent.extras.extras') }}
    (<span v-for="(item, itemIndex) in torrent.extras" :key="itemIndex">
      <span v-if="itemIndex > 0">, </span>
      <span class="font-bold">{{ t(`torrent.extras.${item}`) }}</span> </span
    >)
    <span class="slash"> / </span>
  </span>

  <span v-if="torrent.extra_text" class="font-bold">
    {{ torrent.extra_text }}
    <span class="slash"> / </span>
  </span>

  <template v-for="(part, key, partIndex) in computedSlug" :key="key">
    <template v-if="part.length > 0">
      <span class="slash" v-if="partIndex > 0"> / </span>
      <span v-for="(item, itemIndex) in part" :key="`${key}-${itemIndex}`">
        <span class="slash" v-if="itemIndex > 0"> / </span>
        <span :class="{ 'font-bold': key === 'features', warning: key === 'warnings' }">{{ item }}</span>
      </span>
    </template>
  </template>

  <span v-if="torrent.peer_status && !hidePeerStatus">
    <span class="slash"> / </span>
    <span
      :class="{
        'seeding-indicator': torrent.peer_status === 'seeding',
        'leeching-indicator': torrent.peer_status === 'leeching',
        'grabbed-indicator': torrent.peer_status === 'grabbed',
        'snatched-indicator': torrent.peer_status === 'snatched',
      }"
    >
      {{ t(`torrent.${torrent.peer_status}`) }}
    </span>
  </span>

  <template v-if="torrent.download_factor !== 100">
    <span class="slash"> / </span>
    <span class="up-down-factor" v-tooltip.top="t('torrent.download_factor_hint', [torrent.download_factor / 100])">
      <i class="pi pi-arrow-down" />
      x {{ torrent.download_factor / 100 }}
    </span>
  </template>
  <template v-if="torrent.upload_factor !== 100">
    <span class="slash"> / </span>
    <span class="up-down-factor" v-tooltip.top="t('torrent.upload_factor_hint', [torrent.upload_factor / 100])">
      <i class="pi pi-arrow-up" />
      x {{ torrent.upload_factor / 100 }}
    </span>
  </template>
</template>

<script lang="ts" setup>
import { useI18n } from 'vue-i18n'
import { computed } from 'vue'
import EditionGroupIcons from '@/components/edition_group/EditionGroupIcons.vue'
import type { EditionGroupInfoLite, TorrentHierarchyLite } from '@/services/api-schema'

const { t } = useI18n()

const props = defineProps<{
  torrent: TorrentHierarchyLite
  editionGroup: EditionGroupInfoLite
  sortedBy: string
  hidePeerStatus?: boolean
}>()

const computedSlug = computed(() => {
  const firstPart: string[] = []
  const features: string[] = []
  const releaseGroup: string[] = []
  const warnings: string[] = []

  const media = props.torrent.media
  if ('video_resolution' in media && media.video_resolution && props.sortedBy !== 'video_resolution') {
    firstPart.push(media.video_resolution === 'Other' ? `${media.video_resolution_other_x}x${media.video_resolution_other_y}` : media.video_resolution)
  }
  if ('video_codec' in media && media.video_codec) {
    firstPart.push(media.video_codec)
  }
  const audioCodec = 'audio_codec' in media ? media.audio_codec : null
  // the container of audio torrents is often the same as their codec (flac), it is only shown once
  if (props.torrent.container && audioCodec?.toLowerCase() !== props.torrent.container.toLowerCase()) {
    firstPart.push(props.torrent.container)
  }
  if (audioCodec && props.sortedBy !== 'audio_codec') {
    firstPart.push(audioCodec)
  }
  if ('audio_channels' in media && media.audio_channels) {
    firstPart.push(media.audio_channels)
  }
  if ('audio_bitrate_sampling' in media && media.audio_bitrate_sampling) {
    firstPart.push(media.audio_bitrate_sampling)
  }
  if ('version' in media && media.version) {
    firstPart.push(media.version)
  }
  if ('languages' in media) {
    if (media.languages.length === 1 && media.languages[0] !== 'English') {
      firstPart.push(media.languages[0])
    }
    if (media.languages.length > 1) {
      firstPart.push(t('torrent.multi_language'))
    }
  }

  if (props.torrent.features) {
    props.torrent.features.forEach((feature) => features.push(feature))
  }

  if (props.torrent.log_score != null) {
    features.push(t('torrent.rip_log_score', [props.torrent.log_score]))
  }

  if (props.torrent.release_group) {
    releaseGroup.push(props.torrent.release_group)
  }

  if (props.torrent.reports.length > 0) {
    warnings.push(t('general.reported'))
  }
  if (props.torrent.log_checksum === 'invalid' || props.torrent.log_checksum === 'missing') {
    warnings.push(t(`torrent.rip_log_checksum_${props.torrent.log_checksum}`))
  }
  if ('trumpable' in props.torrent && props.torrent.trumpable) {
    warnings.push(t('torrent.trumpable'))
  }

  // The order of these properties in the returned object will dictate their order in the rendered slug.
  return { firstPart, features, releaseGroup, warnings }
})
</script>

<style scoped>
.slash {
  font-weight: 300;
}
.seeding-indicator {
  color: var(--p-green-400);
}
.leeching-indicator {
  color: var(--p-orange-400);
}
.grabbed-indicator {
  color: var(--p-blue-400);
}
.snatched-indicator {
  color: var(--p-red-400);
}
.warning {
  color: var(--p-orange-400);
}
.up-down-factor {
  color: var(--p-green-400);
  i {
    font-size: 0.8em;
    margin-right: -0.25rem;
  }
}
</style>
