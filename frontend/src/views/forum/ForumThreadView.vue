<template>
  <div v-if="forumThread">
    <div class="top-bar">
      <div class="title">
        <RouterLink to="/forum">{{ forumThread.forum_category_name }}</RouterLink> >
        <RouterLink :to="`/forum/sub-category/${forumThread.forum_sub_category_id}`">{{ forumThread.forum_sub_category_name }}</RouterLink> >
        {{ forumThread.name }}
      </div>
      <div class="actions">
        <i
          v-if="userStore.permissions.includes('pin_forum_thread')"
          :class="{
            pi: true,
            'pi-thumbtack': !pinningThread,
            'pi-hourglass': pinningThread,
          }"
          v-tooltip.top="t(`forum.${forumThread.pinned ? 'un' : ''}pin_thread`)"
          @click="pinThread"
        />
        <i
          v-if="userStore.permissions.includes('edit_forum_thread') || forumThread.created_by_id === userStore.id"
          class="pi pi-pen-to-square"
          v-tooltip.top="t('forum.edit_thread')"
          @click="editThreadDialogVisible = true"
        />
        <i
          v-if="userStore.permissions.includes('delete_forum_thread')"
          class="pi pi-trash"
          v-tooltip.top="t('forum.delete_thread')"
          @click="deleteThreadDialogVisible = true"
        />
        <i v-if="togglingSubscription" class="pi pi-hourglass" />
        <i
          v-else
          v-tooltip.top="t(`general.${forumThread.is_subscribed ? 'un' : ''}subscribe`)"
          @click="toggleSubscription"
          :class="`pi pi-bell${forumThread.is_subscribed ? '-slash' : ''}`"
        />
      </div>
    </div>
    <ForumPoll v-if="forumThread.poll" :key="forumThread.poll.id" :poll="forumThread.poll" />
    <PaginatedResults
      v-if="forumThreadPosts.length > 0"
      :totalPages
      :initialPage
      :totalItems="totalPosts"
      @change-page="changePage($event.page)"
      :page-size="pageSize"
    >
      <GeneralComment
        v-for="post in forumThreadPosts"
        :key="post.id"
        :comment="post"
        :editCommentMethod="editForumPostMethod"
        :deleteCommentMethod="deleteForumPost"
        @commentEdited="postEdited($event as EditedForumPost)"
        @commentDeleted="postDeleted"
        :hasEditPermission="userStore.permissions.includes('edit_forum_post') || (post.created_by.id === userStore.id && !post.locked)"
        :hasDeletePermission="userStore.permissions.includes('delete_forum_post')"
        :reactions="post.reactions"
      />
    </PaginatedResults>
    <Form
      v-if="userStore.permissions.includes('create_forum_post') && !forumThread.locked"
      v-slot="$form"
      :initialValues="newPost"
      :resolver
      @submit="onFormSubmit"
      validateOnSubmit
      :validateOnValueUpdate="false"
    >
      <div class="new-post">
        <BBCodeEditor
          :emptyInput="bbcodeEditorEmptyInput"
          @value-change="newPostUpdated"
          @input-emptied="bbcodeEditorEmptyInput = false"
          :label="t('forum.new_post')"
        >
          <template #buttons>
            <Button type="submit" icon="pi pi-send" :loading="sendingPost" class="post-button" v-tooltip.top="'Post'" />
            <div v-if="!forumThread.is_subscribed" class="subscribe-checkbox">
              <Checkbox v-model="subscribeOnPost" binary size="small" inputId="subscribe-on-post" />
              <label for="subscribe-on-post">{{ t('general.subscribe_on_reply') }}</label>
            </div>
          </template>
        </BBCodeEditor>
        <Message v-if="$form.content?.invalid" severity="error" size="small" variant="simple">
          {{ $form.content.error?.message }}
        </Message>
      </div>
    </Form>
  </div>
  <!-- mt-6 stands for the title bar -->
  <SkeletonList v-else :count="pageSize" :height="commentSkeletonHeight" class="gap-2 mt-6" />
  <Dialog closeOnEscape modal :header="t('forum.edit_thread')" v-model:visible="editThreadDialogVisible">
    <EditForumThreadDialog v-if="forumThread" :forumThread="forumThread" @done="threadEdited" />
  </Dialog>
  <Dialog closeOnEscape modal :header="t('forum.delete_thread')" v-model:visible="deleteThreadDialogVisible">
    <DeleteDialog
      v-if="forumThread"
      :message="t('forum.confirm_delete_thread')"
      :action="() => deleteForumThread(forumThread!.id)"
      :successMessage="t('forum.thread_deleted_success')"
      @deleted="onThreadDeleted"
    />
  </Dialog>
