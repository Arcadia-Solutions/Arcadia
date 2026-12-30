<template>
  <div v-if="titleGroupAndAssociatedData" id="title-group-view" class="with-sidebar">
    <div class="main flex flex-column gap-3">
      <div>
        <TitleGroupSlimHeader
          bold
          :titleGroup="titleGroupAndAssociatedData.title_group"
          :series="titleGroupAndAssociatedData.series"
          :affiliatedArtists="titleGroupAndAssociatedData.affiliated_artists.map((artist) => ({ artist_id: artist.artist.id, name: artist.artist.name }))"
          class="slim-header title"
        />
        <div class="actions">
          <div>
            <i v-if="togglingTorrentSubscription" class="pi pi-hourglass" />
            <i
              v-else
              v-tooltip.top="t(`title_group.${titleGroupAndAssociatedData.is_subscribed_to_torrents ? 'un' : ''}subscribe_to_torrents`)"
              @click="toggleTorrentSubscription"
              :class="`pi pi-bell${titleGroupAndAssociatedData.is_subscribed_to_torrents ? '-slash' : ''}`"
            />
            <span class="icon-letter">T</span>
            <i v-if="togglingCommentSubscription" class="pi pi-hourglass" />
            <i
              v-else
              v-tooltip.top="t(`title_group.${titleGroupAndAssociatedData.is_subscribed_to_comments ? 'un' : ''}subscribe_to_comments`)"
              @click="toggleCommentSubscription"
              :class="`pi pi-bell${titleGroupAndAssociatedData.is_subscribed_to_comments ? '-slash' : ''}`"
            />
            <span class="icon-letter">C</span>
            <i v-if="removingBookmark" class="pi pi-hourglass" />
            <i
              v-else-if="titleGroupAndAssociatedData.bookmark_id"
              v-tooltip.top="t('general.unbookmark')"
              class="pi pi-bookmark slashed"
              @click="removeBookmark(titleGroupAndAssociatedData.bookmark_id)"
            />
            <i v-else v-tooltip.top="t('general.bookmark')" class="pi pi-bookmark" @click="bookmarkDialogVisible = true" />
          </div>
          <div>
            <i
              v-if="titleGroupAndAssociatedData.title_group.created_by_id === userStore.id || userStore.permissions.includes('edit_title_group')"
              v-tooltip.top="t('general.edit')"
              class="pi pi-pen-to-square"
              @click="editTitleGroupDialogVisible = true"
            />
            <i
              v-if="userStore.permissions.includes('delete_title_group')"
              v-tooltip.top="t('general.delete')"
              class="pi pi-trash"
              @click="deleteTitleGroupDialogVisible = true"
            />
            <i
              v-if="userStore.permissions.includes('merge_title_group') || userStore.id === titleGroupAndAssociatedData.title_group.created_by_id"
              v-tooltip.top="t('title_group.merge_title_group')"
              class="pi pi-arrow-down-left-and-arrow-up-right-to-center"
              @click="mergeTitleGroupDialogVisible = true"
            />
            <i @click="uploadTorrent" v-tooltip.top="t('torrent.add_format')" class="pi pi-upload" />
            <i @click="requestTorrent" v-tooltip.top="t('torrent.request_format')" class="pi pi-shopping-cart" />
            <i @click="addCollagesDialogVisible = true" v-tooltip.top="t('collage.add_collage_to_entry', 2)" class="pi pi-folder-plus" />
          </div>
          <FloatLabel class="sort-by-select" variant="on">
            <Select v-model="sortBy" inputId="sort_by" :options="selectableSortingOptions" class="select" size="small">
              <template #option="slotProps">
                <span>{{ t(`torrent.${slotProps.option}`) }}</span>
              </template>
              <template #value="slotProps">
                <span>{{ t(`torrent.${slotProps.value}`) }}</span>
              </template>
            </Select>
            <label for="sort_by">{{ t('general.sort_by') }}</label>
          </FloatLabel>
        </div>
        <TitleGroupTable
          :showActionBtns="true"
          :title_group="titleGroupAndAssociatedData.title_group"
          :editionGroups="titleGroupAndAssociatedData.edition_groups"
          :sortBy
          :preview="false"
          :seriesName="titleGroupAndAssociatedData.series?.name"
          @mediaAttributesChanged="refreshAndCompleteMissingAttributes"
          :artistNames="titleGroupAndAssociatedData.affiliated_artists.map((a) => a.artist.name)"
          @editionGroupDeleted="editionGroupDeleted"
        />
      </div>
      <ContentContainer :container-title="t('general.screenshots')" v-if="titleGroupAndAssociatedData.title_group.screenshots.length !== 0">
        <CustomGalleria :images="titleGroupAndAssociatedData.title_group.screenshots" />
      </ContentContainer>
      <Accordion v-if="titleGroupAndAssociatedData.collages.length != 0" value="0" class="dense-accordion">
        <AccordionPanel value="0">
          <AccordionHeader> {{ t('collage.collage', 2) }} ({{ titleGroupAndAssociatedData.collages.length }}) </AccordionHeader>
          <AccordionContent>
            <CollagesTable :collages="titleGroupAndAssociatedData.collages" addedBy />
          </AccordionContent>
        </AccordionPanel>
      </Accordion>
      <Accordion v-if="titleGroupAndAssociatedData.torrent_requests.length != 0" value="0" class="dense-accordion">
        <AccordionPanel value="0">
          <AccordionHeader> {{ t('torrent.requests') }} ({{ titleGroupAndAssociatedData.torrent_requests.length }}) </AccordionHeader>
          <AccordionContent>
            <TorrentRequestsTable :torrentRequests="titleGroupAndAssociatedData.torrent_requests" displayFilled />
          </AccordionContent>
        </AccordionPanel>
      </Accordion>
      <EmbeddedLinks
        v-if="Object.keys(titleGroupAndAssociatedData.title_group.trailers).length > 0"
        :links="titleGroupAndAssociatedData.title_group.trailers"
      />
      <ContentContainer :container-title="t('title_group.description')">
        <div class="title-group-description">
          <BBCodeRenderer :content="titleGroupAndAssociatedData.title_group.description" />
        </div>
        <div v-for="edition_group in titleGroupAndAssociatedData.edition_groups" :key="edition_group.id">
          <div v-if="edition_group.description" class="edition-description">
            <div class="edition-group-slug"><EditionGroupSlug :editionGroup="edition_group" /></div>
            <BBCodeRenderer :content="edition_group.description" />
          </div>
        </div>
      </ContentContainer>
      <TitleGroupRatings
        v-if="
          titleGroupAndAssociatedData.title_group.public_ratings.length > 0 ||
          titleGroupAndAssociatedData.title_group.user_rating_count > 0 ||
          userStore.permissions.includes('rate_title_groups') ||
          (userStore.permissions.includes('use_maintenance_tools') && allExternalLinks(titleGroupAndAssociatedData.title_group).some(isRatableLink))
        "
        :key="titleGroupAndAssociatedData.title_group.id"
        :titleGroupId="titleGroupAndAssociatedData.title_group.id"
        :publicRatings="titleGroupAndAssociatedData.title_group.public_ratings"
        :userRatingAverage="titleGroupAndAssociatedData.title_group.user_rating_average ?? null"
        :userRatingCount="titleGroupAndAssociatedData.title_group.user_rating_count"
        :ownRating="titleGroupAndAssociatedData.own_rating ?? null"
        :externalLinks="allExternalLinks(titleGroupAndAssociatedData.title_group)"
        @ownRatingSaved="ownRatingSaved"
        @ratingDeleted="ratingDeleted"
        @publicRatingsRefetched="titleGroupAndAssociatedData.title_group.public_ratings = $event"
      />
      <ContentContainer
        v-if="userStore.permissions.includes('link_similar_title_group') || titleGroupAndAssociatedData.similar_title_groups.length != 0"
        :container-title="t('title_group.similar_titles')"
        class="similar-titles"
      >
        <template #top-right>
          <i
            v-if="userStore.permissions.includes('link_similar_title_group')"
            class="pi pi-plus"
            v-tooltip.top="t('title_group.link_similar_title')"
            @click="linkSimilarTitleDialogVisible = true"
          />
        </template>
        <div v-if="titleGroupAndAssociatedData.similar_title_groups.length != 0" class="similar-titles-list">
          <div v-for="similar in titleGroupAndAssociatedData.similar_title_groups" :key="similar.id" class="similar-title">
            <RouterLink :to="`/title-group/${similar.id}`" v-tooltip.top="similarTitleTooltip(similar)">
              <LoadingImage noPreview :imageLink="similar.cover" :fallback="defaultCover" :alt="similar.name" class="similar-title-cover" />
            </RouterLink>
            <i
              v-if="userStore.permissions.includes('unlink_similar_title_group')"
              class="pi pi-times-circle unlink-icon"
              v-tooltip.top="t('title_group.unlink_similar_title')"
              @click="confirmAction(t('title_group.unlink_similar_title'), () => unlinkSimilarTitle(similar.id))"
            />
          </div>
        </div>
      </ContentContainer>
      <TitleGroupComments
        :comments="titleGroupAndAssociatedData.title_group_comments"
        :isSubscribedToComments="titleGroupAndAssociatedData.is_subscribed_to_comments"
        @newComment="newComment"
        @commentEdited="commentEdited"
        @commentDeleted="commentDeleted"
        @subscribed="titleGroupAndAssociatedData!.is_subscribed_to_comments = true"
      />
    </div>
    <div class="sidebar">
      <TitleGroupSidebar
        :title_group="titleGroupAndAssociatedData.title_group"
        :masterGroup="titleGroupAndAssociatedData.master_group"
        :inSameMasterGroup="titleGroupAndAssociatedData.in_same_master_group"
        :affiliatedArtists="titleGroupAndAssociatedData.affiliated_artists"
        :affiliatedEntities="titleGroupAndAssociatedData.affiliated_entities"
        :series="titleGroupAndAssociatedData.series"
        v-model:relatedThreads="titleGroupAndAssociatedData.related_threads"
        editAffiliationBtns
        @edit-affiliated-artists-clicked="editAffiliatedArtistsDialogVisible = true"
        @tag-applied="titleGroupAndAssociatedData.title_group.tags.push($event)"
        @tag-removed="titleGroupAndAssociatedData.title_group.tags = titleGroupAndAssociatedData.title_group.tags.filter((tag_name) => $event != tag_name)"
        @series-removed="titleGroupAndAssociatedData.series = { id: 0, name: '' }"
        @masterGroupChanged="fetchTitleGroup"
        @uploadOtherPlatformClicked="uploadOtherPlatform"
      />
    </div>
    <Dialog modal :header="t('title_group.edit_affiliated_artists')" v-model:visible="editAffiliatedArtistsDialogVisible">
      <EditArtistsModal
        :artists-affiliations="
          titleGroupAndAssociatedData.affiliated_artists.length === 0
            ? [{ artist_id: 0, nickname: null, roles: [], title_group_id: 0 }]
            : titleGroupAndAssociatedData.affiliated_artists
        "
        :content-type="titleGroupAndAssociatedData.title_group.content_type"
        :title-group-id="titleGroupAndAssociatedData.title_group.id"
        @cancelled="editAffiliatedArtistsDialogVisible = false"
        @done="affiliatedArtistsEdited"
      />
    </Dialog>
    <Dialog
      closeOnEscape
      modal
      :header="t('title_group.edit_title_group')"
      v-model:visible="editTitleGroupDialogVisible"
      :style="{ width: '60vw' }"
      :breakpoints="{ '767px': '100vw' }"
    >
      <CreateOrEditTitleGroup
        v-if="titleGroupAndAssociatedData"
        :initialTitleGroup="titleGroupAndAssociatedData.title_group"
        editMode
        @done="titleGroupEdited"
      />
    </Dialog>
    <Dialog
      modal
      :header="t('title_group.complete_missing_attributes')"
      v-model:visible="missingAttributesDialogVisible"
      @hide="titleGroupIdToCheckForMissingAttributes = null"
    >
      <CompleteMissingAttributesDialog
        v-if="torrentMissingAttributes"
        :torrent="torrentMissingAttributes.torrent"
        :editionGroupDetails="torrentMissingAttributes.editionGroupDetails"
        @completed="fetchTitleGroup"
      />
    </Dialog>
    <Dialog modal :header="t('collage.add_collage_to_entry', 2)" v-model:visible="addCollagesDialogVisible">
      <AddCollagesToEntryDialog :titleGroupId="titleGroupAndAssociatedData.title_group.id" @addedEntries="onCollagesAdded" />
    </Dialog>
    <LinkSimilarTitleGroupDialog
      v-model:visible="linkSimilarTitleDialogVisible"
      :titleGroupId="titleGroupAndAssociatedData.title_group.id"
      :linkedTitleGroupIds="titleGroupAndAssociatedData.similar_title_groups.map((s) => s.id)"
      @linked="similarTitleLinked"
    />
    <Dialog closeOnEscape modal :header="t('title_group.delete_title_group')" v-model:visible="deleteTitleGroupDialogVisible">
      <DeleteDialog
        :message="t('title_group.confirm_delete_title_group')"
        :action="() => deleteTitleGroup(titleGroupAndAssociatedData!.title_group.id)"
        :successMessage="t('title_group.title_group_deleted_success')"
        @deleted="titleGroupDeleted"
      />
    </Dialog>
    <Dialog closeOnEscape modal :header="t('title_group.merge_title_group')" v-model:visible="mergeTitleGroupDialogVisible">
      <MergeTitleGroupDialog :titleGroupId="titleGroupAndAssociatedData.title_group.id" :sourceData="titleGroupAndAssociatedData" @merged="titleGroupMerged" />
    </Dialog>
    <Dialog closeOnEscape modal :header="t('general.bookmark')" v-model:visible="bookmarkDialogVisible">
      <BookmarkTitleGroupDialog :titleGroupId="titleGroupAndAssociatedData.title_group.id" @bookmarked="titleGroupBookmarked" />
    </Dialog>
  </div>
  <SidebarPageSkeleton v-else>
    <SkeletonList :count="3" height="12rem" class="gap-3" />
  </SidebarPageSkeleton>
