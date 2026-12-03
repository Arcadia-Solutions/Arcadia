<template>
  <div v-if="collage && titleGroupStats" id="collage-view" class="with-sidebar">
    <div class="main-content">
      <div class="top">
        <div class="title">{{ collage.name }}</div>
        <div class="actions">
          <i v-if="togglingSubscription" class="pi pi-hourglass" />
          <i
            v-else
            v-tooltip.top="t(`general.${collage.is_subscribed ? 'un' : ''}subscribe`)"
            :class="`pi pi-bell${collage.is_subscribed ? '-slash' : ''} cursor-pointer`"
            @click="toggleSubscription"
          />
          <!-- <i v-tooltip.top="t('general.bookmark')" class="pi pi-bookmark" /> -->
          <i
            v-if="collage.created_by_id === userStore.id || userStore.permissions.includes('edit_collage')"
            v-tooltip.top="t('general.edit')"
            class="pi pi-pen-to-square cursor-pointer"
            @click="editCollageDialogVisible = true"
          />
          <i
            v-if="userStore.permissions.includes('delete_collage')"
            v-tooltip.top="t('general.delete')"
            class="pi pi-trash cursor-pointer"
            @click="deleteCollageDialogVisible = true"
          />
          <i @click="addEntriesModalVisible = true" v-tooltip.top="t('collage.add_entry_to_collage', 2)" class="pi pi-plus cursor-pointer" />
        </div>
      </div>
      <TorrentSearchInputs ref="searchInputsRef" class="mb-2" :loading :initialForm :totalResults="totalItems" />
      <TitleGroupPreviewModeSelect />
      <PaginatedResults :totalPages :initialPage="initialForm.page" :totalItems :pageSize @changePage="searchInputsRef?.changePage($event.page)">
        <TitleGroupList
          :titleGroups
          :skeletonCount="loading ? pageSize : 0"
          :showDeleteBtn="userStore.permissions.includes('delete_collage_entry')"
          :deleteBtnTooltip="t('collage.remove_entry')"
          @delete="onDeleteEntry"
        />
      </PaginatedResults>
      <!-- TODO: display Artists, Entities and Master Groups -->
    </div>
    <CollageSidebar :collage="collage" :titleGroupStats class="sidebar" />
    <Dialog modal :header="t('collage.add_entry_to_collage', 2)" v-model:visible="addEntriesModalVisible">
      <AddEntriesToCollageDialog :collageId="collage.id" @addedEntries="onEntriesAdded" />
    </Dialog>
    <Dialog modal :header="t('collage.edit_collage')" v-model:visible="editCollageDialogVisible">
      <EditCollageDialog :initialCollage="collage" @done="onCollageEdited" />
    </Dialog>
    <Dialog modal :header="t('collage.delete_collage')" v-model:visible="deleteCollageDialogVisible">
      <DeleteDialog
        :message="t('collage.confirm_delete_collage')"
        :action="() => deleteCollage(collage!.id)"
        :successMessage="t('collage.collage_deleted_success')"
        @deleted="onCollageDeleted"
      />
    </Dialog>
    <Dialog modal :header="t('collage.remove_entry')" v-model:visible="deleteEntryDialogVisible">
      <DeleteDialog
        v-if="titleGroupIdToDelete !== null"
        :message="t('collage.confirm_remove_entry')"
        :action="
          () =>
            deleteCollageEntry({
              collage_id: collage!.id,
              title_group_id: titleGroupIdToDelete!,
            })
        "
        :successMessage="t('collage.entry_removed_success')"
        @deleted="onEntryDeleted"
      />
    </Dialog>
  </div>
  <SidebarPageSkeleton v-else>
    <TitleGroupList :titleGroups="[]" :skeletonCount="pageSize" />
    <template #sidebar>
      <!-- the description and the two stats charts -->
      <SkeletonList :count="3" height="12rem" class="gap-3" />
    </template>
  </SidebarPageSkeleton>
