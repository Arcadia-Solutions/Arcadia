<template>
  <TopTabs v-slot="{ tab, topComponent }">
    <ContentContainer>
      <div class="flex flex-column align-items-center gap-3">
        <TagFilterInputs :modelValue="tagFilter" @update:modelValue="router.push({ query: { tab, ...$event } })" />
        <RouterLink :to="{ path: '/top/history', query: { tab, ...tagFilter } }">
          <Button :label="t('top.top_history')" icon="pi pi-history" size="small" />
        </RouterLink>
      </div>
    </ContentContainer>
    <component :is="topComponent" v-for="period in TopPeriod" :key="period" :containerTitle="t(`top.${tab}.${period}`)" :period :tagFilter />
  </TopTabs>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { Button } from 'primevue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import ContentContainer from '@/components/ContentContainer.vue'
import TagFilterInputs from '@/components/top/TagFilterInputs.vue'
import TopTabs from '@/components/top/TopTabs.vue'
import { TopPeriod } from '@/services/api-schema'
import { tagFilterFromQuery } from '@/services/top'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const tagFilter = computed(() => tagFilterFromQuery(route.query))
</script>
