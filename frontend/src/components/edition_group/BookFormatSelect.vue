<template>
  <component :is="multiple ? MultiSelect : Select" :options="Object.values(BookFormat)" size="small">
    <template v-if="!multiple" #value="slotProps">
      <span v-if="slotProps.value" class="inline-flex align-items-center gap-1"><i v-bind="icon(slotProps.value)" />{{ slotProps.value }}</span>
      <span v-else>{{ slotProps.placeholder }}</span>
    </template>
    <template #option="slotProps">
      <span class="inline-flex align-items-center gap-1"><i v-bind="icon(slotProps.option)" />{{ slotProps.option }}</span>
    </template>
  </component>
</template>

<script setup lang="ts">
import Select from 'primevue/select'
import MultiSelect from 'primevue/multiselect'
import { bookFormatIcons, iconAttributes } from '@/services/helpers'
import { BookFormat } from '@/services/api-schema'

// v-model and the other Select/MultiSelect props fall through to it
defineProps<{
  multiple?: boolean
}>()

const icon = (bookFormat: BookFormat) => iconAttributes(bookFormatIcons[bookFormat])
</script>
