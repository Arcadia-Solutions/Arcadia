<template>
  <!-- hide the suggestions when entering a url, no search is performed -->
  <AutoComplete
    v-model="searchInput"
    loadingIcon="pi pi-spinner"
    :suggestions
    optionLabel="name"
    :placeholder
    size="small"
    fluid
    :overlayStyle="{ display: searchInput.startsWith('http') ? 'none' : null }"
    @complete="search"
    @option-select="searchInput = `https://${getHostname()}/title-group/${$event.value.id}`"
  >
    <template #option="{ option }">
      <TitleGroupSlimHeader :titleGroup="option" :series="option.series" :affiliatedArtists="[]" />
    </template>
  </AutoComplete>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import { AutoComplete } from 'primevue'
import TitleGroupSlimHeader from './TitleGroupSlimHeader.vue'
import { getHostname } from '@/services/helpers'
import { searchTitleGroupInfo, type ContentType, type TitleGroupLite } from '@/services/api-schema'

const props = defineProps<{
  placeholder: string
  contentType: ContentType | null
  // neither suggested nor accepted
  excludedIds: number[]
}>()

// null until the input holds the url of a title group
const titleGroupId = defineModel<number | null>({ required: true })

// the name to search, or the url of a title group, set as well when a suggestion is selected
const searchInput = ref('')
const suggestions = ref<TitleGroupLite[]>([])

const search = () => {
  if (searchInput.value === '' || searchInput.value.startsWith('http')) {
    suggestions.value = []
    return
  }
  searchTitleGroupInfo({ name: searchInput.value, content_type: props.contentType }).then((titleGroups) => {
    suggestions.value = titleGroups.filter(({ id }) => !props.excludedIds.includes(id))
  })
}

// immediate, as the dialogs using this input empty it by unmounting it
watch(
  searchInput,
  (input) => {
    const id = Number(input.match(/^https?:\/\/[^/]+\/title-group\/(\d+)/)?.[1])
    titleGroupId.value = id && !props.excludedIds.includes(id) ? id : null
  },
  { immediate: true },
)
</script>