</template>

<script setup lang="ts">
import { config } from '@/config'
import { onMounted } from 'vue'
import { ref } from 'vue'
import { useRoute } from 'vue-router'
import GeneralComment, { commentSkeletonHeight } from '@/components/community/GeneralComment.vue'
import type { FormSubmitEvent } from '@primevue/forms'
import { useI18n } from 'vue-i18n'
import { useUserStore } from '@/stores/user'
import { Form } from '@primevue/forms'
import { Button, Checkbox, Message, Dialog } from 'primevue'
import BBCodeEditor from '@/components/community/BBCodeEditor.vue'
import PaginatedResults from '@/components/PaginatedResults.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import EditForumThreadDialog from '@/components/forum/EditForumThreadDialog.vue'
import DeleteDialog from '@/components/DeleteDialog.vue'
import ForumPoll from '@/components/forum/ForumPoll.vue'
import { nextTick } from 'vue'
import { routeValue, scrollToHash } from '@/services/helpers'
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { watch } from 'vue'
import { showToast } from '@/main'
import {
  createForumPost,
  createForumThreadPostsSubscription,
  deleteForumPost,
  deleteForumThread,
  editForumPost,
  getForumThread,
  getForumThreadsPosts,
  pinUnpinForumThread,
  removeForumThreadPostsSubscription,
  type EditedForumPost,
  type ForumPostHierarchy,
  type ForumThreadEnriched,
  type ForumThreadEnrichedHierarchy,
  type UserCreatedForumPost,
} from '@/services/api-schema'

const router = useRouter()
const route = useRoute()
const userStore = useUserStore()
const { t } = useI18n()

const editThreadDialogVisible = ref(false)
const deleteThreadDialogVisible = ref(false)
const togglingSubscription = ref(false)
const forumThread = ref<null | ForumThreadEnrichedHierarchy>(null)
const forumThreadPosts = ref<ForumPostHierarchy[]>([])
const totalPosts = ref(0)
const pageSize = ref(25)
const totalPages = computed(() => Math.ceil(totalPosts.value / pageSize.value))
const currentPage = ref(1)
let initialPage: number | null = null
const newPost = ref<UserCreatedForumPost>({
  content: '',
  forum_thread_id: 0,
})
const sendingPost = ref(false)
const pinningThread = ref(false)
const bbcodeEditorEmptyInput = ref(false)
const subscribeOnPost = ref(false)
const siteName = config.site_name

const pinThread = async () => {
  if (!forumThread.value) return
  pinningThread.value = true
  pinUnpinForumThread({ pin: !forumThread.value.pinned, thread_id: forumThread.value.id })
    .then(() => {
      forumThread.value!.pinned = !forumThread.value!.pinned
      showToast('', t(`forum.thread_${forumThread.value!.pinned ? '' : 'un'}pin_success`), 'success', 2000)
    })
    .finally(() => (pinningThread.value = false))
}

const editForumPostMethod = async (post: EditedForumPost) => {
  return editForumPost(post)
}

const postEdited = (editedPost: EditedForumPost) => {
  const index = forumThreadPosts.value.findIndex((post) => post.id === editedPost.id)
  if (index !== -1) {
    forumThreadPosts.value[index] = { ...forumThreadPosts.value[index], ...editedPost }
    showToast('', t('forum.post_edited_success'), 'success', 2000)
  }
}

const postDeleted = (postId: number) => {
  const index = forumThreadPosts.value.findIndex((post) => post.id === postId)
  if (index !== -1) {
    forumThreadPosts.value.splice(index, 1)
    totalPosts.value--
  }
}