</template>

<script setup lang="ts">
import defaultCover from '@/assets/default_cover'
import LoadingImage from '@/components/LoadingImage.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import SidebarPageSkeleton from '@/components/SidebarPageSkeleton.vue'
import { config, isRatableLink } from '@/config'
import { computed, defineAsyncComponent, onBeforeUnmount, ref, watch } from 'vue'
import { useUserStore } from '@/stores/user'
import BBCodeRenderer from '@/components/community/BBCodeRenderer.vue'
import TitleGroupComments from '@/components/title_group/TitleGroupComments.vue'
import TitleGroupSidebar from '@/components/title_group/TitleGroupSidebar.vue'
import ContentContainer from '@/components/ContentContainer.vue'
import TitleGroupTable from '@/components/title_group/TitleGroupTable.vue'
import TorrentRequestsTable from '@/components/torrent_request/TorrentRequestsTable.vue'
import Accordion from 'primevue/accordion'
import AccordionPanel from 'primevue/accordionpanel'
import AccordionHeader from 'primevue/accordionheader'
import AccordionContent from 'primevue/accordioncontent'
import TitleGroupSlimHeader from '@/components/title_group/TitleGroupSlimHeader.vue'
import { useTitleGroupStore } from '@/stores/titleGroup'
import TitleGroupRatings from '@/components/title_group/TitleGroupRatings.vue'
import FloatLabel from 'primevue/floatlabel'
import Select from 'primevue/select'
const CustomGalleria = defineAsyncComponent(() => import('@/components/CustomGalleria.vue'))
import { useRoute, useRouter } from 'vue-router'
import { allExternalLinks, isTorrentMissingAttributes } from '@/services/helpers'
import EditionGroupSlug from '@/components/edition_group/EditionGroupSlug.vue'
import { useI18n } from 'vue-i18n'
import { useConfirmAction } from '@/composables/useConfirmAction'
import { showToast } from '@/main'
const EditArtistsModal = defineAsyncComponent(() => import('@/components/artist/EditArtistsModal.vue'))
import { Dialog } from 'primevue'
const EmbeddedLinks = defineAsyncComponent(() => import('@/components/title_group/EmbeddedLinks.vue'))
const CreateOrEditTitleGroup = defineAsyncComponent(() => import('@/components/title_group/CreateOrEditTitleGroup.vue'))
import { useEditionGroupStore } from '@/stores/editionGroup'
const AddCollagesToEntryDialog = defineAsyncComponent(() => import('@/components/collage/AddCollagesToEntryDialog.vue'))
const CollagesTable = defineAsyncComponent(() => import('@/components/collage/CollagesTable.vue'))
const LinkSimilarTitleGroupDialog = defineAsyncComponent(() => import('@/components/title_group/LinkSimilarTitleGroupDialog.vue'))
const DeleteDialog = defineAsyncComponent(() => import('@/components/DeleteDialog.vue'))
const MergeTitleGroupDialog = defineAsyncComponent(() => import('@/components/title_group/MergeTitleGroupDialog.vue'))
const CompleteMissingAttributesDialog = defineAsyncComponent(() => import('@/components/title_group/CompleteMissingAttributesDialog.vue'))
const BookmarkTitleGroupDialog = defineAsyncComponent(() => import('@/components/title_group/BookmarkTitleGroupDialog.vue'))
import {
  createTitleGroupCommentsSubscription,
  createTitleGroupTorrentsSubscription,
  deleteTitleGroup,
  getTitleGroup,
  removeTitleGroupBookmark,
  removeTitleGroupCommentsSubscription,
  removeTitleGroupTorrentsSubscription,
  unlinkSimilarTitleGroups,
  type AffiliatedArtistHierarchy,
  type SimilarTitleGroupLite,
  type TitleGroupCollage,
  type EditedTitleGroupComment,
  type TitleGroup,
  type TitleGroupAndAssociatedData,
  type TitleGroupBookmark,
  type TitleGroupCommentHierarchy,
  type TitleGroupRating,
  type TitleGroupRatingHierarchy,
} from '@/services/api-schema'

