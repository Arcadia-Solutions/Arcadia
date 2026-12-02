<template>
  <div v-if="conversation">
    <div class="title">{{ conversation.subject }}</div>
    <ConversationMessages :messages="conversation.messages" />
    <Form v-if="isParticipant" @submit="sendMessage">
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
import { useRoute } from 'vue-router'
import ConversationMessages from '@/components/conversation/conversationMessages.vue'
import BBCodeEditor from '@/components/community/BBCodeEditor.vue'
import { commentSkeletonHeight } from '@/components/community/GeneralComment.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import { Button } from 'primevue'
import { useI18n } from 'vue-i18n'
import { useUserStore } from '@/stores/user'
import { createConversationMessage, getConversation, type ConversationHierarchy, type UserCreatedConversationMessage } from '@/services/api-schema'

const route = useRoute()
const { t } = useI18n()
const userStore = useUserStore()

const conversation = ref<ConversationHierarchy>()
const isParticipant = computed(
  () => conversation.value !== undefined && (conversation.value.sender.id === userStore.id || conversation.value.receiver.id === userStore.id),
)
const sendingMessage = ref(false)
const newMessage = ref<UserCreatedConversationMessage>({
  content: '',
  conversation_id: 0,
})
const emptyInput = ref(false)
const siteName = config.site_name

const fetchConversation = async (conversationId: number) => {
  getConversation(conversationId).then((c) => {
    conversation.value = c
    document.title = `${c.subject} - ${siteName}`
  })
}

const sendMessage = async () => {
  sendingMessage.value = true
  newMessage.value.conversation_id = parseInt(routeValue(route.params.id))
  createConversationMessage(newMessage.value)
    .then((message) => {
      conversation.value?.messages.push({ ...message, created_by: userStore })
      emptyInput.value = true
    })
    .finally(() => {
      sendingMessage.value = false
    })
}

onMounted(() => {
  fetchConversation(parseInt(routeValue(route.params.id)))
})
</script>
<style scoped>
.messages {
  margin-bottom: 1rem;
}
</style>