const fetchForumThreadPostsFromUrl = () => {
  let page: number | null = 1
  if (route.query.page) {
    page = parseInt(routeValue(route.query.page))
  } else if (route.query.post_id) {
    page = null
  }
  const post_id = route.query.post_id ? parseInt(routeValue(route.query.post_id)) : null
  return getForumThreadsPosts({
    thread_id: parseInt(routeValue(route.params.id)),
    page: page,
    page_size: pageSize.value,
    post_id: post_id,
  }).then((paginatedPosts) => {
    // emptying this variable resets the pagination
    forumThreadPosts.value.length = 0
    return nextTick()
      .then(() => {
        // read by PaginatedResults when it remounts with the new results
        initialPage = paginatedPosts.page
        forumThreadPosts.value = paginatedPosts.results
        totalPosts.value = paginatedPosts.total_items
        return nextTick()
      })
      .then(() => {
        if (post_id !== null) {
          scrollToHash()
        }
        currentPage.value = paginatedPosts.page
      })
  })
}

onMounted(() => {
  Promise.all([getForumThread(+route.params.id!), fetchForumThreadPostsFromUrl()]).then(([thread]) => {
    forumThread.value = thread
    document.title = forumThread.value ? `${forumThread.value.name} - ${siteName}` : `Forum thread - ${siteName}`
  })
})

const resolver = () => {
  const errors: Partial<Record<keyof UserCreatedForumPost, { message: string }[]>> = {}

  if (newPost.value.content.length < 5) {
    errors.content = [{ message: t('error.write_more_than_x_chars', [5]) }]
  }

  return {
    errors,
  }
}

const onFormSubmit = ({ valid }: FormSubmitEvent) => {
  if (valid) {
    sendPost()
  }
}

const newPostUpdated = (content: string) => {
  newPost.value.content = content
}

const sendPost = () => {
  if (!forumThread.value) {
    return
  }
  sendingPost.value = true
  newPost.value.forum_thread_id = parseInt(routeValue(route.params.id))
  createForumPost(newPost.value)
    .then((post) => {
      const createdPost: ForumPostHierarchy = {
        ...post,
        created_by: userStore,
        reactions: [],
      }
      if (subscribeOnPost.value && !forumThread.value!.is_subscribed) {
        createForumThreadPostsSubscription(parseInt(routeValue(route.params.id))).then(() => {
          forumThread.value!.is_subscribed = true
        })
      }
      newPost.value.content = ''
      bbcodeEditorEmptyInput.value = true
      if (currentPage.value === totalPages.value && forumThreadPosts.value.length < pageSize.value) {
        forumThreadPosts.value.push(createdPost)
        totalPosts.value++
      } else {
        // lands on the page containing the new post, which is the last one
        router.push({ query: { post_id: post.id }, hash: `#post-${post.id}` })
      }
    })
    .finally(() => (sendingPost.value = false))
}

const toggleSubscription = () => {
  if (forumThread.value) {
    togglingSubscription.value = true
    const threadId = parseInt(route.params.id.toString())
    const request = forumThread.value.is_subscribed ? removeForumThreadPostsSubscription(threadId) : createForumThreadPostsSubscription(threadId)
    request
      .then(() => {
        forumThread.value!.is_subscribed = !forumThread.value!.is_subscribed
        showToast('Success', t(`title_group.${forumThread.value!.is_subscribed ? 'subscription_successful' : 'unsubscription_successful'}`), 'success', 3000)
      })
      .finally(() => (togglingSubscription.value = false))
  }
}

const changePage = (page: number) => {
  currentPage.value = page
  router.push({ query: { page } })
}

const threadEdited = (editedThread: ForumThreadEnriched) => {
  if (forumThread.value) {
    forumThread.value = { ...editedThread, poll: forumThread.value.poll }
    editThreadDialogVisible.value = false
    showToast('', t('forum.thread_edited_success'), 'success', 2000)
  }
}

const onThreadDeleted = () => {
  deleteThreadDialogVisible.value = false
  if (forumThread.value) {
    router.push(`/forum/sub-category/${forumThread.value.forum_sub_category_id}`)
  }
}

watch(
  () => route.query,
  () => {
    fetchForumThreadPostsFromUrl()
  },
  { deep: true },
)
</script>

<style scoped>
.top-bar {
  display: flex;
  justify-content: space-between;
  align-items: flex-end;
  margin-bottom: 0.5rem;
  .actions {
    cursor: pointer;
    i {
      margin-left: 0.5rem;
    }
  }
}
.new-post {
  display: flex;
  flex-direction: column;
  margin-top: 2rem;
  margin-bottom: 2rem;
  align-items: flex-end;
}
.subscribe-checkbox {
  display: flex;
  align-items: center;
  gap: 0.25rem;
  margin-left: 0.25rem;
}
</style>