const router = useRouter()
const route = useRoute()
const { t } = useI18n()
const confirmAction = useConfirmAction()

const editAffiliatedArtistsDialogVisible = ref(false)
const addCollagesDialogVisible = ref(false)
const linkSimilarTitleDialogVisible = ref(false)
const deleteTitleGroupDialogVisible = ref(false)
const mergeTitleGroupDialogVisible = ref(false)
const bookmarkDialogVisible = ref(false)
const userStore = useUserStore()
const titleGroupStore = useTitleGroupStore()
const editTitleGroupDialogVisible = ref(false)

// TODO: add by extras
const selectableSortingOptions = ['edition', 'size', 'seeders', 'times_completed', 'created_at']

const titleGroupAndAssociatedData = ref<TitleGroupAndAssociatedData>()
const sortBy = ref('edition')
const togglingTorrentSubscription = ref(false)
const togglingCommentSubscription = ref(false)
const removingBookmark = ref(false)
const siteName = config.site_name

const commentEdited = (editedComment: EditedTitleGroupComment, commentId: number) => {
  if (!titleGroupAndAssociatedData.value) return
  const index = titleGroupAndAssociatedData.value.title_group_comments.findIndex((comment) => comment.id === commentId)
  if (index !== -1) {
    titleGroupAndAssociatedData.value.title_group_comments[index] = { ...titleGroupAndAssociatedData.value.title_group_comments[index], ...editedComment }
    showToast('', t('title_group.comment_edited_success'), 'success', 2000)
  }
}