</template>
<script setup lang="ts">
import { config } from '@/config'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import CollageSidebar from '@/components/collage/CollageSidebar.vue'
import TorrentSearchInputs from '@/components/torrent/TorrentSearchInputs.vue'
import TitleGroupList from '@/components/title_group/TitleGroupList.vue'
import TitleGroupPreviewModeSelect from '@/components/title_group/TitleGroupPreviewModeSelect.vue'
import { Dialog } from 'primevue'
import AddEntriesToCollageDialog from '@/components/collage/AddEntriesToCollageDialog.vue'
import EditCollageDialog from '@/components/collage/EditCollageDialog.vue'
import DeleteDialog from '@/components/DeleteDialog.vue'
import { useI18n } from 'vue-i18n'
import PaginatedResults from '@/components/PaginatedResults.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import SidebarPageSkeleton from '@/components/SidebarPageSkeleton.vue'
import { useUserStore } from '@/stores/user'
import { showToast } from '@/main'
import {
  createCollageSubscription,
  removeCollageSubscription,
  deleteCollage,
  deleteCollageEntry,
  getCollage,
  type Collage,
  type TitleGroupStatsResponse,
  TorrentSearchOrderByColumn,
} from '@/services/api-schema'
import { torrentSearchFromQuery, useTitleGroupSearch } from '@/composables/useTitleGroupSearch'

type CollageWithSubscription = Collage & {
  is_subscribed: boolean
}
const { t } = useI18n()
const userStore = useUserStore()
const route = useRoute()
const router = useRouter()
const siteName = config.site_name
const collage = ref<CollageWithSubscription>()
const titleGroupStats = ref<TitleGroupStatsResponse>()
const togglingSubscription = ref(false)
const PAGE_SIZE = 50
const { titleGroups, totalItems, pageSize, loading, totalPages, search } = useTitleGroupSearch(PAGE_SIZE)
const searchInputsRef = ref<InstanceType<typeof TorrentSearchInputs>>()
const initialForm = computed(() => torrentSearchFromQuery(route.query, { page_size: PAGE_SIZE, order_by_column: TorrentSearchOrderByColumn.TorrentCreatedAt }))

const addEntriesModalVisible = ref(false)
const editCollageDialogVisible = ref(false)
const deleteCollageDialogVisible = ref(false)
const deleteEntryDialogVisible = ref(false)
const titleGroupIdToDelete = ref<number | null>(null)

const toggleSubscription = () => {
  if (!collage.value) return
  togglingSubscription.value = true
  console.log('collage id:', collage.value.id)
  const request = collage.value.is_subscribed ? removeCollageSubscription(collage.value.id) : createCollageSubscription(collage.value.id)
  request
    .then(() => {
      collage.value!.is_subscribed = !collage.value!.is_subscribed
      showToast('', collage.value!.is_subscribed ? 'Successfully subscribed to this collage.' : 'Successfully unsubscribed from this collage.', 'success', 3000)
    })
    .finally(() => {
      togglingSubscription.value = false
    })
}
const onCollageEdited = (editedCollage: Collage) => {
  collage.value = {
    ...editedCollage,
    is_subscribed: collage.value?.is_subscribed ?? false,
  }
  editCollageDialogVisible.value = false
  showToast('', t('collage.collage_edited_success'), 'success', 2000)
}

const onCollageDeleted = () => {
  deleteCollageDialogVisible.value = false
  router.push('/collages')
}

const onDeleteEntry = (titleGroupId: number) => {
  titleGroupIdToDelete.value = titleGroupId
  deleteEntryDialogVisible.value = true
}

const onEntriesAdded = () => {
  addEntriesModalVisible.value = false
  fetchCollage()
  fetchCollageEntries()
}

const onEntryDeleted = () => {
  deleteEntryDialogVisible.value = false
  titleGroupIdToDelete.value = null
  fetchCollageEntries()
}

const fetchCollageEntries = () => search({ ...initialForm.value, collage_id: parseInt(route.params.id.toString()) })

const fetchCollage = () => {
  getCollage(parseInt(route.params.id.toString())).then((collageResponse) => {
    collage.value = {
      ...collageResponse.collage,
      is_subscribed: collageResponse.is_subscribed,
    }
    titleGroupStats.value = collageResponse.title_group_stats
    document.title = collage.value ? `${collage.value.name} - ${siteName}` : `Collage - ${siteName}`
  })
}

// the route changes before this view is unmounted when navigating away from it, hence the route name checks
watch(
  () => route.params.id,
  () => {
    if (route.name === 'Collage') fetchCollage()
  },
  { immediate: true },
)
watch(
  [() => route.params.id, initialForm],
  () => {
    if (route.name === 'Collage') fetchCollageEntries()
  },
  { immediate: true },
)
</script>
<style scoped>
.main-content {
  width: 75%;
}
.sidebar {
  width: 25%;
}
.top {
  display: flex;
  justify-content: space-between;
  align-items: flex-end;
  position: relative;
  z-index: 1;
  margin-bottom: 1rem;
}
.title {
  transform: translateY(14px);
}
.actions {
  display: flex;
  align-items: center;
  transform: translateY(3px);
  margin-right: 1rem;
  i {
    margin-left: 0.5rem;
  }
}
</style>
