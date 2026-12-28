<template>
  <ContentContainer class="top-container" :containerTitle>
    <div v-if="loading" class="items" aria-hidden="true">
      <div v-for="n in 10" :key="n">
        <CoverSkeleton />
        <div v-if="named">&nbsp;</div>
        <div class="snatches">&nbsp;</div>
      </div>
    </div>
    <div v-else-if="items?.length" class="items">
      <div v-for="(item, index) in items" :key="index">
        <slot :item></slot>
        <div class="snatches">
          <span class="font-bold">#{{ index + 1 }}</span>
          <span v-tooltip.bottom="t('top.snatches_over_the_period')"><i class="pi pi-download" /> {{ formatNumber(item.snatches) }}</span>
        </div>
      </div>
    </div>
    <div v-else-if="items" class="text-center">{{ t('top.no_snatches') }}</div>
  </ContentContainer>
</template>

<script setup lang="ts" generic="Item extends { snatches: number }">
import { ref, watch, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import ContentContainer from '@/components/ContentContainer.vue'
import CoverSkeleton from '@/components/CoverSkeleton.vue'
import type { GetTopTitleGroupsOfCustomPeriodRequest, GetTopTitleGroupsRequest } from '@/services/api-schema'
import { formatDateToLocalString, formatNumber } from '@/services/helpers'
import type { TopSelection } from '@/services/top'

const { t } = useI18n()

const props = defineProps<
  TopSelection & {
    fetchTop: (request: GetTopTitleGroupsRequest) => Promise<Item[]>
    fetchTopOfCustomPeriod: (request: GetTopTitleGroupsOfCustomPeriodRequest) => Promise<Item[]>
    /** The items have a line of text under their image, which is reserved while they load */
    named?: boolean
  }
>()

defineSlots<{ default(props: { item: Item }): unknown }>()

/** null until the request succeeds, so that a failed one isn't displayed as an empty top */
const items: Ref<Item[] | null> = ref(null)
const loading = ref(false)

const fetchItems = () => {
  const { period, tagFilter } = props
  return typeof period === 'string'
    ? props.fetchTop({ period, ...tagFilter })
    : props.fetchTopOfCustomPeriod({ from: formatDateToLocalString(period.from), to: formatDateToLocalString(period.to), ...tagFilter })
}

watch(
  () => [props.period, props.tagFilter],
  (_new, _old, onCleanup) => {
    // a slow top must not replace the one of the filters selected since
    let outdated = false
    onCleanup(() => (outdated = true))

    loading.value = true
    items.value = null
    fetchItems()
      .then((data) => {
        if (!outdated) items.value = data
      })
      .finally(() => {
        if (!outdated) loading.value = false
      })
  },
  { immediate: true },
)
</script>

<style scoped>
.items {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 1rem 0.5rem;
}
.snatches {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  column-gap: 0.5rem;
  margin-top: 0.25rem;
}
/* lets the hover card of the covers on the first row go past the container's top edge */
.top-container.content-container {
  overflow: visible;
}
</style>
