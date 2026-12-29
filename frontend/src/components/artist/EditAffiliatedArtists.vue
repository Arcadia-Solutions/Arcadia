<template>
  <div class="artists input-list" v-if="componentReady">
    <div v-for="(_link, index) in affiliated_artists_names" :key="index">
      <ArtistSearchBar
        :placeholder="t('artist.name')"
        :clearInputOnSelect="false"
        v-model="affiliated_artists_names[index]"
        @update:modelValue="affiliated_artists[index].artist_id = 0"
        @artistSelected="(artist) => (affiliated_artists[index].artist_id = artist.id)"
      />
      <InputText
        size="small"
        v-model="affiliated_artists[index].nickname"
        :placeholder="t('artist.nickname')"
        class="artist"
        v-tooltip.top="t('artist.nickname_explanation')"
        v-if="['movie', 'tv_show'].includes(contentType)"
      />
      <MultiSelect
        v-model="affiliated_artists[index].roles"
        :options="getArtistRoles(contentType).map((role) => ({ label: t(`artist.role.${role}`), value: role }))"
        optionLabel="label"
        optionValue="value"
        size="small"
        class="select"
        :placeholder="t('artist.role.role', 2)"
      />
      <Button v-if="index == 0" @click="addAffiliatedArtist" icon="pi pi-plus" size="small" />
      <Button v-if="index != 0 || affiliated_artists_names.length > 1" @click="removeAffiliatedArtist(index)" icon="pi pi-minus" size="small" />
    </div>
  </div>
</template>
<script lang="ts" setup>
import { Button, InputText, MultiSelect } from 'primevue'
import ArtistSearchBar from './ArtistSearchBar.vue'
import { getArtistRoles } from '@/services/helpers'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { onMounted } from 'vue'
import {
  createArtists,
  type AffiliatedArtistHierarchy,
  type ContentType,
  type UserCreatedAffiliatedArtist,
  type UserCreatedArtist,
} from '@/services/api-schema'

const { t } = useI18n()

const affiliated_artists_names = ref<string[]>([])
const affiliated_artists = ref<(UserCreatedAffiliatedArtist | AffiliatedArtistHierarchy)[]>([])
const removedExistingAffiliatedArtistsIds: number[] = []

const props = defineProps<{
  contentType: ContentType
  initialArtistsAffiliations?: AffiliatedArtistHierarchy[] | UserCreatedAffiliatedArtist[]
}>()

const componentReady = ref(false)

const addAffiliatedArtist = () => {
  affiliated_artists_names.value.push('')
  affiliated_artists.value.push({
    artist_id: 0,
    nickname: null,
    roles: [],
    title_group_id: 0,
  })
}
const removeAffiliatedArtist = (index: number) => {
  affiliated_artists_names.value.splice(index, 1)
  if ('id' in affiliated_artists.value[index]) {
    removedExistingAffiliatedArtistsIds.push(affiliated_artists.value[index].id)
  }
  affiliated_artists.value.splice(index, 1)
}
// creates the artists that don't exist yet, and resolves with the affiliations to save: the rows left empty are skipped
const createInexistingArtists = () => {
  const rowsToCreate = affiliated_artists.value
    .map((affiliation, index) => ({ affiliation, name: affiliated_artists_names.value[index].trim() }))
    .filter(({ affiliation, name }) => affiliation.artist_id === 0 && name !== '')
  const artistsToCreate: UserCreatedArtist[] = rowsToCreate.map(({ name }) => ({ name, pictures: [], description: '', aliases: [], external_links: [] }))
  const created =
    artistsToCreate.length !== 0
      ? createArtists(artistsToCreate).then((createdArtists) => {
          // the artists are returned in the order they were sent
          rowsToCreate.forEach(({ affiliation }, index) => (affiliation.artist_id = createdArtists[index].id))
        })
      : Promise.resolve()
  return created.then(() => affiliated_artists.value.filter((affiliation) => affiliation.artist_id !== 0))
}
defineExpose({
  createInexistingArtists,
  removedExistingAffiliatedArtistsIds,
})

onMounted(() => {
  if (props.initialArtistsAffiliations) {
    props.initialArtistsAffiliations.forEach((aa: AffiliatedArtistHierarchy | UserCreatedAffiliatedArtist) => {
      affiliated_artists_names.value.push('artist' in aa ? aa.artist.name : '')
    })
    affiliated_artists.value = JSON.parse(JSON.stringify(props.initialArtistsAffiliations))
  }
  componentReady.value = true
})
</script>
<style scoped>
.artist {
  width: 230px;
}
.select {
  width: 200px;
}
</style>