const onCollagesAdded = (addedTo: TitleGroupCollage[]) => {
  addCollagesDialogVisible.value = false
  titleGroupAndAssociatedData.value!.collages.push(...addedTo)
}

// after a change of content type or media kind, the user is asked for the attributes it made required in the title group it changed
const titleGroupIdToCheckForMissingAttributes = ref<number | null>(null)
const missingAttributesDialogVisible = ref(false)
// only the torrents the current user can edit are completed
const torrentMissingAttributes = computed(() => {
  for (const editionGroup of titleGroupAndAssociatedData.value?.edition_groups ?? []) {
    const torrent = editionGroup.torrents.find(
      (torrent) => (torrent.created_by?.id === userStore.id || userStore.permissions.includes('edit_torrent')) && isTorrentMissingAttributes(torrent),
    )
    if (torrent) return { torrent, editionGroupDetails: editionGroup.details }
  }
  return undefined
})
const refreshAndCompleteMissingAttributes = () => {
  titleGroupIdToCheckForMissingAttributes.value = parseInt(route.params.id.toString())
  fetchTitleGroup()
}

// only the response of the latest fetch is used, none is after leaving the page
let latestFetchId = 0

const fetchTitleGroup = () => {
  const fetchId = ++latestFetchId
  getTitleGroup(parseInt(route.params.id.toString())).then((data) => {
    if (fetchId !== latestFetchId) return
    titleGroupAndAssociatedData.value = data
    missingAttributesDialogVisible.value = titleGroupIdToCheckForMissingAttributes.value === data.title_group.id && torrentMissingAttributes.value !== undefined

    // the torrents can be sorted by the media attributes they have
    const torrents = data.edition_groups.flatMap((editionGroup) => editionGroup.torrents)
    const torrentsHaveAttribute = (attribute: string) => torrents.some((torrent) => attribute in torrent.media)

    // add audio_codec to sorting options
    const audioCodecInSortingOptions = selectableSortingOptions.includes('audio_codec')
    const torrentsHaveAudioCodec = torrentsHaveAttribute('audio_codec')
    if (torrentsHaveAudioCodec && !audioCodecInSortingOptions) selectableSortingOptions.unshift('audio_codec')
    else if (!torrentsHaveAudioCodec && audioCodecInSortingOptions) selectableSortingOptions.splice(selectableSortingOptions.indexOf('audio_codec'), 1)

    // add video_resolution to sorting options
    const resolutionInSortingOptions = selectableSortingOptions.includes('video_resolution')
    const torrentsHaveResolution = torrentsHaveAttribute('video_resolution')
    if (torrentsHaveResolution && !resolutionInSortingOptions) selectableSortingOptions.unshift('video_resolution')
    else if (!torrentsHaveResolution && resolutionInSortingOptions) selectableSortingOptions.splice(selectableSortingOptions.indexOf('video_resolution'), 1)
    if (!selectableSortingOptions.includes(sortBy.value)) sortBy.value = 'edition'
    /*
      For series, the title group name just holds the season name (i.e. 'Season 1')
      so we want to show the series name itself in the document title as well.
    */
    document.title = titleGroupAndAssociatedData.value.series
      ? `${titleGroupAndAssociatedData.value.title_group.name} (${titleGroupAndAssociatedData.value.series.name}) - ${siteName}`
      : `${titleGroupAndAssociatedData.value.title_group.name} - ${siteName}`

    populateTitleGroupStore()
  })
}

