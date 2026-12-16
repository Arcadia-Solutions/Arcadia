<template>
  <Message severity="warn" size="small">{{ t('title_group.complete_missing_attributes_explanation') }}</Message>
  <CreateOrEditTorrent :key="torrent.id" :initialTorrent="torrent" @done="emit('completed')" />
</template>

<script setup lang="ts">
import { watch } from 'vue'
import { useI18n } from 'vue-i18n'
import Message from 'primevue/message'
import CreateOrEditTorrent from '../torrent/CreateOrEditTorrent.vue'
import type { EditionGroupDetails, TorrentHierarchy } from '@/services/api-schema'
import { useEditionGroupStore } from '@/stores/editionGroup'

const { torrent, editionGroupDetails } = defineProps<{
  torrent: TorrentHierarchy
  editionGroupDetails: EditionGroupDetails
}>()
const emit = defineEmits<{
  completed: []
}>()

const { t } = useI18n()
const editionGroupStore = useEditionGroupStore()

// the torrent form decides its fields from the edition group in the store
watch(
  () => editionGroupDetails,
  (details) => {
    editionGroupStore.details = details
  },
  { immediate: true },
)
</script>
