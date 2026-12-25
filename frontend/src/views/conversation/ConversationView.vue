<template>
  <div v-if="conversation">
    <div class="title">
      {{ conversation.subject }}
      <Button
        v-if="isParticipant && !deletedByCurrentUser"
        icon="pi pi-trash"
        severity="danger"
        size="small"
        text
        :aria-label="t('conversation.delete_conversation')"
        v-tooltip.top="t('conversation.delete_conversation')"
        @click="deleteDialogVisible = true"
      />
    </div>
    <ConversationMessages :messages="conversation.messages" />
    <Message v-if="deletedByCurrentUser" severity="warn" size="small">{{ t('conversation.deleted_by_you') }}</Message>
    <Message v-else-if="isParticipant && (conversation.sender_deleted_at || conversation.receiver_deleted_at)" severity="warn" size="small">
      {{ t('conversation.deleted_by_other_user') }}
    </Message>
    <Form v-else-if="isParticipant" @submit="sendMessage">
      <BBCodeEditor
        :label="t('conversation.message')"
        :emptyInput
        @valueChange="(val: string) => (newMessage.content = val)"
        @inputEmptied="emptyInput = false"
      >
        <template #buttons>
          <Button
            type="submit"
            icon="pi pi-send"
            :loading="sendingMessage"
            :disabled="conversation.locked"
            v-tooltip.top="conversation.locked ? t('conversation.locked') : t('general.send')"
          />
        </template>
      </BBCodeEditor>
    </Form>
    <Dialog modal :header="t('conversation.delete_conversation')" v-model:visible="deleteDialogVisible">
      <DeleteDialog
        :message="t('conversation.confirm_delete')"
        :action="() => deleteConversations({ conversation_ids: [conversationId] })"
        :successMessage="t('conversation.deleted_success')"
        @deleted="router.push('/conversations')"
      />
    </Dialog>
  </div>
  <!-- mt-6 stands for the title bar -->
  <SkeletonList v-else :count="3" :height="commentSkeletonHeight" class="gap-2 mt-6" />
</template>

<script lang="ts" setup>
import { routeValue } from '@/services/helpers'
import { config } from '@/config'
import { Form } from '@primevue/forms'
import { computed, onMounted } from 'vue'
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import ConversationMessages from '@/components/conversation/conversationMessages.vue'
import BBCodeEditor from '@/components/community/BBCodeEditor.vue'
import { commentSkeletonHeight } from '@/components/community/GeneralComment.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import DeleteDialog from '@/components/DeleteDialog.vue'
import { Button, Dialog, Message } from 'primevue'
import { useI18n } from 'vue-i18n'
import { useUserStore } from '@/stores/user'
import {
  createConversationMessage,
  deleteConversations,
  getConversation,
  type ConversationHierarchy,
  type UserCreatedConversationMessage,
} from '@/services/api-schema'

const route = useRoute()
const router = useRouter()
const { t } = useI18n()
const userStore = useUserStore()

const conversationId = parseInt(routeValue(route.params.id))
const conversation = ref<ConversationHierarchy>()
const isSender = computed(() => conversation.value?.sender.id === userStore.id)
const isReceiver = computed(() => conversation.value?.receiver.id === userStore.id)
const isParticipant = computed(() => isSender.value || isReceiver.value)
// users with the read_all_conversations permission can still open a conversation they deleted
const deletedByCurrentUser = computed(
  () => (isSender.value && !!conversation.value?.sender_deleted_at) || (isReceiver.value && !!conversation.value?.receiver_deleted_at),
)
const deleteDialogVisible = ref(false)
const sendingMessage = ref(false)
const newMessage = ref<UserCreatedConversationMessage>({
  content: '',
  conversation_id: 0,
})
const emptyInput = ref(false)
const siteName = config.site_name

const fetchConversation = () => {
  getConversation(conversationId).then((c) => {
    conversation.value = c
    document.title = `${c.subject} - ${siteName}`
  })
}

const sendMessage = async () => {
  sendingMessage.value = true
  newMessage.value.conversation_id = conversationId
  createConversationMessage(newMessage.value)
    .then((message) => {
      conversation.value?.messages.push({ ...message, created_by: userStore })
      emptyInput.value = true
    })
    .finally(() => {
      sendingMessage.value = false
    })
}

onMounted(fetchConversation)
</script>
<style scoped>
.messages {
  margin-bottom: 1rem;
}
</style>
