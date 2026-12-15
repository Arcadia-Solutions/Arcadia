<template>
  <Message severity="warn" size="small">{{ t('title_group.complete_missing_attributes_explanation') }}</Message>
  <CreateOrEditTorrent
    v-if="torrentMissingAttributes"
    :key="torrentMissingAttributes.id"
    :initialTorrent="torrentMissingAttributes"
    @done="emit('completed')"
  />
</template>

<script setup lang="ts">
import { computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import Message from 'primevue/message'
import CreateOrEditTorrent from '../torrent/CreateOrEditTorrent.vue'
import type { EditionGroupHierarchy } from '@/services/api-schema'
import { isTorrentMissingAttributes } from '@/services/helpers'
import { useEditionGroupStore } from '@/stores/editionGroup'

const { editionGroups } = defineProps<{
  editionGroups: EditionGroupHierarchy[]
}>()
const emit = defineEmits<{
  completed: []
}>()

const { t } = useI18n()
const editionGroupStore = useEditionGroupStore()

const torrentMissingAttributes = computed(() => editionGroups.flatMap((editionGroup) => editionGroup.torrents).find(isTorrentMissingAttributes))

// the torrent form decides its fields from the edition group in the store
watch(
  torrentMissingAttributes,
  (torrent) => {
    const editionGroup = editionGroups.find((editionGroup) => editionGroup.id === torrent?.edition_group_id)
    if (editionGroup) {
      editionGroupStore.details = editionGroup.details
      editionGroupStore.source = editionGroup.source
    }
  },
  { immediate: true },
)
</script>
