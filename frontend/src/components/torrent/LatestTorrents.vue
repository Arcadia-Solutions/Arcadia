<template>
  <ContentContainer :containerTitle :containerTitleLink class="latest-torrents">
    <template #top-right>
      <slot name="top-right"></slot>
    </template>
    <!-- While loading, show one placeholder per cover (same 17% width and 2:3 ratio as the real
         covers) so this block does not push the content below it down once the data arrives. -->
    <div class="last-uploads" :class="{ 'with-uploader': showUploader }" v-if="loading" aria-hidden="true">
      <div class="title-group" v-for="n in 5" :key="n">
        <CoverSkeleton />
        <div class="info-placeholder">&nbsp;</div>
      </div>
    </div>
    <div class="last-uploads" :class="{ 'with-uploader': showUploader }" v-else-if="titleGroups.length > 0">
      <TitleGroupPreviewCoverOnly
        v-for="titleGroup in titleGroups"
        :key="titleGroup.id"
        :titleGroup="titleGroup"
        :showUploader
        :loading="priority ? 'eager' : 'lazy'"
        :priority="priority"
        class="title-group"
      />
    </div>
    <div v-else-if="props.type">
      {{ t(`user.no_${props.type}_explanation`) }}
    </div>
  </ContentContainer>
</template>

<script setup lang="ts">
import type { TitleGroupHierarchyLite } from '@/services/api-schema'
import ContentContainer from '../ContentContainer.vue'
import TitleGroupPreviewCoverOnly from '../title_group/TitleGroupPreviewCoverOnly.vue'
import CoverSkeleton from '@/components/CoverSkeleton.vue'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()

const props = defineProps<{
  titleGroups: TitleGroupHierarchyLite[]
  containerTitleLink: string
  containerTitle: string
  type?: 'snatches' | 'uploads'
  showUploader?: boolean
  loading?: boolean
  /** Above-the-fold hero row: load covers eagerly with a high priority hint (used for the LCP image). */
  priority?: boolean
}>()
</script>

<style>
.last-uploads {
  display: flex;
  justify-content: space-around;
  align-items: center;
  .title-group {
    margin: 0 0.25rem;
    /* long usernames break instead of widening the narrow covers past the row */
    min-width: 0;
    overflow-wrap: anywhere;
  }
}
.title-group {
  width: 17%;
}
</style>
<style scoped>
/* lets the hover card of the covers on the first row go past the container's top edge */
.latest-torrents.content-container {
  overflow: visible;
}
/* The real cover row keeps a constant height: reserve the same 3 lines of info text the real
   items use (timeAgo + "by <uploader>"), so the block never grows once the data arrives. */
.with-uploader .info-placeholder,
.with-uploader :deep(.latest-torrent-info) {
  min-height: 4.8em;
}
.info-placeholder {
  visibility: hidden;
}
</style>