// not done in a route leave guard, as the navigation can still be cancelled after it, i.e. to keep an unsaved comment
onBeforeUnmount(() => {
  latestFetchId++
  // the route is already the one of the next page. The upload page skips the creation of the title group when the store
  // holds one, which is not wanted for another platform
  const nextPageUsesTitleGroup = (route.name === 'UploadTorrent' && !route.query.other_platform_of) || route.name === 'NewTorrentRequest'
  if (!nextPageUsesTitleGroup) {
    titleGroupStore.$reset()
    useEditionGroupStore().$reset()
  }
})

const populateTitleGroupStore = () => {
  if (titleGroupAndAssociatedData.value) {
    titleGroupStore.id = titleGroupAndAssociatedData.value.title_group.id
    titleGroupStore.original_release_date = titleGroupAndAssociatedData.value.title_group.original_release_date
    titleGroupStore.original_release_date_only_year_known = titleGroupAndAssociatedData.value.title_group.original_release_date_only_year_known
    titleGroupStore.name = titleGroupAndAssociatedData.value.title_group.name
    titleGroupStore.edition_groups = titleGroupAndAssociatedData.value.edition_groups
    titleGroupStore.content_type = titleGroupAndAssociatedData.value.title_group.content_type
  }
}

const uploadTorrent = () => {
  router.push({ path: '/upload' })
}

