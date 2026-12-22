<template>
  <div class="user-classes-table">
    <div class="actions text-center mb-3" style="color: var(--p-text-color)">
      <i class="pi pi-plus cursor-pointer" v-tooltip.top="t('user_class.create_user_class')" @click="openDialog()" />
    </div>
    <div class="overflow-hidden" style="max-width: 100%">
      <DataTable :value="tableRows" :loading="loading" scrollable scrollHeight="80vh" size="small" class="flipped-table" tableStyle="table-layout: fixed">
        <Column field="attribute" :header="t('user_class.user_class', 1)" frozen style="width: 15em" bodyStyle="font-weight: bold">
          <template #body="slotProps">
            {{ slotProps.data.attribute }}
            <p v-if="slotProps.data.type === 'forum_items'" class="hint">{{ t('user_class.allowed_forum_items_hint') }}</p>
          </template>
        </Column>
        <Column v-for="userClass in userClasses" :key="userClass.name" style="width: 17em" bodyStyle="text-align:right">
          <template #header>
            <div class="class-header text-right w-full">
              {{ userClass.name }}
              <i
                v-tooltip.top="t('general.edit')"
                class="action pi pi-pen-to-square"
                @click="openDialog(userClass)"
                v-if="useUserStore().permissions.includes('edit_user_class')"
              />
            </div>
          </template>
          <template #body="slotProps">
            <span v-if="slotProps.data.type === 'boolean'">
              <i v-if="slotProps.data[userClass.name]" class="pi pi-check" style="color: var(--p-green-400)" />
              <i v-else class="pi pi-times" style="color: var(--p-red-400)" />
            </span>
            <span v-else-if="slotProps.data.type === 'bytes'">
              {{ bytesToReadable(slotProps.data[userClass.name]) }}
            </span>
            <span v-else-if="slotProps.data.type === 'bonus_points'">
              {{ rawToDisplayBp(slotProps.data[userClass.name], publicArcadiaSettings.bonus_points_decimal_places) }}
            </span>
            <span v-else-if="slotProps.data.type === 'ratio'">
              {{ slotProps.data[userClass.name].toFixed(2) }}
            </span>
            <div v-else-if="slotProps.data.type === 'array'" class="permissions-list">
              <div v-for="permission in slotProps.data[userClass.name]" :key="permission">
                {{ t(`user_permissions.${permission}`) }}
              </div>
            </div>
            <div v-else-if="slotProps.data.type === 'forum_items'" class="permissions-list">
              <div v-for="item in slotProps.data[userClass.name]" :key="item">{{ item }}</div>
            </div>
            <span v-else>
              {{ slotProps.data[userClass.name] }}
            </span>
          </template>
        </Column>
      </DataTable>
    </div>
    <Dialog closeOnEscape modal :header="isEditMode() ? t('user_class.edit_user_class') : t('user_class.create_user_class')" v-model:visible="dialogVisible">
      <CreateOrEditUserClassDialog :availableClasses="userClasses" :initialUserClass="userClassBeingEdited" @done="onUserClassSaved" />
    </Dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { Column, DataTable, Dialog } from 'primevue'
import { getAllUserClasses, getForum, type ForumCategoryHierarchy, type UserClass } from '@/services/api-schema'
import { bytesToReadable, rawToDisplayBp } from '@/services/helpers'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import CreateOrEditUserClassDialog from '@/components/user/CreateOrEditUserClassDialog.vue'
import { useUserStore } from '@/stores/user'

const { t } = useI18n()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()

const userClasses = ref<UserClass[]>([])
const forumCategories = ref<ForumCategoryHierarchy[]>([])
const loading = ref(true)
const dialogVisible = ref(false)
const userClassBeingEdited = ref<UserClass>()

interface TableRow {
  attribute: string
  type: 'boolean' | 'number' | 'bytes' | 'ratio' | 'text' | 'array' | 'bonus_points' | 'forum_items'
  [key: string]: UserClass[keyof UserClass]
}

const tableRows = ref<TableRow[]>([])
const isEditMode = () => !!userClassBeingEdited.value

const openDialog = (userClass?: UserClass) => {
  userClassBeingEdited.value = userClass
  dialogVisible.value = true
}

const onUserClassSaved = (savedClass: UserClass) => {
  if (userClassBeingEdited.value) {
    const index = userClasses.value.findIndex((uc) => uc.name === userClassBeingEdited.value!.name)
    if (index !== -1) userClasses.value[index] = savedClass
  } else {
    userClasses.value.push(savedClass)
  }
  buildTableRows()
  dialogVisible.value = false
}

