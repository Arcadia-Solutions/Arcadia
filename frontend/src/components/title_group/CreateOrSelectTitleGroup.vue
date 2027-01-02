<template>
  <template v-if="action === 'select'">
    <FloatLabel v-if="!singleContentType" class="input select-content-type">
      <Select
        v-model="titleGroupForm.content_type"
        @update:model-value="(content_type) => (titleGroupStore.content_type = content_type)"
        inputId="content_type"
        :options="enabledContentTypes"
        class="select"
        size="small"
      >
        <template #option="slotProps">
          <span>{{ t(`title_group.content_type.${slotProps.option}`) }}</span>
        </template>
        <template #value="slotProps">
          <span v-if="slotProps.value">
            {{ t(`title_group.content_type.${slotProps.value}`) }}
          </span>
        </template>
      </Select>
      <label for="content_type">{{ t('title_group.content_type.content_type') }}</label>
    </FloatLabel>
    <div class="external-db-inputs-wrapper input" v-if="availableExternalSources.length > 0">
      <div class="external-db-inputs">
        <ExternalDBSearchBar
          v-for="externalSource in availableExternalSources"
          :key="externalSource.id"
          :inputPlaceholder="externalSource.placeholder"
          :sourceId="externalSource.id"
          :sources="externalSource.sources"
          :contentType="titleGroupForm.content_type"
          @dataFound="externalDBDataFound"
        />
      </div>
    </div>
    <TitleGroupSearchBar
      v-if="titleGroupForm.content_type"
      class="name-input input"
      :placeholder="t('general.name')"
      :clearInputOnSelect="false"
      @titleGroupSelected="titleGroupSelected"
      @createNew="createNew"
      :createOption="true"
      :contentType="titleGroupForm.content_type"
      v-model="titleGroupForm.name"
    />
  </template>
  <CreateOrEditTitleGroup v-else-if="action === 'create'" @done="titleGroupCreated" :initial-title-group="titleGroupForm" :initialArtistsAffiliation />
  <Dialog closeOnEscape modal :header="t('title_group.existing_title_group')" v-model:visible="existingTitleGroupModalVisible">
    {{ t(existingTitleGroupSharesLink ? 'master_group.existing_title_group_explanation' : 'title_group.existing_title_group_explanation') }}
    <br />
    <div class="text-center mt-3">
      <RouterLink :to="`/title-group/${existingTitleGroupId}`" :target="existingTitleGroupSharesLink ? '_blank' : undefined">
        <span class="font-bold"> {{ t('title_group.go_to_title_group') }}</span>
      </RouterLink>
    </div>
  </Dialog>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import CreateOrEditTitleGroup from './CreateOrEditTitleGroup.vue'
import TitleGroupSearchBar from './TitleGroupSearchBar.vue'
import { RouterLink, useRoute } from 'vue-router'
import ExternalDBSearchBar from './ExternalDBSearchBar.vue'
import { Select, FloatLabel, Dialog } from 'primevue'
import { useTitleGroupStore } from '@/stores/titleGroup'
import { enabledContentTypes, singleContentType } from '@/config'
import { nextTick } from 'vue'
import {
  getTitleGroup,
  linkTitleGroupsInMasterGroup,
  type AffiliatedArtistHierarchy,
  ContentType,
  type ExternalDBData,
  type Language,
  type TitleGroup,
  type TitleGroupLite,
  type UserCreatedAffiliatedArtist,
  type UserCreatedEditionGroup,
  type UploadInformation,
  type UserCreatedTitleGroup,
} from '@/services/api-schema'

const { t } = useI18n()
const titleGroupStore = useTitleGroupStore()
// the title group the upload was started from, to link the created one to
const otherPlatformId = Number(useRoute().query.other_platform_of)
const props = defineProps<{
  uploadInfo: UploadInformation
}>()
const emit = defineEmits<{
  done: [titleGroup: TitleGroup | TitleGroupLite]
  editionGroupDataFound: [editionGroup: UserCreatedEditionGroup]
  switchedToCreate: []
}>()
const action = ref<'select' | 'create'>('select')
const existingTitleGroupModalVisible = ref(false)
const existingTitleGroupId = ref(0)
// the link is one of its master group, the title can still be uploaded for another platform
const existingTitleGroupSharesLink = ref(false)

