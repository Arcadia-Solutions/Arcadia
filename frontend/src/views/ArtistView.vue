<template>
  <div v-if="artist && titleGroupStats" id="artist-view" class="with-sidebar">
    <div class="main">
      <ArtistSlimHeader
        class="slim-header"
        :artist
        v-model:isSubscribedToTitleGroups="isSubscribedToTitleGroups"
        @artistEdited="artist = $event"
        @artistDeleted="onArtistDeleted"
      />
      <TorrentSearchInputs ref="searchInputsRef" class="mb-2" :loading :initialForm :totalResults="totalItems" />
      <TitleGroupPreviewModeSelect />
      <PaginatedResults :totalItems :pageSize :totalPages :initialPage="initialForm.page" @changePage="searchInputsRef?.changePage($event.page)">
        <TitleGroupList :titleGroups :skeletonCount="loading ? pageSize : 0" />
      </PaginatedResults>
    </div>
    <ArtistSidebar :artist :tags :titleGroupStats v-model:relatedThreads="relatedThreads" class="sidebar" />
  </div>
  <SidebarPageSkeleton v-else>
    <TitleGroupList :titleGroups="[]" :skeletonCount="pageSize" />
  </SidebarPageSkeleton>
</template>

<script setup lang="ts">
import { config } from '@/config'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import SidebarPageSkeleton from '@/components/SidebarPageSkeleton.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import ArtistSidebar from '@/components/artist/ArtistSidebar.vue'
import TitleGroupList from '@/components/title_group/TitleGroupList.vue'
import TitleGroupPreviewModeSelect from '@/components/title_group/TitleGroupPreviewModeSelect.vue'
import ArtistSlimHeader from '@/components/artist/ArtistSlimHeader.vue'
import TorrentSearchInputs from '@/components/torrent/TorrentSearchInputs.vue'
import { getArtist, type Artist, type RelatedForumThread, type TitleGroupStatsResponse, TorrentSearchOrderByColumn } from '@/services/api-schema'
import { torrentSearchFromQuery, useTitleGroupSearch } from '@/composables/useTitleGroupSearch'

const route = useRoute()
const router = useRouter()

const artist = ref<Artist>()
const tags = ref<{ [key: string]: number }>({})
const titleGroupStats = ref<TitleGroupStatsResponse>()
const relatedThreads = ref<RelatedForumThread[]>([])
const isSubscribedToTitleGroups = ref(false)
const PAGE_SIZE = 50
const { titleGroups, totalItems, pageSize, loading, totalPages, search } = useTitleGroupSearch(PAGE_SIZE)
const searchInputsRef = ref<InstanceType<typeof TorrentSearchInputs>>()
const initialForm = computed(() =>
  torrentSearchFromQuery(route.query, { page_size: PAGE_SIZE, order_by_column: TorrentSearchOrderByColumn.TitleGroupOriginalReleaseDate }),
)
const siteName = config.site_name

const fetchArtist = () => {
  const id = parseInt(route.params.id.toString())

  getArtist(id).then((data) => {
    artist.value = data.artist
    tags.value = data.tags
    titleGroupStats.value = data.title_group_stats
    relatedThreads.value = data.related_threads ?? []
    isSubscribedToTitleGroups.value = data.is_subscribed_to_title_groups
    document.title = `${data.artist.name} - ${siteName}`
  })
}

const onArtistDeleted = () => {
  router.push('/artists')
}

// the route changes before this view is unmounted when navigating away from it, hence the route name checks
watch(
  () => route.params.id,
  () => {
    if (route.name === 'Artist') fetchArtist()
  },
  { immediate: true },
)
watch(
  [() => route.params.id, initialForm],
  ([id, form]) => {
    if (route.name === 'Artist') search({ ...form, artist_id: parseInt(id.toString()) })
  },
  { immediate: true },
)
</script>

<style scoped>
.main {
  width: 75%;
}
.sidebar {
  width: 25%;
}
</style>