// the restricted forum items visible to the class, mirroring the backend: an item restricted to a class is visible
// to it and to the classes promoted from it, and a sub category is hidden whenever its category is
const allowedRestrictedForumItems = (userClass: UserClass): string[] => {
  const classAndPreviousClasses = new Set<string>()
  for (let name: string | null | undefined = userClass.name; name && !classAndPreviousClasses.has(name);) {
    classAndPreviousClasses.add(name)
    name = userClasses.value.find((uc) => uc.name === name)?.previous_user_class
  }
  const isAllowed = (minimumUserClassName?: string | null) => !minimumUserClassName || classAndPreviousClasses.has(minimumUserClassName)
  return forumCategories.value
    .filter((category) => isAllowed(category.minimum_user_class_name))
    .flatMap((category) => [
      ...(category.minimum_user_class_name ? [category.name] : []),
      ...category.sub_categories
        .filter((subCategory) => subCategory.minimum_user_class_name && isAllowed(subCategory.minimum_user_class_name))
        .map((subCategory) => `${category.name} / ${subCategory.name}`),
    ])
}

const buildTableRows = () => {
  const attributes: Array<{ key: keyof UserClass; label: string; type: TableRow['type'] }> = [
    { key: 'automatic_promotion', label: t('user_class.automatic_promotion'), type: 'boolean' },
    { key: 'automatic_demotion', label: t('user_class.automatic_demotion'), type: 'boolean' },
    { key: 'promotion_allowed_while_warned', label: t('user_class.promotion_allowed_while_warned'), type: 'boolean' },
    { key: 'previous_user_class', label: t('user_class.previous_user_class'), type: 'text' },
    { key: 'promotion_cost_bonus_points', label: t('user_class.promotion_cost'), type: 'bonus_points' },
    { key: 'max_snatches_per_day', label: t('user_class.max_snatches_per_day'), type: 'number' },
    { key: 'required_uploaded', label: t('user_class.required_uploaded'), type: 'bytes' },
    { key: 'required_downloaded', label: t('user_class.required_downloaded'), type: 'bytes' },
    { key: 'required_ratio', label: t('user_class.required_ratio'), type: 'ratio' },
    { key: 'required_account_age_in_days', label: t('user_class.required_account_age_in_days'), type: 'number' },
    { key: 'required_forum_posts', label: t('user_class.required_forum_posts'), type: 'number' },
    { key: 'required_forum_posts_in_unique_threads', label: t('user_class.required_forum_posts_in_unique_threads'), type: 'number' },
    { key: 'required_torrent_uploads', label: t('user_class.required_torrent_uploads'), type: 'number' },
    { key: 'required_torrent_uploads_in_unique_title_groups', label: t('user_class.required_torrent_uploads_in_unique_title_groups'), type: 'number' },
    { key: 'required_torrent_snatched', label: t('user_class.required_torrent_snatched'), type: 'number' },
    { key: 'required_seeding_size', label: t('user_class.required_seeding_size'), type: 'bytes' },
    { key: 'required_average_seeding_time_in_hours', label: t('user_class.required_average_seeding_time_in_hours'), type: 'number' },
    { key: 'required_title_group_comments', label: t('user_class.required_title_group_comments'), type: 'number' },
    { key: 'new_permissions', label: t('user_class.new_permissions'), type: 'array' },
  ]

  tableRows.value = attributes.map((attr): TableRow => ({
    attribute: attr.label,
    type: attr.type,
    ...Object.fromEntries(userClasses.value.map((uc) => [uc.name, uc[attr.key]])),
  }))
  tableRows.value.push({
    attribute: t('user_class.allowed_forum_items'),
    type: 'forum_items',
    ...Object.fromEntries(userClasses.value.map((uc) => [uc.name, allowedRestrictedForumItems(uc)])),
  })
}

onMounted(() => {
  Promise.all([getAllUserClasses(), getForum()]).then(([classes, forum]) => {
    userClasses.value = classes
    forumCategories.value = forum.forum_categories
    buildTableRows()
    loading.value = false
  })
})
</script>

<style scoped>
.user-classes-table {
  margin-top: 1rem;
}

.hint {
  font-size: 0.875rem;
  font-weight: normal;
  opacity: 0.7;
}

.action {
  cursor: pointer;
  margin-left: 0.5rem;
}

.flipped-table :deep(.p-datatable-table) {
  min-width: 100%;
}

.flipped-table :deep(.p-datatable-thead > tr > th) {
  white-space: nowrap;
}

.permissions-list {
  display: flex;
  flex-direction: column;
  text-align: right;
}

.permissions-list div {
  font-size: 0.875rem;
  line-height: 1.3;
}

.flipped-table :deep(.p-datatable-tbody > tr > td) {
  text-align: center;
}

.flipped-table :deep(.p-datatable-tbody > tr > td:first-child) {
  text-align: left;
  font-weight: 500;
}
</style>
