<template>
  <div class="comments">
    <GeneralComment
      v-for="comment in comments"
      :key="comment.id"
      :comment="comment"
      @commentEdited="commentEdited($event, comment.id)"
      @commentDeleted="emit('commentDeleted', $event)"
      :editCommentMethod="(post: EditedTitleGroupComment) => editTitleGroupComment({ EditedTitleGroupComment: post, id: comment.id })"
      :deleteCommentMethod="deleteTitleGroupComment"
      :hasEditPermission="userStore.permissions.includes('edit_title_group_comment') || (comment.created_by.id === userStore.id && !comment.locked)"
      :hasDeletePermission="userStore.permissions.includes('delete_title_group_comment')"
    >
      <template #top-right>
        <UserRatingDisplay v-if="comment.author_rating != null" :rating="comment.author_rating" class="author-rating" />
      </template>
    </GeneralComment>
  </div>
  <Form v-slot="$form" :initialValues="new_comment" :resolver @submit="onFormSubmit" validateOnSubmit :validateOnValueUpdate="false">
    <div class="new-comment">
      <BBCodeEditor
        :empty-input="bbcodeEditorEmptyInput"
        @value-change="newCommentUpdated"
        @input-emptied="bbcodeEditorEmptyInput = false"
        :label="t('community.new_comment')"
        name="content"
      >
        <template #buttons>
          <Button type="submit" v-tooltip.top="'Post'" icon="pi pi-send" :loading="sending_comment" class="post-button" />
          <div v-if="!isSubscribedToComments" class="subscribe-checkbox">
            <Checkbox v-model="subscribeOnComment" binary size="small" inputId="subscribe-on-comment" />
            <label for="subscribe-on-comment">{{ t('general.subscribe_on_reply') }}</label>
          </div>
        </template>
        <template #message>
          <Message v-if="$form.content?.invalid" severity="error" size="small" variant="simple">
            {{ $form.content.error?.message }}
          </Message>
        </template>
      </BBCodeEditor>
    </div>
  </Form>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { ref } from 'vue'
import UserRatingDisplay from './UserRatingDisplay.vue'
import GeneralComment from '../community/GeneralComment.vue'
import { Button, Checkbox } from 'primevue'
import BBCodeEditor from '../community/BBCodeEditor.vue'
import { Form, type FormResolverOptions, type FormSubmitEvent } from '@primevue/forms'
import Message from 'primevue/message'
import { useUserStore } from '@/stores/user'
import { useRoute } from 'vue-router'
import {
  createTitleGroupComment,
  createTitleGroupCommentsSubscription,
  deleteTitleGroupComment,
  editTitleGroupComment,
  type EditedTitleGroupComment,
  type TitleGroupCommentHierarchy,
  type UserCreatedTitleGroupComment,
} from '@/services/api-schema'
import { routeValue } from '@/services/helpers'

const props = defineProps<{
  comments: TitleGroupCommentHierarchy[]
  isSubscribedToComments: boolean
}>()

const emit = defineEmits<{
  newComment: [TitleGroupCommentHierarchy]
  commentEdited: [EditedTitleGroupComment, number]
  commentDeleted: [number]
  subscribed: []
}>()

const { t } = useI18n()

const route = useRoute()
const userStore = useUserStore()

const new_comment = ref<UserCreatedTitleGroupComment>({
  content: '',
  refers_to_torrent_id: null,
  answers_to_comment_id: null,
  title_group_id: 0,
})
const sending_comment = ref(false)
const bbcodeEditorEmptyInput = ref(false)
const subscribeOnComment = ref(false)

const commentEdited = (editedComment: EditedTitleGroupComment, commentId: number) => {
  emit('commentEdited', editedComment, commentId)
}

const resolver = ({ values }: FormResolverOptions) => {
  const errors: Partial<Record<keyof UserCreatedTitleGroupComment, { message: string }[]>> = {}

  if (values.content.length < 5) {
    errors.content = [{ message: t('error.write_more_than_x_chars', [5]) }]
  }

  return {
    errors,
  }
}

const onFormSubmit = ({ valid }: FormSubmitEvent) => {
  if (valid) {
    sendComment()
  }
}

const newCommentUpdated = (content: string) => {
  new_comment.value.content = content
}

const sendComment = () => {
  sending_comment.value = true
  new_comment.value.title_group_id = parseInt(routeValue(route.params.id))
  createTitleGroupComment(new_comment.value)
    .then((comment) => {
      const createdComment: TitleGroupCommentHierarchy = {
        ...comment,
        created_by: useUserStore(),
      }
      if (subscribeOnComment.value && !props.isSubscribedToComments) {
        createTitleGroupCommentsSubscription(parseInt(routeValue(route.params.id))).then(() => {
          emit('subscribed')
        })
      }
      new_comment.value.content = ''
      new_comment.value.refers_to_torrent_id = null
      new_comment.value.answers_to_comment_id = null
      emit('newComment', createdComment)
      bbcodeEditorEmptyInput.value = true
    })
    .finally(() => {
      sending_comment.value = false
    })
}
</script>
<style scoped>
.new-comment {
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
.author-rating {
  font-weight: bold;
}
</style>
