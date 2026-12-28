<template>
  <div class="tag-filter">
    <TitleGroupTagsInput
      class="tags"
      :modelValue="tagFilter.tags"
      :placeholder="t('top.filter_by_tag')"
      existingTagsOnly
      @update:modelValue="tagFilter = { ...tagFilter, tags: $event }"
    />
    <SelectButton
      :modelValue="tagFilter.tag_match_mode"
      :options="Object.values(TagMatchMode)"
      :optionLabel="(mode) => t(`top.${mode}_tags`)"
      :allowEmpty="false"
      size="small"
      @update:modelValue="tagFilter = { ...tagFilter, tag_match_mode: $event }"
    />
  </div>
</template>

<script setup lang="ts">
import { SelectButton } from 'primevue'
import { useI18n } from 'vue-i18n'
import TitleGroupTagsInput from '@/components/TitleGroupTagsInput.vue'
import { TagMatchMode } from '@/services/api-schema'
import type { TagFilter } from '@/services/top'

const { t } = useI18n()

const tagFilter = defineModel<TagFilter>({ required: true })
</script>

<style scoped>
.tag-filter {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 1rem;
}
.tag-filter .tags {
  margin-top: 0;
}
</style>