// this type is used to allow more flexibility in certain fields in the frontend forms
export type UserCreatedTitleGroupForm = Omit<UserCreatedTitleGroup, 'content_type' | 'original_language'> & {
  content_type: ContentType | null
  original_language: Language | null
  id: number
}
const initialArtistsAffiliation = ref<AffiliatedArtistHierarchy[] | UserCreatedAffiliatedArtist[]>([
  {
    artist_id: 0,
    nickname: null,
    roles: [],
    title_group_id: 0,
  },
])
const titleGroupForm = ref<UserCreatedTitleGroupForm>({
  id: 0,
  name: '',
  description: '',
  original_language: 'English',
  original_release_date: null,
  original_release_date_only_year_known: true,
  covers: [''],
  screenshots: [''],
  external_links: [''],
  category: null,
  country_from: '',
  name_aliases: [],
  affiliated_artists: [],
  tags: [],
  master_group_id: null,
  platform: null,
  trailers: [''],
  content_type: singleContentType ?? null,
})

const availableExternalSources = computed(() => {
  const contentType = titleGroupForm.value.content_type
  return contentType === null
    ? []
    : props.uploadInfo.external_sources.filter((externalSource) =>
        Object.values(externalSource.sources).some((contentTypes) => contentTypes.includes(contentType)),
      )
})

const titleGroupSelected = (titleGroup: TitleGroupLite) => {
  emit('done', titleGroup)
}
const titleGroupCreated = (titleGroup: TitleGroup | TitleGroupLite) => {
  titleGroupStore.id = titleGroup.id
  titleGroupStore.content_type = titleGroup.content_type
  if (otherPlatformId && titleGroup.content_type === ContentType.Software) {
    linkTitleGroupsInMasterGroup({ title_group_id: titleGroup.id, other_title_group_id: otherPlatformId })
  }
  emit('done', titleGroup)
}
const createNew = () => {
  action.value = 'create'
  emit('switchedToCreate')
}
const updateTitleGroupForm = (form: Partial<UserCreatedTitleGroupForm>) => {
  if (form.affiliated_artists && form.affiliated_artists.length === 0) {
    form.affiliated_artists = titleGroupForm.value.affiliated_artists
  }
  titleGroupForm.value = {
    ...titleGroupForm.value,
    ...form,
  }
  createNew()
}
// what is common to all the platforms of a software, the links, images and release date of this one are left to fill
const prefillFromOtherPlatform = (titleGroupId: number) => {
  getTitleGroup(titleGroupId).then(({ title_group, affiliated_artists }) => {
    titleGroupStore.content_type = title_group.content_type
    if (affiliated_artists.length > 0) initialArtistsAffiliation.value = affiliated_artists
    updateTitleGroupForm({
      name: title_group.name,
      name_aliases: title_group.name_aliases,
      tagline: title_group.tagline,
      description: title_group.description,
      original_language: title_group.original_language,
      country_from: title_group.country_from,
      trailers: title_group.trailers,
      category: title_group.category,
      content_type: title_group.content_type,
      tags: title_group.tags,
    })
  })
}

onMounted(() => {
  if (otherPlatformId) prefillFromOtherPlatform(otherPlatformId)
})

const externalDBDataFound = (data: ExternalDBData) => {
  if (data.existing_title_group_id) {
    existingTitleGroupId.value = data.existing_title_group_id
    existingTitleGroupSharesLink.value = !!data.title_group
    existingTitleGroupModalVisible.value = true
  }
  if (data.title_group) {
    updateTitleGroupForm(data.title_group)
  }
  initialArtistsAffiliation.value =
    data.affiliated_artists.length > 0 ? data.affiliated_artists : [{ artist_id: 0, nickname: null, roles: [], title_group_id: 0 }]
  if (data.edition_group) {
    const editionGroup = data.edition_group
    nextTick().then(() => emit('editionGroupDataFound', editionGroup))
  }
}
</script>
<style scoped>
.input {
  margin-bottom: 1rem;
}
.name-input {
  width: 40%;
}
.select {
  width: 200px;
}
.external-db-inputs {
  display: flex;
  align-items: center;
  .external-db-input {
    margin-right: 0.5rem;
  }
}
.select-content-type {
  margin-top: 0;
}
</style>
