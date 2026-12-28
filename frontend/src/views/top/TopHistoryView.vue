<template>
  <TopTabs v-slot="{ tab, topComponent }">
    <ContentContainer>
      <div class="flex flex-column align-items-center gap-3">
        <CustomPeriodInputs :modelValue="period" @update:modelValue="router.push({ query: { tab, ...customPeriodToQuery($event), ...tagFilter } })" />
        <TagFilterInputs :modelValue="tagFilter" @update:modelValue="router.push({ query: { tab, ...customPeriodToQuery(period), ...$event } })" />
        <RouterLink :to="{ path: '/top', query: { tab, ...tagFilter } }">
          <Button :label="t('top.current_top')" icon="pi pi-trophy" size="small" />
        </RouterLink>
      </div>
    </ContentContainer>
    <component
      :is="topComponent"
      :containerTitle="
        t(`top.${tab}.${period.type === 'month' || period.type === 'year' ? 'most_snatched_in' : 'most_snatched_for'}`, { period: customPeriodLabel(period) })
      "
      :period
      :tagFilter
    />
  </TopTabs>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { Button } from 'primevue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import ContentContainer from '@/components/ContentContainer.vue'
import CustomPeriodInputs from '@/components/top/CustomPeriodInputs.vue'
import TagFilterInputs from '@/components/top/TagFilterInputs.vue'
import TopTabs from '@/components/top/TopTabs.vue'
import { customPeriodFromQuery, customPeriodLabel, customPeriodToQuery, tagFilterFromQuery } from '@/services/top'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const period = computed(() => customPeriodFromQuery(route.query))
const tagFilter = computed(() => tagFilterFromQuery(route.query))
</script>
