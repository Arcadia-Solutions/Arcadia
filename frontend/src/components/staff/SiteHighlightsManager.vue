<template>
  <div class="site-highlights-manager">
    <div class="text-center mb-3" style="color: var(--p-text-color)">
      <i class="pi pi-plus cursor-pointer" v-tooltip.top="t('site_highlights.add_new')" @click="openDialog()" />
    </div>
    <DataTable :value="highlights" size="small" dataKey="id" :sortField :sortOrder @sort="onSort" tableStyle="table-layout: fixed">
      <Column :header="t('site_highlights.alias')" field="alias" sortable>
        <template #body="slotProps">
          {{ slotProps.data.alias }}
          <div class="md:hidden muted">
            <RouterLink :to="siteHighlightLink(slotProps.data.item_type, itemIdOf(slotProps.data) ?? 0)">
              {{ slotProps.data.item_type }} {{ itemIdOf(slotProps.data) }}
            </RouterLink>
            <template v-if="slotProps.data.forum_thread_id">
              ·
              <RouterLink :to="`/forum/thread/${slotProps.data.forum_thread_id}`"><i class="pi pi-comments" /> {{ slotProps.data.forum_thread_id }}</RouterLink>
            </template>
            · <i class="pi pi-sort" v-tooltip.top="t('site_highlights.position')" /> {{ slotProps.data.position }} ·
            <i :class="slotProps.data.enabled ? 'pi pi-check' : 'pi pi-times'" v-tooltip.top="t('site_highlights.enabled')" />
          </div>
        </template>
      </Column>
      <Column class="desktop-only" :header="t('site_highlights.item_type')" field="item_type" sortable style="width: 10em" />
      <Column class="desktop-only" :header="t('site_highlights.item_id')" field="item_id" sortable style="width: 7em">
        <template #body="slotProps">
          <RouterLink :to="siteHighlightLink(slotProps.data.item_type, itemIdOf(slotProps.data) ?? 0)">
            {{ itemIdOf(slotProps.data) }}
          </RouterLink>
        </template>
      </Column>
      <Column class="desktop-only" :header="t('site_highlights.forum_thread_id')" field="forum_thread_id" sortable style="width: 10em">
        <template #body="slotProps">
          <RouterLink :to="`/forum/thread/${slotProps.data.forum_thread_id}`">
            {{ slotProps.data.forum_thread_id }}
          </RouterLink>
        </template>
      </Column>
      <Column class="desktop-only" :header="t('site_highlights.position')" field="position" sortable style="width: 7em" />
      <Column class="desktop-only" :header="t('site_highlights.enabled')" field="enabled" sortable style="width: 7em">
        <template #body="slotProps">
          <i :class="slotProps.data.enabled ? 'pi pi-check' : 'pi pi-times'" />
        </template>
      </Column>
      <Column :header="t('general.action', 2)" style="width: 6em">
        <template #body="slotProps">
          <i class="pi pi-pen-to-square cursor-pointer mr-2" v-tooltip.top="t('general.edit')" @click="openDialog(slotProps.data)" />
          <i class="pi pi-trash cursor-pointer" v-tooltip.top="t('general.delete')" @click="removeHighlight(slotProps.data)" />
        </template>
      </Column>
    </DataTable>

    <Dialog closeOnEscape modal :header="highlightBeingEdited ? t('site_highlights.edit') : t('site_highlights.add_new')" v-model:visible="dialogVisible">
      <CreateOrEditSiteHighlight :initialHighlight="highlightBeingEdited" @created="onHighlightCreated" @edited="onHighlightEdited" />
    </Dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import DataTable from 'primevue/datatable'
import Column from 'primevue/column'
import { Dialog } from 'primevue'
import CreateOrEditSiteHighlight from '@/components/staff/CreateOrEditSiteHighlight.vue'
import { listSiteHighlights, deleteSiteHighlight, OrderByDirection, type SiteHighlight } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
import { siteHighlightLink } from '@/services/helpers'
import { showToast } from '@/main'

const { t } = useI18n()

const highlights = ref<SiteHighlight[]>([])
const { sortField, sortOrder, onSort } = useSortQuery(
  ['alias', 'item_type', 'item_id', 'forum_thread_id', 'position', 'enabled'] as const,
  null,
  OrderByDirection.Asc,
)
const dialogVisible = ref(false)
const highlightBeingEdited = ref<SiteHighlight | undefined>()

const fetchHighlights = () => {
  listSiteHighlights().then((data) => {
    highlights.value = data
  })
}

const openDialog = (highlight?: SiteHighlight) => {
  highlightBeingEdited.value = highlight
  dialogVisible.value = true
}

const onHighlightCreated = (created: SiteHighlight) => {
  highlights.value.push(created)
  dialogVisible.value = false
}

const onHighlightEdited = (edited: SiteHighlight) => {
  const index = highlights.value.findIndex((h) => h.id === edited.id)
  if (index !== -1) {
    highlights.value[index] = edited
  }
  dialogVisible.value = false
}

const removeHighlight = (highlight: SiteHighlight) => {
  deleteSiteHighlight(highlight.id).then(() => {
    highlights.value = highlights.value.filter((h) => h.id !== highlight.id)
    showToast('Success', t('site_highlights.deleted'), 'success', 3000)
  })
}

const itemIdOf = (h: SiteHighlight) => h.item_id

onMounted(() => {
  fetchHighlights()
})
</script>

<style scoped></style>
