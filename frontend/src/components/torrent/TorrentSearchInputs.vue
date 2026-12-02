<template>
  <ContentContainer>
    <div id="torrent-search-inputs" @keydown.enter="submitOnEnter">
      <div class="line">
        <FloatLabel>
          <InputText class="title-group-name" size="small" v-model="searchForm.title_group_name" name="title_group_name" />
          <label for="title_group_name">{{ t('general.search_terms') }}</label>
        </FloatLabel>
        <SelectButton v-model="advancedFiltersOpen" :options="[false, true]" :allowEmpty="false" size="small" class="ml-auto">
          <template #option="{ option }">
            <i :class="option ? 'pi pi-sliders-h' : 'pi pi-search'" v-tooltip.top="t(option ? 'general.advanced_filters' : 'general.basic_filters')" />
          </template>
        </SelectButton>
      </div>
      <div class="line">
        <div class="tag-query-wrapper">
          <FloatLabel>
            <Textarea
              size="small"
              v-model="searchForm.title_group_tags"
              name="title_group_tags"
              :rows="2"
              class="tag-query"
              v-tooltip.top="t('general.supports_full_boolean_search')"
              @input="searchTags"
              @keydown="onTagQueryKeydown"
              @blur="foundTags = []"
            />
            <label for="title_group_tags">{{ t('general.tags') }}</label>
          </FloatLabel>
          <Listbox
            v-if="foundTags.length > 0"
            :modelValue="foundTags[highlightedTagIndex]"
            :options="foundTags"
            optionLabel="name"
            class="tag-suggestions"
            @update:modelValue="tagSuggestionSelected"
            @mousedown.prevent
          >
            <template #option="{ option }">
              <span v-tooltip.right="option.synonyms.length > 0 ? `${t('general.synonym', option.synonyms.length)}: ${option.synonyms.join(', ')}` : null">
                {{ option.name }}
              </span>
            </template>
          </Listbox>
        </div>
      </div>
      <div class="line" :id="simpleSortLineId" />
      <!-- the sorting stays below the tags in the simple search, and in its own line among the advanced filters -->
      <Teleport defer :to="advancedFiltersOpen ? `#${advancedSortLineId}` : `#${simpleSortLineId}`">
        <FloatLabel>
          <Dropdown v-model="sortBy" :options="sortByOptions" optionLabel="label" size="small" input-id="sortByDropdown" />
          <label for="sortByDropdown">{{ t('general.sort_by') }}</label>
        </FloatLabel>
        <FloatLabel>
          <Dropdown
            v-model="searchForm.order_by_direction"
            :options="getOrderByDirectionOptions(t)"
            optionLabel="label"
            optionValue="value"
            size="small"
            input-id="orderDropdown"
          />
          <label for="orderDropdown">{{ t('general.order_by') }}</label>
        </FloatLabel>
      </Teleport>
      <div v-if="activeFilters.length > 0" class="flex flex-wrap gap-2">
        <Chip v-for="filter in activeFilters" :key="filter.label" :label="`${filter.label}: ${filter.value}`" removable @remove="removeFilter(filter)" />
      </div>
      <div v-show="advancedFiltersOpen">
        <div class="line">
          <FloatLabel>
            <InputNumber size="small" v-model="searchForm.torrent_snatched_by_id" name="snatched_by_user_id" />
            <label for="snatched_by_user_id">{{ t('torrent.snatched_by_user_id') }}</label>
          </FloatLabel>
          <FloatLabel>
            <InputNumber size="small" v-model="searchForm.torrent_created_by_id" name="uploaded_by_user_id" />
            <label for="uploaded_by_user_id">{{ t('torrent.uploaded_by_user_id') }}</label>
          </FloatLabel>
          <FloatLabel>
            <MultiSelect
              v-model="searchForm.title_group_content_type"
              :options="contentTypeOptions"
              optionLabel="label"
              optionValue="value"
              size="small"
              input-id="contentTypeSelect"
              display="chip"
              class="scrollable-chips"
            />
            <label for="contentTypeSelect">{{ t('title_group.content_type.content_type') }}</label>
          </FloatLabel>
          <FloatLabel>
            <MultiSelect
              v-model="searchForm.title_group_category"
              :options="getSelectableTitleGroupCategories()"
              size="small"
              input-id="categorySelect"
              display="chip"
              class="scrollable-chips"
            />
            <label for="categorySelect">{{ t('general.category') }}</label>
          </FloatLabel>
          <FloatLabel>
            <MultiSelect
              v-model="searchForm.edition_group_source"
              :options="getSelectableSources()"
              size="small"
              input-id="sourceSelect"
              display="chip"
              class="scrollable-chips"
            />
            <label for="sourceSelect">{{ t('edition_group.source') }}</label>
          </FloatLabel>
          <FloatLabel>
            <MultiSelect
              v-model="searchForm.torrent_video_resolution"
              :options="getSelectableVideoResolutions()"
              size="small"
              input-id="videoResolutionSelect"
              display="chip"
              class="scrollable-chips"
            />
            <label for="videoResolutionSelect">{{ t('torrent.video_resolution') }}</label>
          </FloatLabel>
          <FloatLabel>
            <MultiSelect
              v-model="searchForm.torrent_language"
              :options="getLanguages()"
              size="small"
              input-id="languageSelect"
              display="chip"
              filter
              class="scrollable-chips"
            />
            <label for="languageSelect">{{ t('general.language', 2) }}</label>
          </FloatLabel>
        </div>
        <div class="line" :id="advancedSortLineId" />
        <div class="line">
          <FloatLabel>
            <Dropdown
              v-model="searchForm.torrent_staff_checked"
              :options="staffOptionChoices"
              optionLabel="label"
              optionValue="value"
              :placeholder="t('general.both')"
              size="small"
              style="width: 10em"
              class="p-inputwrapper-filled"
            />
            <label>{{ t('torrent.staff_checked') }}</label>
          </FloatLabel>
          <FloatLabel>
            <Dropdown
              v-model="searchForm.torrent_reported"
              :options="staffOptionChoices"
              optionLabel="label"
              optionValue="value"
              :placeholder="t('general.both')"
              size="small"
              class="p-inputwrapper-filled"
            />
            <label>{{ t('general.reported') }}</label>
          </FloatLabel>
          <FloatLabel>
            <Dropdown
              v-model="searchForm.torrent_trumpable"
              :options="staffOptionChoices"
              optionLabel="label"
              optionValue="value"
              :placeholder="t('general.both')"
              size="small"
              class="p-inputwrapper-filled"
            />
            <label>{{ t('torrent.trumpable') }}</label>
          </FloatLabel>
        </div>
        <div class="flex align-items-center gap-2 mt-1">
          <Checkbox
            v-model="searchForm.title_group_include_empty_groups"
            binary
            inputId="title_group_include_empty_groups"
            name="title_group_include_empty_groups"
          />
          <label for="title_group_include_empty_groups">{{ t('title_group.include_empty_title_groups') }}</label>
        </div>
      </div>
      <div class="flex justify-content-center gap-2 mt-3" v-if="!hideSearchButton">
        <Button :loading :label="t('general.search')" @click="search" />
        <Button :label="t('general.reset')" severity="secondary" @click="reset" />
      </div>
      <div class="flex justify-content-left" v-if="props.totalResults !== undefined">
        {{ t('general.results', [props.totalResults], props.totalResults) }}
      </div>
    </div>
  </ContentContainer>
