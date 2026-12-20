<template>
  <DataTable
    :value="loading ? [] : staffPMs"
    :sortField
    :sortOrder
    @sort="onSort"
    :rowClass="(pm) => (isPMReadOrResolved(pm) ? '' : 'bg-unread')"
    tableStyle="table-layout: fixed"
  >
    <template #empty>
      <SkeletonList v-if="loading" :count="10" height="2.5rem" class="gap-2" />
    </template>
    <Column :header="t('conversation.subject')" field="subject" sortable>
      <template #body="slotProps">
        <RouterLink :to="`/staff-pm/${slotProps.data.id}`" @click="isPMReadOrResolved(slotProps.data) ? null : (notificationsStore.staff_pm_messages -= 1)">
          {{ slotProps.data.subject }}
        </RouterLink>
        <div class="md:hidden muted">
          <UsernameEnriched :user="slotProps.data.created_by" />
          ·
          <span class="white-space-nowrap"
            ><TimeAgo :date="slotProps.data.last_message.created_at" /> {{ t('general.by') }} <UsernameEnriched :user="slotProps.data.last_message.created_by"
          /></span>
          · <i :class="slotProps.data.resolved ? 'pi pi-check' : 'pi pi-times'" v-tooltip.top="t('staff_pm.resolved')" />
        </div>
      </template>
    </Column>
    <Column class="desktop-only" :header="t('conversation.last_message')" field="last_message.created_at" sortable style="width: 22em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.last_message.created_at" />
        {{ t('general.by') }}
        <UsernameEnriched :user="slotProps.data.last_message.created_by" displayAllInfo />
      </template>
    </Column>
    <Column class="desktop-only" :header="t('general.started')" field="created_at" sortable style="width: 8em">
      <template #body="slotProps">
        <TimeAgo :date="slotProps.data.created_at" />
      </template>
    </Column>
    <Column class="desktop-only" :header="t('general.created_by')" field="created_by.username" sortable style="width: 14em">
      <template #body="slotProps">
        <UsernameEnriched :user="slotProps.data.created_by" displayAllInfo />
      </template>
    </Column>
    <Column class="desktop-only" :header="t('staff_pm.resolved')" field="resolved" sortable style="width: 7em">
      <template #body="slotProps">
        <i v-if="slotProps.data.resolved" class="pi pi-check" />
        <i v-else class="pi pi-times" />
      </template>
    </Column>
  </DataTable>
</template>

<script setup lang="ts">
import TimeAgo from '@/components/TimeAgo.vue'
import { listStaffPMs, OrderByDirection, type StaffPmOverview } from '@/services/api-schema'
import { useSortQuery } from '@/composables/useSortQuery'
import { useNotificationsStore } from '@/stores/notifications'
import { useUserStore } from '@/stores/user'
import { Column, DataTable } from 'primevue'
import { ref } from 'vue'
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import UsernameEnriched from '../user/UsernameEnriched.vue'
import SkeletonList from '../SkeletonList.vue'

const { t } = useI18n()
const notificationsStore = useNotificationsStore()
const { sortField, sortOrder, onSort } = useSortQuery(
  ['subject', 'last_message.created_at', 'created_at', 'created_by.username', 'resolved'] as const,
  null,
  OrderByDirection.Asc,
)

const loading = ref(true)

const staffPMs = ref<StaffPmOverview[]>([])

const isPMReadOrResolved = (p: StaffPmOverview) => {
  const userId = useUserStore().id
  return p.last_message.created_by.id === userId || p.resolved
}

onMounted(() => {
  listStaffPMs()
    .then((data) => (staffPMs.value = data))
    .finally(() => (loading.value = false))
})
</script>

<style scoped></style>