const uploadOtherPlatform = () => {
  router.push({ path: '/upload', query: { other_platform_of: route.params.id } })
}

const requestTorrent = () => {
  router.push({ path: '/new-torrent-request' })
}

const toggleTorrentSubscription = () => {
  const titleGroupData = titleGroupAndAssociatedData.value
  if (titleGroupData) {
    togglingTorrentSubscription.value = true
    const titleGroupId = parseInt(route.params.id.toString())
    ;(titleGroupData.is_subscribed_to_torrents ? removeTitleGroupTorrentsSubscription(titleGroupId) : createTitleGroupTorrentsSubscription(titleGroupId))
      .then(() => {
        titleGroupData.is_subscribed_to_torrents = !titleGroupData.is_subscribed_to_torrents
        showToast(
          'Success',
          t(`title_group.${titleGroupData.is_subscribed_to_torrents ? 'subscription_successful' : 'unsubscription_successful'}`),
          'success',
          3000,
        )
      })
      .finally(() => {
        togglingTorrentSubscription.value = false
      })
  }
}
const toggleCommentSubscription = () => {
  const titleGroupData = titleGroupAndAssociatedData.value
  if (titleGroupData) {
    togglingCommentSubscription.value = true
    const titleGroupId = parseInt(route.params.id.toString())
    ;(titleGroupData.is_subscribed_to_comments ? removeTitleGroupCommentsSubscription(titleGroupId) : createTitleGroupCommentsSubscription(titleGroupId))
      .then(() => {
        titleGroupData.is_subscribed_to_comments = !titleGroupData.is_subscribed_to_comments
        showToast(
          'Success',
          t(`title_group.${titleGroupData.is_subscribed_to_comments ? 'subscription_successful' : 'unsubscription_successful'}`),
          'success',
          3000,
        )
      })
      .finally(() => {
        togglingCommentSubscription.value = false
      })
  }
}

