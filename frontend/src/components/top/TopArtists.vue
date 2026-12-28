<template>
  <TopContainer v-slot="{ item }" v-bind="props" :fetchTop="getTopArtists" :fetchTopOfCustomPeriod="getTopArtistsOfCustomPeriod" named>
    <RouterLink :to="`/artist/${item.id}`" class="artist">
      <LoadingImage :imageLink="item.picture" :fallback="defaultArtistPicture" alt="" noPreview class="picture" />
      <div class="name" :title="item.name">{{ item.name }}</div>
    </RouterLink>
  </TopContainer>
</template>

<script setup lang="ts">
import TopContainer from './TopContainer.vue'
import defaultArtistPicture from '@/assets/default_artist_picture'
import LoadingImage from '@/components/LoadingImage.vue'
import { getTopArtists, getTopArtistsOfCustomPeriod } from '@/services/api-schema'
import type { TopSelection } from '@/services/top'

const props = defineProps<TopSelection>()
</script>

<style scoped>
.artist {
  display: block;
}
.picture {
  width: 100%;
}
.picture :deep(img) {
  width: 100%;
}
/* on a single line, so that the rows keep the height of their skeleton */
.name {
  overflow: hidden;
  text-align: center;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
