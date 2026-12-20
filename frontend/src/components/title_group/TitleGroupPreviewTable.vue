<template>
  <ContentContainer>
    <div class="title-group-preview-table">
      <!-- TODO : add tags and other potentially useful information -->
      <!-- TODO : clicking on a torrent should redirect to the title_group page
      edit the titlegrouptable component to have a prop that allows this -->
      <LoadingImage class="cover" :imageLink="title_group.covers[0]" :fallback="defaultCover" />
      <div class="right">
        <div class="title">
          <TitleGroupSlimHeader
            :hideSeriesName
            :titleGroup="title_group"
            :series="title_group.series"
            :affiliatedArtists="title_group.affiliated_artists"
            nameLink
          />
        </div>
        <TitleGroupTagsAndRatings :titleGroup="title_group" />
        <TitleGroupTable v-if="title_group.edition_groups.length" :title_group="title_group" :editionGroups="title_group.edition_groups" :preview="true" />
      </div>
      <div class="left">
        <i class="pi pi-trash cursor-pointer" v-if="showDeleteBtn" v-tooltip.top="deleteBtnTooltip" @click="emit('delete', title_group.id)" />
      </div>
    </div>
  </ContentContainer>
</template>
<script setup lang="ts">
import defaultCover from '@/assets/default_cover'
import TitleGroupTable from './TitleGroupTable.vue'
import ContentContainer from '../ContentContainer.vue'
import LoadingImage from '../LoadingImage.vue'
import type { TitleGroupHierarchyLite } from '@/services/api-schema'
import TitleGroupSlimHeader from './TitleGroupSlimHeader.vue'
import TitleGroupTagsAndRatings from './TitleGroupTagsAndRatings.vue'

defineProps<{
  title_group: TitleGroupHierarchyLite
  hideSeriesName?: boolean
  showDeleteBtn?: boolean
  deleteBtnTooltip?: string
}>()

const emit = defineEmits<{
  delete: [titleGroupId: number]
}>()
</script>
<style scoped>
.title-group-preview-table {
  display: flex;
  justify-content: center;
  align-items: start;
}
.right {
  flex: 1;
  min-width: 0;
}
.title {
  margin-top: -0.25rem;
  font-size: 1.4em;
}
/* on mobile, a small cover sits next to the title and tags, and the torrents take the full width below them */
@media (width < 768px) {
  .title-group-preview-table {
    display: grid;
    grid-template-columns: 4.5em minmax(0, 1fr) auto;
    grid-template-areas:
      'cover title delete'
      'cover tags delete'
      'table table table';
    column-gap: 0.5rem;
  }
  .right {
    display: contents;
  }
  .title {
    grid-area: title;
    font-size: 1.1em;
  }
  .right > :deep(.tags) {
    grid-area: tags;
  }
  .right > :deep(.title-group-table) {
    grid-area: table;
    margin-top: 0.5rem;
  }
  .left {
    grid-area: delete;
  }
}
</style>
<style>
.title-group-preview-table .cover {
  flex-shrink: 0;
  width: 7em;
  margin-right: 0.5rem;
}
.title-group-preview-table .cover,
.title-group-preview-table .cover .p-image {
  align-items: flex-start;
}
@media (width < 768px) {
  .title-group-preview-table .cover {
    grid-area: cover;
    width: auto;
    margin-right: 0;
  }
}
</style>