const newComment = (comment: TitleGroupCommentHierarchy) => {
  titleGroupAndAssociatedData.value?.title_group_comments.push(comment)
}

const commentDeleted = (commentId: number) => {
  if (!titleGroupAndAssociatedData.value) return
  titleGroupAndAssociatedData.value.title_group_comments = titleGroupAndAssociatedData.value.title_group_comments.filter((comment) => comment.id !== commentId)
}

// the ratings dialog is filtered and paginated, so the aggregates are updated from the changed rating alone
const updateUserRating = (userId: number, oldRating: number | null, newRating: number | null) => {
  if (!titleGroupAndAssociatedData.value) return
  const titleGroup = titleGroupAndAssociatedData.value.title_group
  const ratingSum = (titleGroup.user_rating_average ?? 0) * titleGroup.user_rating_count - (oldRating ?? 0) + (newRating ?? 0)
  titleGroup.user_rating_count += Number(newRating !== null) - Number(oldRating !== null)
  titleGroup.user_rating_average = titleGroup.user_rating_count === 0 ? null : ratingSum / titleGroup.user_rating_count
  titleGroupAndAssociatedData.value.title_group_comments
    .filter((comment) => comment.created_by.id === userId)
    .forEach((comment) => (comment.author_rating = newRating))
}

const ownRatingSaved = (rating: TitleGroupRating) => {
  if (!titleGroupAndAssociatedData.value) return
  updateUserRating(rating.user_id, titleGroupAndAssociatedData.value.own_rating?.rating ?? null, rating.rating)
  titleGroupAndAssociatedData.value.own_rating = rating
}

const ratingDeleted = (rating: TitleGroupRatingHierarchy) => {
  if (!titleGroupAndAssociatedData.value) return
  updateUserRating(rating.created_by.id, rating.rating, null)
  if (rating.created_by.id === userStore.id) titleGroupAndAssociatedData.value.own_rating = null
}

const affiliatedArtistsEdited = (newAffiliatedArtists: AffiliatedArtistHierarchy[], removedAffiliatedArtistsIds: number[]) => {
  if (titleGroupAndAssociatedData.value) {
    titleGroupAndAssociatedData.value.affiliated_artists = titleGroupAndAssociatedData.value.affiliated_artists.filter((aa: AffiliatedArtistHierarchy) => {
      // removedAffiliatedArtistsIds.indexOf(aa.id) === -1
      // return aa
      return !removedAffiliatedArtistsIds.includes(aa.id)
    })
    titleGroupAndAssociatedData.value.affiliated_artists = titleGroupAndAssociatedData.value.affiliated_artists.concat(newAffiliatedArtists)
  }
  editAffiliatedArtistsDialogVisible.value = false
}

const titleGroupEdited = (updatedTitleGroup: TitleGroup) => {
  const contentTypeChanged = titleGroupAndAssociatedData.value?.title_group.content_type !== updatedTitleGroup.content_type
  if (titleGroupAndAssociatedData.value) {
    titleGroupAndAssociatedData.value.title_group = { ...titleGroupAndAssociatedData.value.title_group, ...updatedTitleGroup }
  }
  editTitleGroupDialogVisible.value = false
  if (contentTypeChanged) {
    refreshAndCompleteMissingAttributes()
  }
}

