<template>
  <div class="flex justify-content-center mb-2">
    <SelectButton v-model="titleGroupPreview" :options="['table', 'cover-only']" :allowEmpty="false" size="small">
      <template #option="{ option }">
        <i
          :class="option === 'table' ? 'pi pi-list' : 'pi pi-th-large'"
          v-tooltip.top="t(option === 'table' ? 'title_group.list_view' : 'title_group.cover_view')"
        />
      </template>
    </SelectButton>
  </div>
</template>

<script lang="ts">
import { ref, watch } from 'vue'

const STORAGE_KEY = 'arcadia_title_group_preview'

// Shared by every list so the chosen view sticks across pages and reloads
export const titleGroupPreview = ref<'table' | 'cover-only'>(localStorage.getItem(STORAGE_KEY) === 'cover-only' ? 'cover-only' : 'table')
watch(titleGroupPreview, (mode) => localStorage.setItem(STORAGE_KEY, mode))
</script>

<script setup lang="ts">
import SelectButton from 'primevue/selectbutton'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
</script>
