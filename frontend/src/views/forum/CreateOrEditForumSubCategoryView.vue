<template>
  <ContentContainer>
    <div class="title">{{ pageTitle }}</div>
    <Form v-if="!isEditMode || formData.id !== undefined" v-slot="$form" :initialValues="formData" :resolver @submit="onFormSubmit">
      <FloatLabel>
        <InputText v-model="formData.name" name="name" :class="{ 'p-invalid': $form.name?.invalid }" />
        <label for="name">{{ t('forum.subcategory_name') }}</label>
      </FloatLabel>
      <Message v-if="$form.name?.invalid" severity="error" size="small" variant="simple">
        {{ $form.name.error?.message }}
      </Message>
      <div class="checkbox-field">
        <Checkbox v-model="formData.new_threads_restricted" inputId="new_threads_restricted" :binary="true" />
        <label for="new_threads_restricted">{{ t('forum.new_threads_restricted') }}</label>
      </div>
      <div v-if="isEditMode" class="sort-by-field">
        <FloatLabel>
          <Dropdown
            v-model="formData.thread_sort_by"
            inputId="thread_sort_by"
            :options="[
              { label: t('forum.thread_sort_by_latest_post'), value: ForumThreadSortBy.LatestPost },
              { label: t('forum.thread_sort_by_created_at'), value: ForumThreadSortBy.CreatedAt },
              { label: t('forum.thread_sort_by_name'), value: ForumThreadSortBy.Name },
              { label: t('forum.thread_sort_by_posts_amount'), value: ForumThreadSortBy.PostsAmount },
              { label: t('forum.thread_sort_by_views_count'), value: ForumThreadSortBy.ViewsCount },
            ]"
            optionLabel="label"
            optionValue="value"
            size="small"
          />
          <label for="thread_sort_by">{{ t('forum.thread_sort_by') }}</label>
        </FloatLabel>
      </div>
      <div v-if="isEditMode" class="sort-direction-field">
        <FloatLabel>
          <Dropdown
            v-model="formData.thread_sort_direction"
            inputId="thread_sort_direction"
            :options="[
              { label: t('forum.thread_sort_direction_ascending'), value: ForumThreadSortDirection.Ascending },
              { label: t('forum.thread_sort_direction_descending'), value: ForumThreadSortDirection.Descending },
            ]"
            optionLabel="label"
            optionValue="value"
            size="small"
          />
          <label for="thread_sort_direction">{{ t('forum.thread_sort_direction') }}</label>
        </FloatLabel>
      </div>
      <div v-if="userStore.permissions.includes('edit_forum_sub_category')" class="allowed-users-field">
        <MinimumUserClassSelect v-model="formData.minimum_user_class_name" />
        <div>{{ t('forum.allowed_users_sub_category') }}</div>
        <AllowedUsersEditor v-model="allowedUsers" />
      </div>
      <div class="actions">
        <Button type="submit" :label="isEditMode ? t('general.save') : t('general.create')" :loading="loading" />
      </div>
    </Form>
  </ContentContainer>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Checkbox, Dropdown, FloatLabel, InputText, Message } from 'primevue'
import { Form, type FormResolverOptions, type FormSubmitEvent } from '@primevue/forms'
import ContentContainer from '@/components/ContentContainer.vue'
import AllowedUsersEditor from '@/components/forum/AllowedUsersEditor.vue'
import MinimumUserClassSelect from '@/components/forum/MinimumUserClassSelect.vue'
import { useUserStore } from '@/stores/user'
import { createForumSubCategory, editForumSubCategory, getForumSubCategoryThreads } from '@/services/api-schema/api'
import { ForumThreadSortBy, ForumThreadSortDirection, type UserLite } from '@/services/api-schema'
import { showToast } from '@/main'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()

const isEditMode = computed(() => route.path.includes('/edit'))
const loading = ref(false)
const categoryName = ref('')
const formData = ref<{
  id?: number
  name: string
  forum_category_id?: number
  new_threads_restricted: boolean
  thread_sort_by: ForumThreadSortBy
  thread_sort_direction: ForumThreadSortDirection
  minimum_user_class_name: string | null
}>({
  name: '',
  new_threads_restricted: false,
  minimum_user_class_name: null,
  thread_sort_by: ForumThreadSortBy.LatestPost,
  thread_sort_direction: ForumThreadSortDirection.Descending,
})
const allowedUsers = ref<UserLite[]>([])

const pageTitle = computed(() => {
  if (isEditMode.value) {
    return t('forum.edit_subcategory')
  }
  return categoryName.value ? `${t('forum.create_sub_category')} in category "${categoryName.value}"` : t('forum.create_sub_category')
})

const resolver = ({ values }: FormResolverOptions) => {
  const errors: Record<string, { message: string }[]> = {}

  if (!values.name || values.name.trim().length === 0) {
    errors.name = [{ message: t('error.field_required') }]
  } else if (values.name.trim().length < 2) {
    errors.name = [{ message: t('error.write_more_than_x_chars', [1]) }]
  }

  return { errors }
}

const onFormSubmit = ({ valid }: FormSubmitEvent) => {
  if (!valid) return
  loading.value = true
  const allowedUserIds = allowedUsers.value.map((user) => user.id)
  const savedSubCategory = isEditMode.value
    ? editForumSubCategory({
        id: formData.value.id!,
        name: formData.value.name,
        new_threads_restricted: formData.value.new_threads_restricted,
        thread_sort_by: formData.value.thread_sort_by,
        thread_sort_direction: formData.value.thread_sort_direction,
        minimum_user_class_name: formData.value.minimum_user_class_name,
        allowed_user_ids: allowedUserIds,
      })
    : createForumSubCategory({
        forum_category_id: formData.value.forum_category_id!,
        name: formData.value.name,
        new_threads_restricted: formData.value.new_threads_restricted,
        minimum_user_class_name: formData.value.minimum_user_class_name,
        allowed_user_ids: allowedUserIds,
      })
  savedSubCategory.then(() => router.go(-1)).finally(() => (loading.value = false))
}

onMounted(() => {
  if (isEditMode.value) {
    getForumSubCategoryThreads({ id: Number(route.params.id), page: 1, page_size: 1 })
      .then((subCategory) => {
        formData.value = {
          id: subCategory.id,
          name: subCategory.name,
          forum_category_id: subCategory.category.id,
          new_threads_restricted: subCategory.new_threads_restricted,
          thread_sort_by: subCategory.thread_sort_by,
          thread_sort_direction: subCategory.thread_sort_direction,
          minimum_user_class_name: subCategory.minimum_user_class_name ?? null,
        }
        allowedUsers.value = subCategory.allowed_users ?? []
        categoryName.value = subCategory.category.name
      })
      .catch(() => router.push('/forum'))
  } else {
    const categoryId = route.query.categoryId
    const catName = route.query.categoryName

    if (!categoryId || !catName) {
      showToast('', 'Category information missing', 'error', 2000)
      router.push('/forum')
      return
    }

    formData.value.forum_category_id = Number(categoryId)
    categoryName.value = String(catName)
  }
})
</script>

<style scoped>
.checkbox-field {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin-top: 0.5rem;
}
.sort-by-field {
  margin-top: 1rem;
}
.sort-direction-field {
  margin-top: 1rem;
}
.allowed-users-field {
  margin-top: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}
.actions {
  margin-top: 1rem;
  display: flex;
  gap: 0.5rem;
}
</style>
