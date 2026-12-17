<template>
  <ProgressSpinner v-if="loading" />
  <div v-else-if="containers.length === 0" class="wrapper-center bold mb-3">{{ t('archive.no_containers') }}</div>
  <ContentContainer v-for="{ container, torrents } in containers" :key="container.id" class="mb-3">
    <template #top-left>
      <div class="flex align-items-center gap-2 mb-2">
        <span class="bold">{{ container.name }} #{{ container.id }}</span>
        <span>{{ t('archive.used_size', { used: bytesToReadable(usedSize(torrents)), max: bytesToReadable(container.max_size) }) }}</span>
      </div>
    </template>
    <template #top-right>
      <div class="flex gap-2">
        <i class="pi pi-pen-to-square cursor-pointer" v-tooltip.top="t('archive.edit_container')" @click="openForm(container)" />
        <i class="pi pi-trash cursor-pointer" v-tooltip.top="t('archive.delete_container')" @click="containerToDelete = container" />
      </div>
    </template>
    <DataTable :value="torrents" size="small" tableStyle="table-layout: fixed">
      <template #empty>{{ t('archive.no_torrents') }}</template>
      <Column :header="t('torrent.torrent')">
        <template #body="{ data }">
          <RouterLink :to="`/torrent/${data.torrent_id}`">
            <TitleGroupSlimHeader :titleGroup="data.title_group" :series="data.series" :affiliatedArtists="data.affiliated_artists" plain />
          </RouterLink>
        </template>
      </Column>
      <Column :header="t('torrent.size')" style="width: 8em">
        <template #body="{ data }">{{ bytesToReadable(data.size) }}</template>
      </Column>
      <Column :header="t('torrent.seeders')" field="seeders" style="width: 6em" />
      <Column :header="t('torrent.status')" style="width: 7em">
        <template #body="{ data }">{{ data.seeding ? t('torrent.seeding') : t('archive.not_seeding') }}</template>
      </Column>
      <Column :header="t('archive.assigned')" style="width: 8em">
        <template #body="{ data }"><TimeAgo :date="data.assigned_at" /></template>
      </Column>
    </DataTable>
  </ContentContainer>
  <div class="wrapper-center mb-3">
    <Button :label="t('archive.create_container')" icon="pi pi-plus" size="small" @click="openForm(null)" />
  </div>
  <ContentContainer :containerTitle="t('archive.how_it_works.title')">
    <div class="bold">{{ t('archive.how_it_works.purpose_title') }}</div>
    <p>{{ t('archive.how_it_works.purpose') }}</p>
    <div class="bold mt-4">{{ t('archive.how_it_works.containers_title') }}</div>
    <p>{{ t('archive.how_it_works.containers') }}</p>
    <p>{{ t('archive.how_it_works.deleted') }}</p>
    <div class="bold mt-4">{{ t('archive.how_it_works.assignment_title') }}</div>
    <p>{{ t('archive.how_it_works.assignment') }}</p>
    <ul>
      <li>{{ t('archive.how_it_works.assignment_seeded') }}</li>
      <li>{{ t('archive.how_it_works.assignment_fits') }}</li>
      <li>{{ t('archive.how_it_works.assignment_not_seeded_recently') }}</li>
    </ul>
    <p>{{ t('archive.how_it_works.assignment_shared') }}</p>
    <div class="bold mt-4">{{ t('archive.how_it_works.release_title') }}</div>
    <p>{{ t('archive.how_it_works.release') }}</p>
    <ul>
      <li>{{ t('archive.how_it_works.release_deleted') }}</li>
      <li>{{ t('archive.how_it_works.release_healthy') }}</li>
      <li>{{ t('archive.how_it_works.release_shrunk') }}</li>
    </ul>
    <p>{{ t('archive.how_it_works.release_space') }}</p>
    <div class="bold mt-4">{{ t('archive.how_it_works.agent_title') }}</div>
    <p>{{ t('archive.how_it_works.agent') }}</p>
    <ul>
      <li>qBittorrent</li>
      <li>Transmission 4.0+</li>
    </ul>
    <I18nT keypath="archive.how_it_works.agent_setup" tag="p">
      <template #link>
        <a href="https://github.com/Arcadia-Solutions/arcadia-archiver" target="_blank" rel="noopener">arcadia-archiver</a>
      </template>
    </I18nT>
    <p>{{ t('archive.how_it_works.agent_sync') }}</p>
    <div class="bold mt-4">{{ t('archive.how_it_works.good_practices_title') }}</div>
    <ul>
      <li>{{ t('archive.how_it_works.good_practice_storage') }}</li>
      <li>{{ t('archive.how_it_works.good_practice_patience') }}</li>
      <li>{{ t('archive.how_it_works.good_practice_visibility') }}</li>
    </ul>
  </ContentContainer>
  <Dialog modal closeOnEscape :header="editedContainerId === null ? t('archive.create_container') : t('archive.edit_container')" v-model:visible="formVisible">
    <div class="flex flex-column gap-3 pt-2">
      <FloatLabel variant="on">
        <InputText id="name" v-model="form.name" size="small" maxlength="255" />
        <label for="name">{{ t('archive.name') }}</label>
      </FloatLabel>
      <FloatLabel variant="on">
        <InputNumber inputId="max_size" v-model="form.maxSizeInGibibytes" :min="1" :maxFractionDigits="2" size="small" />
        <label for="max_size">{{ t('archive.max_size_in_gibibytes') }}</label>
      </FloatLabel>
    </div>
    <template #footer>
      <Button :label="t('general.cancel')" severity="secondary" size="small" @click="formVisible = false" />
      <Button
        :label="editedContainerId === null ? t('general.create') : t('general.save')"
        size="small"
        :disabled="form.name.trim().length === 0 || form.maxSizeInGibibytes === null"
        :loading="saving"
        @click="save"
      />
    </template>
  </Dialog>
  <Dialog modal closeOnEscape :header="t('archive.delete_container')" :visible="containerToDelete !== null" @update:visible="containerToDelete = null">
    <DeleteDialog
      v-if="containerToDelete"
      :message="t('archive.delete_container_confirm', { name: containerToDelete.name })"
      :action="() => deleteArchiveContainer(containerToDelete!.id)"
      @deleted="onDeleted"
    />
  </Dialog>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { I18nT, useI18n } from 'vue-i18n'