</template>

<script setup lang="ts">
import { ref, computed, watch, nextTick, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import ContentContainer from '../ContentContainer.vue'
import InputText from 'primevue/inputtext'
import FloatLabel from 'primevue/floatlabel'
import Button from 'primevue/button'
import { Checkbox, Chip, Dropdown, InputNumber, Listbox, MultiSelect, SelectButton, Textarea } from 'primevue'
import { useRouter } from 'vue-router'
import { searchTitleGroupTagsLite, TorrentSearchOrderByColumn, type TitleGroupTagLite, type TorrentSearch } from '@/services/api-schema'
import { getOrderByDirectionOptions, getSelectableContentTypes, getSelectableVideoResolutions, getLanguages } from '@/services/helpers'
import { Source, TitleGroupCategory } from '@/services/api-schema'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { publicRatingWebsites } from '@/config'

const { t } = useI18n()
const router = useRouter()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()

const contentTypeOptions = computed(() => getSelectableContentTypes().map((ct) => ({ label: t(`title_group.content_type.${ct}`), value: ct })))
const getSelectableSources = () => Object.values(Source)
const getSelectableTitleGroupCategories = () => Object.values(TitleGroupCategory)

const props = defineProps<{
  loading: boolean
  initialForm: TorrentSearch
  hideSearchButton?: boolean
  totalResults?: number
}>()

const staffOptionChoices = ref([
  { label: t('general.yes'), value: true },
  { label: t('general.no'), value: false },
  { label: t('general.both'), value: null },
])

const searchForm = ref<TorrentSearch>({
  title_group_name: '',
  title_group_tags: null,
  title_group_include_empty_groups: false,
  title_group_content_type: [],
  title_group_category: [],
  edition_group_source: [],
  torrent_created_by_id: null,
  torrent_snatched_by_id: null,
  torrent_staff_checked: false,
  torrent_reported: null,
  torrent_trumpable: null,
  torrent_language: [],
  torrent_video_resolution: [],
  page: 1,
  page_size: 4,
  order_by_column: 'torrent_created_at',
  order_by_direction: 'desc',
  order_by_public_rating_domain: null,
})
// the tag query supports boolean operators, so the autocompletion only completes the tag under the cursor
const tagSeparators = '&|!() \t\n'
const tagQueryTextarea = ref<HTMLTextAreaElement | null>(null)
const foundTags = ref<TitleGroupTagLite[]>([])
const highlightedTagIndex = ref(0)
let currentTagStart = 0
let currentTagEnd = 0

const searchTags = (event: Event) => {
  if (!(event.target instanceof HTMLTextAreaElement)) {
    return
  }
  tagQueryTextarea.value = event.target
  const query = event.target.value
  const cursorPosition = event.target.selectionStart

  currentTagStart = cursorPosition
  while (currentTagStart > 0 && !tagSeparators.includes(query[currentTagStart - 1])) {
    currentTagStart--
  }
  currentTagEnd = cursorPosition
  while (currentTagEnd < query.length && !tagSeparators.includes(query[currentTagEnd])) {
    currentTagEnd++
  }

  const tagName = query.slice(currentTagStart, currentTagEnd)
  if (tagName === '') {
    foundTags.value = []
    return
  }
  searchTitleGroupTagsLite({ name: tagName, page: 1, page_size: 10 }).then((tags) => {
    foundTags.value = tags.results
    highlightedTagIndex.value = 0
  })
}

// the listbox deselects (emits null) when the already highlighted suggestion is clicked
const tagSuggestionSelected = (tag: TitleGroupTagLite | null) => {
  selectTag(tag ?? foundTags.value[highlightedTagIndex.value])
}

const selectTag = (tag: TitleGroupTagLite) => {
  const query = searchForm.value.title_group_tags ?? ''
  const suffix = query.slice(currentTagEnd)
  searchForm.value.title_group_tags = query.slice(0, currentTagStart) + tag.name + (suffix.startsWith(' ') ? '' : ' ') + suffix
  foundTags.value = []
  // place the cursor after the space following the completed tag
  const cursorPosition = currentTagStart + tag.name.length + 1
  nextTick(() => {
    tagQueryTextarea.value?.focus()
    tagQueryTextarea.value?.setSelectionRange(cursorPosition, cursorPosition)
  })
}

const onTagQueryKeydown = (event: KeyboardEvent) => {
  if (foundTags.value.length === 0) {
    return
  }
  if (event.key === 'ArrowDown') {
    event.preventDefault()
    highlightedTagIndex.value = (highlightedTagIndex.value + 1) % foundTags.value.length
  } else if (event.key === 'ArrowUp') {
    event.preventDefault()
    highlightedTagIndex.value = (highlightedTagIndex.value - 1 + foundTags.value.length) % foundTags.value.length
  } else if (event.key === 'Enter') {
    event.preventDefault()
    selectTag(foundTags.value[highlightedTagIndex.value])
  } else if (event.key === 'Escape') {
    foundTags.value = []
  }
}

// the public ratings and their votes are sorted by website, so an option is a column and the domain of a website
const sortByOptions = computed(() => {
  const options: { label: string; column: TorrentSearchOrderByColumn; domain: string | null }[] = [
    { label: t('torrent.created_at'), column: TorrentSearchOrderByColumn.TorrentCreatedAt, domain: null },
    { label: t('torrent.size'), column: TorrentSearchOrderByColumn.TorrentSize, domain: null },
    { label: t('title_group.original_release_date'), column: TorrentSearchOrderByColumn.TitleGroupOriginalReleaseDate, domain: null },
    { label: t('torrent.snatched'), column: TorrentSearchOrderByColumn.TorrentSnatched, domain: null },
    { label: t('torrent.seeders'), column: TorrentSearchOrderByColumn.TorrentSeeders, domain: null },
    { label: t('torrent.leecher', 2), column: TorrentSearchOrderByColumn.TorrentLeechers, domain: null },
    {
      label: t('title_group.rating_of', { name: publicArcadiaSettings.user_rating_label }),
      column: TorrentSearchOrderByColumn.TitleGroupUserRatingAverage,
      domain: null,
    },
    {
      label: t('title_group.rating_votes_of', { name: publicArcadiaSettings.user_rating_label }),
      column: TorrentSearchOrderByColumn.TitleGroupUserRatingCount,
      domain: null,
    },
    ...publicRatingWebsites
      .filter(({ rating_scale }) => rating_scale)
      .flatMap(({ name, domain }) => [
        { label: t('title_group.rating_of', { name }), column: TorrentSearchOrderByColumn.TitleGroupPublicRating, domain },
        { label: t('title_group.rating_votes_of', { name }), column: TorrentSearchOrderByColumn.TitleGroupPublicRatingVotes, domain },
      ]),
    {
      label: `${publicArcadiaSettings.bonus_points_alias} ${t('torrent.snatch_cost')}`,
      column: TorrentSearchOrderByColumn.TorrentBonusPointsSnatchCost,
      domain: null,
    },
  ]
  if (searchForm.value.torrent_snatched_by_id != null) {
    options.push({ label: t('torrent.snatched_at'), column: TorrentSearchOrderByColumn.TorrentSnatchedAt, domain: null })
  }
  return options
})
const sortBy = computed({
  get: () =>
    sortByOptions.value.find(
      ({ column, domain }) => column === searchForm.value.order_by_column && domain === (searchForm.value.order_by_public_rating_domain ?? null),
    ),
  set: (option) => {
    if (!option) return
    searchForm.value.order_by_column = option.column
    searchForm.value.order_by_public_rating_domain = option.domain
  },
})

// the criteria form of a badge has no search button, so it stays open and never searches
const advancedFiltersOpen = ref(props.hideSearchButton)
const simpleSortLineId = useId()
const advancedSortLineId = useId()

type ActiveFilter = { label: string; value: string | null; clear: () => void }
const activeFilters = computed(() => {
  const form = searchForm.value
  const list = (values: string[] | undefined) => (values && values.length > 0 ? values.join(', ') : null)
  const yesNo = (value: boolean | null | undefined) => (value == null ? null : t(value ? 'general.yes' : 'general.no'))
  const filters: ActiveFilter[] = [
    { label: t('torrent.snatched_by_user_id'), value: form.torrent_snatched_by_id?.toString() ?? null, clear: () => (form.torrent_snatched_by_id = null) },
    { label: t('torrent.uploaded_by_user_id'), value: form.torrent_created_by_id?.toString() ?? null, clear: () => (form.torrent_created_by_id = null) },
    {
      label: t('title_group.content_type.content_type'),
      value: list(form.title_group_content_type?.map((ct) => t(`title_group.content_type.${ct}`))),
      clear: () => (form.title_group_content_type = []),
    },
    { label: t('general.category'), value: list(form.title_group_category), clear: () => (form.title_group_category = []) },
    { label: t('edition_group.source'), value: list(form.edition_group_source), clear: () => (form.edition_group_source = []) },
    { label: t('torrent.video_resolution'), value: list(form.torrent_video_resolution), clear: () => (form.torrent_video_resolution = []) },
    { label: t('general.language', 2), value: list(form.torrent_language), clear: () => (form.torrent_language = []) },
    { label: t('torrent.staff_checked'), value: yesNo(form.torrent_staff_checked), clear: () => (form.torrent_staff_checked = null) },
    { label: t('general.reported'), value: yesNo(form.torrent_reported), clear: () => (form.torrent_reported = null) },
    { label: t('torrent.trumpable'), value: yesNo(form.torrent_trumpable), clear: () => (form.torrent_trumpable = null) },
    {
      label: t('title_group.include_empty_title_groups'),
      value: form.title_group_include_empty_groups ? t('general.yes') : null,
      clear: () => (form.title_group_include_empty_groups = false),
    },
  ]
  return filters.filter(({ value }) => value !== null)
})
const removeFilter = (filter: ActiveFilter) => {
  filter.clear()
  if (!props.hideSearchButton) {
    changePage(1)
  }
}

// the dropdowns prevent the default action of the Enter key when they handle it, and Shift+Enter adds a line to the tags
const submitOnEnter = (event: KeyboardEvent) => {
  if (props.hideSearchButton || event.defaultPrevented || event.shiftKey || event.target instanceof HTMLButtonElement) {
    return
  }
  event.preventDefault()
  search()
}

// the views fill the form from the url query, an empty one gives their defaults
const reset = () => {
  searchForm.value = { ...props.initialForm }
  router.push({ query: {} })
}

const changePage = (page: number) => {
  searchForm.value.page = page
  search()
}
const search = () => {
  router.push({
    query: Object.fromEntries(Object.entries(searchForm.value).map(([k, v]) => [k, typeof v === 'boolean' ? String(v) : v])),
  })
  // a search will be triggered by the query changes through a watcher
}
defineExpose({
  searchForm,
  changePage,
})

watch(
  () => props.initialForm,
  (newForm) => {
    searchForm.value = { ...newForm }
  },
  { immediate: true },
)

watch(
  () => searchForm.value,
  (newVal, oldVal) => {
    // ignore if only `page` changed
    if (newVal.page === oldVal.page) {
      searchForm.value.page = 1
    }
  },
  { deep: true },
)

watch(
  () => searchForm.value.torrent_snatched_by_id,
  (newVal) => {
    if (newVal == null && searchForm.value.order_by_column === TorrentSearchOrderByColumn.TorrentSnatchedAt) {
      searchForm.value.order_by_column = TorrentSearchOrderByColumn.TorrentCreatedAt
    }
  },
  { immediate: true },
)
</script>

<style>
.title-group-name {
  width: 40em;
}
.tag-query {
  width: 30em;
}
.tag-query-wrapper {
  position: relative;
}
.tag-suggestions {
  position: absolute;
  z-index: 1000;
}
.dropdown {
  display: flex;
  align-items: center;
  margin-right: 0.5rem;
  label {
    margin-right: 0.25rem;
  }
}
.staff-options {
  display: flex;
}
.scrollable-chips {
  min-width: 12em;
  max-width: 20em;
}
.scrollable-chips .p-multiselect-label {
  display: flex;
  flex-wrap: nowrap;
  overflow-x: auto;
  gap: 0.25rem;
}
</style>
