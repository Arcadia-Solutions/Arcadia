<template>
  <TopContainer v-slot="{ item }" v-bind="props" :fetchTop="getTopTitleGroups" :fetchTopOfCustomPeriod="getTopTitleGroupsOfCustomPeriod">
    <TitleGroupPreviewCoverOnly :titleGroup="item.title_group" />
  </TopContainer>
</template>

<script setup lang="ts">
import TopContainer from './TopContainer.vue'
import TitleGroupPreviewCoverOnly from '@/components/title_group/TitleGroupPreviewCoverOnly.vue'
import { getTopTitleGroups, getTopTitleGroupsOfCustomPeriod } from '@/services/api-schema'
import type { TopSelection } from '@/services/top'

const props = defineProps<TopSelection>()
</script>