const editionGroupDeleted = (editionGroupId: number) => {
  if (titleGroupAndAssociatedData.value) {
    titleGroupAndAssociatedData.value.edition_groups = titleGroupAndAssociatedData.value.edition_groups.filter((eg) => eg.id !== editionGroupId)
  }
}

const titleGroupDeleted = () => {
  deleteTitleGroupDialogVisible.value = false
  router.push({ path: '/' })
}

const titleGroupBookmarked = (bookmark: TitleGroupBookmark) => {
  if (titleGroupAndAssociatedData.value) {
    titleGroupAndAssociatedData.value.bookmark_id = bookmark.id
  }
  bookmarkDialogVisible.value = false
  showToast('', t('title_group.bookmarked_successfully'), 'success', 2000)
}

const removeBookmark = (bookmarkId: number) => {
  removingBookmark.value = true
  removeTitleGroupBookmark(bookmarkId)
    .then(() => {
      if (titleGroupAndAssociatedData.value) {
        titleGroupAndAssociatedData.value.bookmark_id = null
      }
      showToast('', t('title_group.unbookmarked_successfully'), 'success', 2000)
    })
    .finally(() => {
      removingBookmark.value = false
    })
}

const similarTitleTooltip = (similar: SimilarTitleGroupLite) => {
  let tooltip = similar.name
  if (similar.original_release_date) {
    tooltip += ` (${similar.original_release_date.substring(0, 4)})`
  }
  if (similar.note) {
    tooltip += `\n\n${t('collage.note')}: ${similar.note}`
  }
  return tooltip
}

const similarTitleLinked = (similar: SimilarTitleGroupLite) => {
  titleGroupAndAssociatedData.value?.similar_title_groups.push(similar)
}

const unlinkSimilarTitle = (similarId: number) => {
  if (!titleGroupAndAssociatedData.value) return
  const titleGroupId = titleGroupAndAssociatedData.value.title_group.id
  unlinkSimilarTitleGroups({ group_1: titleGroupId, group_2: similarId, note: null }).then(() => {
    if (!titleGroupAndAssociatedData.value) return
    titleGroupAndAssociatedData.value.similar_title_groups = titleGroupAndAssociatedData.value.similar_title_groups.filter((s) => s.id !== similarId)
    showToast('Success', t('title_group.similar_title_unlinked'), 'success', 4000)
  })
}

const titleGroupMerged = (targetId: number) => {
  mergeTitleGroupDialogVisible.value = false
  // the target title group is fetched when the route changes
  titleGroupIdToCheckForMissingAttributes.value = targetId
  router.push({ path: `/title-group/${targetId}` })
}

watch(() => route.params.id, fetchTitleGroup, { immediate: true })
</script>

<style scoped>
.actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 0.25rem;
}
.actions i {
  margin: 0 0.5rem;
  color: var(--p-text-color);
  cursor: pointer;
}
.actions i.slashed {
  position: relative;
}
.actions i.slashed::after {
  content: '';
  position: absolute;
  top: 50%;
  left: -15%;
  width: 130%;
  height: 2px;
  background-color: var(--p-text-color);
  transform: rotate(-45deg);
}
.icon-letter {
  margin-left: -0.5rem;
  font-size: 0.8em;
}
.similar-titles .pi-plus {
  cursor: pointer;
  color: var(--p-text-color);
}
.similar-titles-list {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 1rem;
}
.similar-title {
  position: relative;
  width: 100px;
}
.similar-title-cover {
  width: 100px;
}
.unlink-icon {
  position: absolute;
  top: 3px;
  right: 3px;
  cursor: pointer;
  color: var(--p-text-color);
}
.title-group-description {
  margin-top: 0.5rem;
  margin-bottom: 1.5rem;
}
.edition-description {
  margin-top: 1rem;
}
.edition-description .edition-group-slug {
  color: var(--color-primary);
  margin-bottom: 0.25rem;
}
</style>
<style>
#title-group-view {
  .p-tabpanel {
    line-height: 0 !important;
  }
  .p-tabpanels {
    padding: 0 !important;
  }
}
</style>
