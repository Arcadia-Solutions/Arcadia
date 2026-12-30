<template>
  <div class="custom-period">
    <SelectButton
      :modelValue="period.type"
      :options="[...customPeriodTypes]"
      :optionLabel="(type) => t(`top.${type}`)"
      :allowEmpty="false"
      size="small"
      @update:modelValue="typeSelected"
    />
    <!-- the key recreates the calendar, so that it doesn't keep the view and the selection of the previous period -->
    <DatePicker
      :key="period.type"
      :modelValue="period.type === 'range' ? [period.from, period.to] : period.from"
      :selectionMode="period.type === 'range' ? 'range' : 'single'"
      :view="period.type === 'range' || period.type === 'day' ? 'date' : period.type"
      :dateFormat="period.type === 'year' ? 'yy' : period.type === 'month' ? 'yy-mm' : 'yy-mm-dd'"
      :maxDate="new Date()"
      :manualInput="false"
      :aria-label="t('stats.period')"
      v-tooltip.top="t('top.dates_in_utc')"
      showIcon
      size="small"
      @update:modelValue="dateSelected"
    />
  </div>
</template>

<script setup lang="ts">
import { DatePicker, SelectButton } from 'primevue'
import { useI18n } from 'vue-i18n'
import { customPeriodOf, customPeriodTypes, type CustomPeriod, type CustomPeriodType } from '@/services/top'

const { t } = useI18n()

const period = defineModel<CustomPeriod>({ required: true })

const typeSelected = (type: CustomPeriodType) => {
  // a range starts with the bounds of the period selected before it
  period.value = type === 'range' ? { ...period.value, type } : customPeriodOf(type, period.value.from)
}

const dateSelected = (selection: Date | Date[] | (Date | null)[] | null | undefined) => {
  if (Array.isArray(selection)) {
    const [from, to] = selection
    // the end of the range is null until it is selected
    if (from && to) period.value = { type: 'range', from, to }
  } else if (selection && period.value.type !== 'range') {
    period.value = customPeriodOf(period.value.type, selection)
  }
}
</script>

<style scoped>
.custom-period {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 1rem;
}
</style>
