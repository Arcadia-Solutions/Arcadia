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
      <PaginatedResults :totalItems :pageSize :totalPages :initialPage="page" @changePage="goToPage($event.page)">
        <TitleGroupList :titleGroups :titleGroupPreview :skeletonCount="loading ? pageSize : 0" />
      </PaginatedResults>
    </div>
    <ArtistSidebar :artist :tags :titleGroupStats v-model:relatedThreads="relatedThreads" class="sidebar" />
  </div>
  <SidebarPageSkeleton v-else>
    <TitleGroupList :titleGroups="[]" :titleGroupPreview :skeletonCount="pageSize" />
  </SidebarPageSkeleton>
</template>

<script setup lang="ts">
import { config } from '@/config'
import { ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import SidebarPageSkeleton from '@/components/SidebarPageSkeleton.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import ArtistSidebar from '@/components/artist/ArtistSidebar.vue'
import TitleGroupList, { type titleGroupPreviewMode } from '@/components/title_group/TitleGroupList.vue'
import ArtistSlimHeader from '@/components/artist/ArtistSlimHeader.vue'
import {
  getArtist,
  type Artist,
  type RelatedForumThread,
  type TitleGroupStatsResponse,
  TorrentSearchOrderByColumn,
  OrderByDirection,
} from '@/services/api-schema'
import { useTitleGroupSearch } from '@/composables/useTitleGroupSearch'

const route = useRoute()
const router = useRouter()

const artist = ref<Artist>()
const tags = ref<{ [key: string]: number }>({})
const titleGroupStats = ref<TitleGroupStatsResponse>()
const relatedThreads = ref<RelatedForumThread[]>([])
const isSubscribedToTitleGroups = ref(false)
const titleGroupPreview = ref<titleGroupPreviewMode>('table')
const page = ref(1)
const { titleGroups, totalItems, pageSize, loading, totalPages, search } = useTitleGroupSearch(100)
const siteName = config.site_name

const searchTitleGroups = (artistId: number) => {
  search({
    artist_id: artistId,
    page: page.value,
    page_size: pageSize.value,
    title_group_include_empty_groups: false,
    order_by_column: TorrentSearchOrderByColumn.TitleGroupOriginalReleaseDate,
    order_by_direction: OrderByDirection.Desc,
  })
}

const goToPage = (newPage: number) => {
  page.value = newPage
  searchTitleGroups(parseInt(route.params.id.toString()))
}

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

  page.value = 1
  searchTitleGroups(id)
}

const onArtistDeleted = () => {
  router.push('/artists')
}

watch(() => route.params.id, fetchArtist, { immediate: true })
</script>

<style scoped>
.main {
  width: 75%;
}
.sidebar {
  width: 25%;
}
</style>
