<template>
  <div class="flex flex-column gap-3">
    <Galleria
      v-if="title_group.covers.length"
      :value="title_group.covers"
      :numVisible="1"
      :circular="true"
      :showItemNavigators="false"
      :showThumbnails="false"
      :showIndicators="true"
      class="carousel"
    >
      <template #item="slotProps">
        <LoadingImage :imageLink="slotProps.item" :fallback="defaultCover" class="cover full-width" />
      </template>
    </Galleria>
    <LoadingImage v-else :fallback="defaultCover" class="cover full-width" />
    <ContentContainer :container-title="t('general.link', 2)">
      <div class="external-links links">
        <ExternalLink v-for="link in allExternalLinks(title_group)" :key="link" :link="link" />
      </div>
    </ContentContainer>
    <ContentContainer :container-title="t('artist.artist', 2)">
      <template v-if="editAffiliationBtns" #top-right><i class="pi pi-pen-to-square cursor-pointer" @click="emit('editAffiliatedArtistsClicked')" /></template>
      <template v-if="affiliatedArtists.length != 0">
        <div class="affiliated-artists">
          <AffiliatedArtist class="affiliated-artist" v-for="artist in affiliatedArtists" :key="artist.artist_id" :affiliated_artist="artist" />
        </div>
      </template>
      <div class="text-center" v-else>
        {{ t('artist.no_affiliated_artist_registered') }}
      </div>
    </ContentContainer>
    <ContentContainer :container-title="t('entity.entity', 2)" v-if="affiliatedEntities && affiliatedEntities?.length != 0">
      <!-- <template #top-right><i class="pi pi-pen-to-square cursor-pointer" @click="emit('editAffiliatedArtistsClicked')" /></template> -->
      <div class="affiliated-entities">
        <AffiliatedEntity class="affiliated-entity" v-for="entity in affiliatedEntities" :key="entity.entity_id" :affiliatedEntity="entity" />
      </div>
    </ContentContainer>
    <TitleGroupMasterGroup
      v-if="inSameMasterGroup && title_group.content_type === ContentType.Software"
      :titleGroup="title_group"
      :masterGroup
      :inSameMasterGroup
      @changed="emit('masterGroupChanged')"
      @uploadOtherPlatformClicked="emit('uploadOtherPlatformClicked')"
    />
    <ContentContainer :container-title="t('series.series')" v-if="series">
      <div class="series">
        <RouterLink :to="`/series/${series.id}`">
          {{ series.name }}
        </RouterLink>
        <i
          v-if="userStore.permissions.includes('remove_title_group_from_series')"
          class="pi pi-times"
          @click="confirmAction(t('title_group.remove_series'), removeSeries)"
          v-tooltip.top="t('title_group.remove_series')"
        />
      </div>
    </ContentContainer>
    <ContentContainer :container-title="t('general.alias', 2)" v-if="title_group.name_aliases.length > 0 && title_group.name_aliases[0] !== ''">
      <div class="aliases">
        <span v-for="(alias, index) in title_group.name_aliases" :key="alias"
          >{{ alias }}<span v-if="index !== title_group.name_aliases.length - 1">, </span></span
        >
      </div>
    </ContentContainer>
    <ContentContainer :container-title="t('general.tags')">
      <div class="tags" v-for="tag in title_group.tags" :key="tag">
        <RouterLink :to="{ path: '/torrents', query: { title_group_tags: tag } }">{{ tag }}</RouterLink>
        <i class="pi pi-times" @click="confirmAction(t('title_group.remove_tag'), () => removeTag(tag))" v-tooltip.top="t('title_group.remove_tag')" />
      </div>
      <div>
        <div class="mt-2">
          <TitleGroupTagSearchBar :hideTags="title_group.tags" :placeholder="t('title_group.add_tag')" @tag-selected="applyTag" />
        </div>
      </div>
    </ContentContainer>
    <RelatedForumThreads :itemType="SiteHighlightItemType.TitleGroup" :itemId="title_group.id" v-model="relatedThreads" />
  </div>
</template>
<script setup lang="ts">
import defaultCover from '@/assets/default_cover'
import { Galleria } from 'primevue'
import AffiliatedArtist from '@/components/artist/AffiliatedArtist.vue'
import ExternalLink from '@/components/ExternalLink.vue'
import ContentContainer from '../ContentContainer.vue'
import RelatedForumThreads from '@/components/forum/RelatedForumThreads.vue'
import { useI18n } from 'vue-i18n'
import { useConfirmAction } from '@/composables/useConfirmAction'
import AffiliatedEntity from '../artist/AffiliatedEntity.vue'
import LoadingImage from '../LoadingImage.vue'
import TitleGroupMasterGroup from './TitleGroupMasterGroup.vue'
import TitleGroupTagSearchBar from './TitleGroupTagSearchBar.vue'
import {
  applyTagToTitleGroup,
  ContentType,
  removeTitleGroupFromSeries,
  removeTagFromTitleGroup,
  SiteHighlightItemType,
  type AffiliatedArtistHierarchy,
  type AffiliatedEntityHierarchy,
  type RelatedForumThread,
  type SeriesLite,
  type TitleGroup,
  type TitleGroupTagLite,
  type MasterGroup,
  type MasterGroupEntry,
} from '@/services/api-schema'
import { useUserStore } from '@/stores/user'
import { allExternalLinks } from '@/services/helpers'

const { t } = useI18n()
const confirmAction = useConfirmAction()
const userStore = useUserStore()

const emit = defineEmits<{
  editAffiliatedArtistsClicked: []
  tagApplied: [string]
  tagRemoved: [string]
  seriesRemoved: []
  masterGroupChanged: []
  uploadOtherPlatformClicked: []
}>()

const props = defineProps<{
  title_group: TitleGroup
  masterGroup?: MasterGroup | null
  inSameMasterGroup?: MasterGroupEntry[]
  series?: SeriesLite | null
  affiliatedArtists: AffiliatedArtistHierarchy[]
  affiliatedEntities?: AffiliatedEntityHierarchy[]
  editAffiliationBtns?: boolean
}>()

const relatedThreads = defineModel<RelatedForumThread[]>('relatedThreads')

const applyTag = async (tag: TitleGroupTagLite) => {
  applyTagToTitleGroup({ tag_id: tag.id, title_group_id: props.title_group.id }).then(() => {
    emit('tagApplied', tag.name)
  })
}

const removeSeries = () => {
  if (!props.series) return
  removeTitleGroupFromSeries({ series_id: props.series.id, title_group_id: props.title_group.id }).then(() => {
    emit('seriesRemoved')
  })
}

const removeTag = async (tag_name: string) => {
  removeTagFromTitleGroup({ tag_name, title_group_id: props.title_group.id }).then(() => {
    emit('tagRemoved', tag_name)
  })
}
</script>
<style scoped>
.p-galleria {
  border: none;
  width: 100%;
}
.cover {
  width: 100%;
}
.affiliated-artists {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  max-height: 50em;
  overflow-y: scroll;
  .affiliated-artist {
    margin: 0 0.25rem;
    margin-bottom: 1rem;
  }
}
.links {
  a {
    margin: 0 0.25rem;
  }
}
.external-links {
  display: flex;
  justify-content: center;
  align-items: center;
}
.series,
.tags {
  display: flex;
  justify-content: space-between;
  align-items: center;
  width: 100%;
  i {
    width: 0.6em;
    cursor: pointer;
  }
}
</style>
