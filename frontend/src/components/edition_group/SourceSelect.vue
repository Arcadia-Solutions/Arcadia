<template>
  <component :is="multiple ? MultiSelect : Select" :options size="small">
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
import { iconAttributes, sourceIcons } from '@/services/helpers'
import type { Source } from '@/services/api-schema'

// v-model and the other Select/MultiSelect props fall through to it
defineProps<{
  options: Source[]
  multiple?: boolean
}>()

const icon = (source: Source) => iconAttributes(sourceIcons[source])
</script>
