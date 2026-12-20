<template>
  <DataTable :value="[check]" size="small" tableStyle="table-layout: fixed">
    <Column field="provider" :header="t('user_registration_ip.provider')" style="width: 8em">
      <template #body="{ data }">
        {{ data.provider }}
        <div class="md:hidden muted">
          <div>{{ location(data) }}</div>
          <div>{{ [data.asn, data.organization].filter(Boolean).join(' ') }}</div>
          <span v-for="flag in flags" :key="flag" class="white-space-nowrap mr-2">
            {{ t(`user_registration_ip.${flag}`) }}: <span :class="{ flagged: data[flag] }">{{ flagLabel(data[flag]) }}</span>
          </span>
        </div>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('user_registration_ip.location')">
      <template #body="{ data }">{{ location(data) }}</template>
    </Column>
    <Column class="desktop-only" :header="t('user_registration_ip.network')">
      <template #body="{ data }">{{ [data.asn, data.organization].filter(Boolean).join(' ') }}</template>
    </Column>
    <Column v-for="flag in flags" :key="flag" class="desktop-only" :header="t(`user_registration_ip.${flag}`)" style="width: 5em">
      <template #body="{ data }">
        <span :class="{ flagged: data[flag] }">{{ flagLabel(data[flag]) }}</span>
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import DataTable from 'primevue/datatable'
import Column from 'primevue/column'
import type { IpCheckResult } from '@/services/api-schema'

const { t } = useI18n()

defineProps<{
  check: IpCheckResult & { provider?: string | null }
}>()

const flags = ['is_vpn', 'is_proxy', 'is_tor', 'is_hosting'] as const

const location = (result: IpCheckResult) => {
  const place = [result.city, result.region, result.country].filter(Boolean).join(', ')
  return result.country_code ? `${place} (${result.country_code})` : place
}

// null when the provider does not report it
const flagLabel = (value?: boolean | null) => (value == null ? '?' : t(value ? 'general.yes' : 'general.no'))
</script>

<style scoped>
.flagged {
  color: var(--p-red-400);
  font-weight: bold;
}
</style>
