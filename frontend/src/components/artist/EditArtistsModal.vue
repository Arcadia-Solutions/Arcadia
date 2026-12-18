<template>
  <EditAffiliatedArtists ref="editAffiliatedArtistsRef" :initialArtistsAffiliations="artistsAffiliations" :contentType />
  <div class="wrapper-center">
    <Button :label="t('title_group.update_artists')" @click="sendEdits" :loading size="small" />
    <Button :label="t('general.cancel')" @click="emit('cancelled')" size="small" />
  </div>
</template>
<script lang="ts" setup>
import EditAffiliatedArtists from './EditAffiliatedArtists.vue'
import { Button } from 'primevue'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { VNodeRef } from 'vue'
import {
  createArtistAffiliation,
  deleteArtistAffiliation,
  type AffiliatedArtistHierarchy,
  type ContentType,
  type UserCreatedAffiliatedArtist,
} from '@/services/api-schema'

const { t } = useI18n()
const editAffiliatedArtistsRef = ref<VNodeRef | null>(null)

const props = defineProps<{
  artistsAffiliations: (AffiliatedArtistHierarchy | UserCreatedAffiliatedArtist)[]
  contentType: ContentType
  titleGroupId: number
}>()

const emit = defineEmits<{
  done: [AffiliatedArtistHierarchy[], number[]]
  cancelled: []
}>()

const loading = ref<boolean>(false)

// there is no update endpoint, so edited existing affiliations are deleted and recreated
const isUnchanged = (aa: UserCreatedAffiliatedArtist | AffiliatedArtistHierarchy) => {
  const original = props.artistsAffiliations.find((o) => 'id' in aa && 'id' in o && o.id === aa.id)
  return (
    original !== undefined &&
    original.artist_id === aa.artist_id &&
    (original.nickname || null) === (aa.nickname || null) &&
    JSON.stringify(original.roles) === JSON.stringify(aa.roles)
  )
}

const sendEdits = () => {
  loading.value = true
  let deletedIds: number[] = []
  let toRecreate: (UserCreatedAffiliatedArtist | AffiliatedArtistHierarchy)[] = []
  editAffiliatedArtistsRef.value
    .createInexistingArtists()
    .then(() => {
      toRecreate = editAffiliatedArtistsRef.value.affiliated_artists.filter((aa: UserCreatedAffiliatedArtist | AffiliatedArtistHierarchy) => !isUnchanged(aa))
      deletedIds = [...editAffiliatedArtistsRef.value.removedExistingAffiliatedArtistsIds, ...toRecreate.flatMap((aa) => ('id' in aa ? [aa.id] : []))]
      if (deletedIds.length > 0) return deleteArtistAffiliation({ affiliation_ids: deletedIds })
    })
    .then(() =>
      toRecreate.length > 0
        ? createArtistAffiliation(toRecreate.map(({ artist_id, nickname, roles }) => ({ artist_id, nickname, roles, title_group_id: props.titleGroupId })))
        : [],
    )
    .then((created: AffiliatedArtistHierarchy[]) => emit('done', created, deletedIds))
    .finally(() => (loading.value = false))
}
</script>
<style scoped>
.wrapper-center {
  margin-top: 0.5rem;
  .p-button {
    margin: 0 0.5rem;
  }
}
</style>