import { Button, Column, DataTable, Dialog, FloatLabel, InputNumber, InputText, ProgressSpinner } from 'primevue'
import ContentContainer from '@/components/ContentContainer.vue'
import DeleteDialog from '@/components/DeleteDialog.vue'
import TimeAgo from '@/components/TimeAgo.vue'
import TitleGroupSlimHeader from '@/components/title_group/TitleGroupSlimHeader.vue'
import { bytesToReadable } from '@/services/helpers'
import {
  createArchiveContainer,
  deleteArchiveContainer,
  editArchiveContainer,
  getArchiveContainers,
  type ArchiveContainer,
  type ArchiveContainerWithTorrents,
  type ArchivedTorrent,
} from '@/services/api-schema'

const BYTES_PER_GIBIBYTE = 1024 ** 3

const { t } = useI18n()
const loading = ref(true)
const containers = ref<ArchiveContainerWithTorrents[]>([])
const formVisible = ref(false)
const saving = ref(false)
// null when creating a container
const editedContainerId = ref<number | null>(null)
const form = ref<{ name: string; maxSizeInGibibytes: number | null }>({ name: '', maxSizeInGibibytes: 500 })
const containerToDelete = ref<ArchiveContainer | null>(null)
// the edited container's capacity as opened in the form, kept as is if the shown value isn't changed
let openedMaxSize: { bytes: number; shownGibibytes: number } | null = null
// only the latest refresh may update the list, as an older one can resolve after it
let fetchGeneration = 0

const usedSize = (torrents: ArchivedTorrent[]) => torrents.reduce((total, torrent) => total + torrent.size, 0)

const fetchContainers = () => {
  const generation = ++fetchGeneration
  getArchiveContainers()
    .then((result) => {
      if (generation === fetchGeneration) containers.value = result
    })
    .finally(() => {
      loading.value = false
    })
}

const openForm = (container: ArchiveContainer | null) => {
  editedContainerId.value = container?.id ?? null
  if (container) {
    // rounded like the input shows it, since leaving the input writes the shown value back
    openedMaxSize = { bytes: container.max_size, shownGibibytes: Math.round((container.max_size / BYTES_PER_GIBIBYTE) * 100) / 100 }
    form.value = { name: container.name, maxSizeInGibibytes: openedMaxSize.shownGibibytes }
  } else {
    openedMaxSize = null
    form.value = { name: '', maxSizeInGibibytes: 500 }
  }
  formVisible.value = true
}

const save = () => {
  const name = form.value.name.trim()
  const maxSize =
    openedMaxSize && form.value.maxSizeInGibibytes === openedMaxSize.shownGibibytes
      ? openedMaxSize.bytes
      : Math.round((form.value.maxSizeInGibibytes ?? 0) * BYTES_PER_GIBIBYTE)
  saving.value = true
  const request =
    editedContainerId.value === null
      ? createArchiveContainer({ name, max_size: maxSize })
      : editArchiveContainer({ id: editedContainerId.value, name, max_size: maxSize })
  request
    .then(() => {
      formVisible.value = false
      fetchContainers()
    })
    .finally(() => {
      saving.value = false
    })
}

const onDeleted = () => {
  containerToDelete.value = null
  fetchContainers()
}

onMounted(fetchContainers)
</script>
