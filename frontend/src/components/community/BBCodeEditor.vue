<template>
  <div class="bbcode-editor">
    <div class="boilerplate-inserters" v-if="!preview">
      <Button size="small" @click="insertBoilerplate('[b]', '[/b]')" v-tooltip.top="t('bbcode.bold')">
        <template #icon>
          <svg xmlns="http://www.w3.org/2000/svg" fill="currentColor" viewBox="-1.5 0 24 24">
            <path
              d="M21.2 7c0-3.8-3.2-7-7-7h-12a2.2 2.2 0 0 0 0 4.4h1v15.2h-1a2.2 2.2 0 0 0 0 4.4h12a7 7 0 0 0 5-12 7 7 0 0 0 2-5zm-7 2.8H7.4V4.4H14a2.7 2.7 0 0 1 0 5.4zm0 9.8H7.4v-5.4H14a2.7 2.7 0 0 1 0 5.4z"
            />
          </svg>
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[i]', '[/i]')" v-tooltip.top="t('bbcode.italic')">
        <template #icon>
          <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
            <path stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 3h10M4 21h10m1-18L9 21" />
          </svg>
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[s]', '[/s]')" v-tooltip.top="t('bbcode.strike')">
        <template #icon>
          <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
            <g fill="none" fill-rule="nonzero">
              <path d="M24 0v24H0V0h24ZM12.6 23.3h-.2v.5h.2v-.5Zm.3-.2-.2.1v.5l.2.1v-.6Zm-.8 0v.7h.2v-.5l-.2-.2Z" />
              <path
                fill="currentColor"
                d="M19 12a1 1 0 0 1 .1 2H17a4.5 4.5 0 0 1-3.6 7h-1.9c-2 0-4-1.1-5-3l-.1-.2-.2-.3a1 1 0 0 1 0-.6 1 1 0 0 1 1.7-.5v.1l.3.4c.6 1.2 1.8 2 3.1 2l.2.1h1.7a2.5 2.5 0 0 0 1.3-4.7h-.1l-.5-.3H5a1 1 0 0 1-.1-2H19Zm-6.4-9c2.1 0 4.1 1.2 5.1 3.2l.2.3a1 1 0 0 1 0 1 1 1 0 0 1-.7.5 1 1 0 0 1-1-.5l-.3-.4C15.3 5.8 14 5 12.6 5h-1.7a2.5 2.5 0 0 0-1.2 4.8l2.5 1.2H8A4.5 4.5 0 0 1 11 3h1.7Z"
              />
            </g>
          </svg>
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[u]', '[/u]')" v-tooltip.top="t('bbcode.underline')">
        <template #icon>
          <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
            <path stroke="currentColor" stroke-linecap="round" stroke-width="2" d="M7 4v7a5 5 0 0 0 10 0V4" />
            <path stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 20h14" />
          </svg>
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[size=20]', '[/size]', -1)" v-tooltip.top="t('bbcode.font_size')">
        <template #icon>
          <svg xmlns="http://www.w3.org/2000/svg" fill="currentColor" viewBox="3 2 20 20">
            <path
              d="M17 12v5h.5a.5.5 0 1 1 0 1h-2a.5.5 0 1 1 0-1h.5v-5h-2v.5a.5.5 0 1 1-1 0v-1q0-.5.5-.5h6q.5 0 .5.5v1a.5.5 0 1 1-1 0V12zm-7-6v11h1.5a.5.5 0 1 1 0 1h-4a.5.5 0 1 1 0-1H9V6H5v1.5a.5.5 0 0 1-1 0v-2q0-.5.5-.5h10q.5 0 .5.5v2a.5.5 0 1 1-1 0V6z"
            />
          </svg>
        </template>
      </Button>
      <Button
        size="small"
        @click="insertBoilerplate('[img width=&quot;100&quot; height=&quot;50&quot; alt=&quot;&quot; title=&quot;&quot;]', '[/img]')"
        v-tooltip.top="t('bbcode.image')"
      >
        <template #icon>
          <i class="pi pi-image" />
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[url=]', '[/url]', -1)" v-tooltip.top="t('bbcode.link')">
        <template #icon>
          <i class="pi pi-link" />
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[list]\n[*]', '\n[/list]')" v-tooltip.top="t('bbcode.unordered_list')">
        <template #icon>
          <i class="pi pi-list" />
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[color=]', '[/color]', -1)" v-tooltip.top="t('bbcode.color')">
        <template #icon>
          <i class="pi pi-palette" />
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[left]', '[/left]')" v-tooltip.top="t('bbcode.align_left')">
        <template #icon>
          <i class="pi pi-align-left" />
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[center]', '[/center]')" v-tooltip.top="t('bbcode.align_center')">
        <template #icon>
          <i class="pi pi-align-center" />
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[right]', '[/right]')" v-tooltip.top="t('bbcode.align_right')">
        <template #icon>
          <i class="pi pi-align-right" />
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[quote]', '[/quote]')" v-tooltip.top="t('bbcode.quote')">
        <template #icon>
          <svg xmlns="http://www.w3.org/2000/svg" fill="currentColor" viewBox="0 0 32 32">
            <path
              d="M6.67 26.06c.09 0 8.77-.14 8.77-11.89a7.22 7.22 0 1 0-9.77 6.73v4.16a1 1 0 0 0 1 1M3 14.17a5.22 5.22 0 1 1 10.44 0c0 7.5-3.88 9.31-5.77 9.75v-3.75a1 1 0 0 0-.75-1 5.2 5.2 0 0 1-3.92-5"
            />
            <path
              d="M22.22 26.06c.09 0 8.78-.14 8.78-11.89a7.22 7.22 0 1 0-9.78 6.73v4.16a1 1 0 0 0 1 1m-3.66-11.89a5.22 5.22 0 1 1 10.44 0c0 7.5-3.89 9.31-5.78 9.75v-3.75a1 1 0 0 0-.75-1 5.2 5.2 0 0 1-3.91-5"
            />
          </svg>
        </template>
      </Button>
      <Button size="small" @click="insertBoilerplate('[code]', '[/code]')" v-tooltip.top="t('bbcode.code')">
        <template #icon>
          <i class="pi pi-code" />
        </template>
      </Button>
    </div>
    <div ref="textareaWrapperRef" class="textarea-wrapper" v-if="!preview">
      <FloatLabel class="full-width" variant="in">
        <Textarea
          ref="textareaRef"
          v-model="content"
          :rows
          class="full-width"
          @value-change="emit('valueChange', content)"
          :name="name"
          @input="onTextareaInput"
          @keydown="onTextareaKeydown"
          @blur="closeMentions"
          aria-autocomplete="list"
          :aria-controls="mentionSuggestions.length > 0 ? mentionListId : undefined"
          :aria-activedescendant="mentionSuggestions.length > 0 ? `${mentionListId}-${activeMentionIndex}` : undefined"
        />
        <label for="in_label">{{ label }}</label>
      </FloatLabel>
      <ul
        v-if="mentionSuggestions.length > 0"
        :id="mentionListId"
        role="listbox"
        class="mention-suggestions"
        :style="{ top: `${mentionPosition.top}px`, left: `${mentionPosition.left}px` }"
      >
        <!-- mousedown.prevent keeps the focus (and caret) in the textarea -->
        <li
          v-for="(user, index) in mentionSuggestions"
          :id="`${mentionListId}-${index}`"
          :key="user.id"
          role="option"
          :aria-selected="index === activeMentionIndex"
          :class="{ active: index === activeMentionIndex }"
          @mousedown.prevent="insertMention(user.username)"
        >
          {{ user.username }}
        </li>
      </ul>
    </div>
    <div class="message">
      <slot name="message"></slot>
    </div>
    <ContentContainer v-if="preview">
      <BBCodeRenderer :content />
    </ContentContainer>
    <slot name="belowInput"></slot>
    <div ref="actionsRef" class="actions">
      <Button v-tooltip.top="t('general.preview')" :icon="`pi pi-eye${preview ? '-slash' : ''}`" @click="preview = !preview" />
      <span class="custom-buttons" @click.capture="onCustomButtonsClick"><slot name="buttons"></slot></span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { FloatLabel, Textarea } from 'primevue'
import ContentContainer from '../ContentContainer.vue'
import { watch } from 'vue'
import Button from 'primevue/button'
import { useI18n } from 'vue-i18n'
import BBCodeRenderer from '../community/BBCodeRenderer.vue'
import { onMounted, onUnmounted, useId } from 'vue'
import { nextTick } from 'vue'
import { debounce } from 'lodash-es'
import { searchUsersLite, type UserLite } from '@/services/api-schema'
import { useRoute } from 'vue-router'
import { useUnsavedChangesGuard } from '@/composables/useUnsavedChangesGuard'

const props = withDefaults(
  defineProps<{
    label: string
    name?: string
    emptyInput?: boolean
    initialValue?: string
    rows?: number
  }>(),
  {
    rows: 5,
  },
)

const emit = defineEmits<{
  inputEmptied: [boolean]
  valueChange: [string]
}>()

const { t } = useI18n()

const content = ref('')
const preview = ref(false)

const textareaRef = ref<InstanceType<typeof Textarea> | null>(null)
const getTextareaEl = (): HTMLTextAreaElement | null => {
  // @ts-expect-error TODO: properly type the textarea ref
  const el = textareaRef.value?.$el
  return el instanceof HTMLTextAreaElement ? el : null
}

const insertBoilerplate = (openTag: string, closeTag: string, cursorOffset: number = 0) => {
  const textareaEl = getTextareaEl()
  if (!textareaEl) return

  const start = textareaEl.selectionStart
  const end = textareaEl.selectionEnd
  const currentVal = content.value
  const selectedText = currentVal.substring(start, end)

  const replacement = openTag + selectedText + closeTag

  // Update the content
  content.value = currentVal.substring(0, start) + replacement + currentVal.substring(end)

  emit('valueChange', content.value)

  // nextTick ensures the DOM has updated *before* we try to set focus/selection
  nextTick(() => {
    // Restore focus
    textareaEl.focus()

    const newCursorPos = start + openTag.length + cursorOffset

    // Set the new cursor position
    textareaEl.setSelectionRange(newCursorPos, newCursorPos)
  })
}

// Like in the backend's mention parsing, the @ can't follow a username character nor a slash
const MENTION_BEFORE_CARET = /(?:^|[^\w/-])@([\w-]{1,15})$/

const textareaWrapperRef = ref<HTMLElement | null>(null)
const mentionSuggestions = ref<UserLite[]>([])
const mentionPosition = ref({ top: 0, left: 0 })
const activeMentionIndex = ref(0)
const mentionListId = useId()
// The partial username being typed right before the caret, null when not typing a mention
let mentionQuery: string | null = null
const findMentionQuery = (textareaEl: HTMLTextAreaElement) => content.value.substring(0, textareaEl.selectionStart).match(MENTION_BEFORE_CARET)?.[1] ?? null

// Textareas don't expose caret coordinates, so the text before the @ is laid out in an invisible
// copy of the textarea and the position of a marker placed right after it is measured
const CARET_MIRRORED_STYLES = [
  'boxSizing',
  'width',
  'paddingTop',
  'paddingRight',
  'paddingBottom',
  'paddingLeft',
  'borderTopWidth',
  'borderRightWidth',
  'borderBottomWidth',
  'borderLeftWidth',
  'borderStyle',
  'fontFamily',
  'fontSize',
  'fontWeight',
  'fontStyle',
  'letterSpacing',
  'lineHeight',
  'tabSize',
  'textIndent',
  'wordSpacing',
] as const
const updateMentionPosition = (textareaEl: HTMLTextAreaElement, mentionStart: number) => {
  const wrapperEl = textareaWrapperRef.value
  if (!wrapperEl) return
  const style = getComputedStyle(textareaEl)
  const mirror = document.createElement('div')
  for (const property of CARET_MIRRORED_STYLES) mirror.style[property] = style[property]
  Object.assign(mirror.style, { position: 'absolute', visibility: 'hidden', top: '0', left: '0', whiteSpace: 'pre-wrap', overflowWrap: 'break-word' })
  mirror.textContent = content.value.substring(0, mentionStart)
  const marker = document.createElement('span')
  marker.textContent = '@'
  mirror.appendChild(marker)
  document.body.appendChild(mirror)
  const lineHeight = parseFloat(style.lineHeight) || marker.offsetHeight
  const textareaRect = textareaEl.getBoundingClientRect()
  const wrapperRect = wrapperEl.getBoundingClientRect()
  mentionPosition.value = {
    top: textareaRect.top - wrapperRect.top + marker.offsetTop - textareaEl.scrollTop + lineHeight,
    left: textareaRect.left - wrapperRect.left + marker.offsetLeft - textareaEl.scrollLeft,
  }
  document.body.removeChild(mirror)
}

const searchMentionedUsers = debounce((query: string) => {
  searchUsersLite(query).then((users) => {
    // drop late results for a query the user has typed past
    if (query !== mentionQuery) return
    mentionSuggestions.value = users
    activeMentionIndex.value = 0
  })
}, 300)

// Also cancels the pending search so its results can't reopen the list
const closeMentions = () => {
  mentionQuery = null
  searchMentionedUsers.cancel()
  mentionSuggestions.value = []
}

const onTextareaInput = () => {
  const textareaEl = getTextareaEl()
  if (!textareaEl) return
  mentionQuery = findMentionQuery(textareaEl)
  if (mentionQuery) {
    updateMentionPosition(textareaEl, textareaEl.selectionStart - mentionQuery.length - 1)
    searchMentionedUsers(mentionQuery)
  } else {
    closeMentions()
  }
}

const BOILERPLATE_SHORTCUTS: Record<string, [string, string]> = { b: ['[b]', '[/b]'], i: ['[i]', '[/i]'], u: ['[u]', '[/u]'] }

const submit = () => {
  // the slot's last button is the submit one, editors without slot buttons submit their enclosing form if any
  const buttons = actionsRef.value?.querySelectorAll<HTMLButtonElement>('.custom-buttons button')
  if (buttons?.length) {
    buttons[buttons.length - 1].click()
  } else {
    getTextareaEl()?.form?.requestSubmit()
  }
}

const onTextareaKeydown = (event: KeyboardEvent) => {
  if (event.ctrlKey || event.metaKey) {
    const shortcut = BOILERPLATE_SHORTCUTS[event.key.toLowerCase()]
    if (shortcut) {
      insertBoilerplate(...shortcut)
    } else if (event.key === 'Enter') {
      closeMentions()
      submit()
    } else {
      return
    }
    event.preventDefault()
    return
  }
  const count = mentionSuggestions.value.length
  if (count === 0) return
  if (event.key === 'ArrowDown') {
    activeMentionIndex.value = (activeMentionIndex.value + 1) % count
  } else if (event.key === 'ArrowUp') {
    activeMentionIndex.value = (activeMentionIndex.value - 1 + count) % count
  } else if (event.key === 'Enter' || event.key === 'Tab') {
    insertMention(mentionSuggestions.value[activeMentionIndex.value].username)
  } else {
    return
  }
  event.preventDefault()
}

// Replaces the partial mention before the caret with the full username
const insertMention = (username: string) => {
  closeMentions()
  const textareaEl = getTextareaEl()
  // re-read the query in case the caret moved since the suggestions were fetched
  const query = textareaEl && findMentionQuery(textareaEl)
  if (!query) return
  const caret = textareaEl.selectionStart
  const start = caret - query.length
  const replacement = `${username} `
  content.value = content.value.substring(0, start) + replacement + content.value.substring(caret)
  emit('valueChange', content.value)
  nextTick(() => {
    const newCaret = start + replacement.length
    textareaEl.setSelectionRange(newCaret, newCaret)
  })
}

const actionsRef = ref<HTMLElement | null>(null)

// Only new content (no initial value) is autosaved, edits of existing content would share the same key
// ponytail: keyed by the path at mount, a draft follows the editor if the route component is reused for another path
const draftKey = props.initialValue === undefined ? `bbcode-draft:${useRoute().path}:${props.name ?? props.label}` : null
// content as last loaded or submitted, the editor is dirty when it differs
let savedContent = ''
let form: HTMLFormElement | null = null
const isDirty = () => content.value.trim() !== savedContent.trim()
const markSaved = () => {
  savedContent = content.value
  if (draftKey) localStorage.removeItem(draftKey)
}
const { confirmDiscard } = useUnsavedChangesGuard(isDirty)
// the slot's buttons submit the content, so it is considered saved once one is clicked
const onCustomButtonsClick = (event: MouseEvent) => {
  if (event.target instanceof Element && event.target.closest('button')) markSaved()
}

watch(content, (value) => {
  if (!draftKey || value === savedContent) return
  if (value) localStorage.setItem(draftKey, value)
  else localStorage.removeItem(draftKey)
})

// Escape closes the mentions list, or the enclosing dialog (PrimeVue listens on the document)
// once a dirty editor's changes are confirmed to be discarded
const onEscape = (event: KeyboardEvent) => {
  if (event.key !== 'Escape') return
  if (mentionSuggestions.value.length > 0) {
    closeMentions()
  } else {
    const inDialog = textareaWrapperRef.value?.closest('.p-dialog')
    if (!inDialog || confirmDiscard()) return
  }
  event.stopImmediatePropagation()
  event.preventDefault()
}

onMounted(() => {
  savedContent = props.initialValue ?? ''
  const draft = draftKey ? localStorage.getItem(draftKey) : null
  content.value = draft ?? savedContent
  if (draft) emit('valueChange', draft)
  window.addEventListener('keydown', onEscape, true)
  // editors inside a form are submitted with it
  form = getTextareaEl()?.form ?? null
  form?.addEventListener('submit', markSaved)
})

onUnmounted(() => {
  searchMentionedUsers.cancel()
  window.removeEventListener('keydown', onEscape, true)
  form?.removeEventListener('submit', markSaved)
})

watch(
  () => props.emptyInput,
  (newVal) => {
    if (newVal) {
      content.value = ''
      markSaved()
      emit('inputEmptied', true)
    }
  },
)
</script>
<style scoped>
.bbcode-editor {
  width: 100%;
}
.boilerplate-inserters {
  width: 100%;
  margin-bottom: 0.25rem;
  display: flex;
  .p-button {
    margin-right: 0.25rem;
    padding: 0.45em;
  }
}
.message {
  height: 0;
}
.textarea-wrapper {
  position: relative;
}
.mention-suggestions {
  position: absolute;
  z-index: 10;
  min-width: 12rem;
  margin: 0.25rem 0 0;
  padding: 0.25rem;
  list-style: none;
  background-color: var(--p-content-background);
  border: 1px solid var(--p-content-border-color);
  border-radius: var(--p-content-border-radius);
  li {
    padding: 0.4rem 0.6rem;
    border-radius: var(--p-content-border-radius);
    cursor: pointer;
    &.active,
    &:hover {
      background-color: var(--p-content-hover-background);
    }
  }
}
:deep(.full-width) {
  width: 100%;
}
.custom-buttons {
  display: contents;
}
.actions {
  display: flex;
  justify-content: flex-end;
  align-items: center;
}
</style>

<style>
.bbcode-editor {
  .actions {
    .p-button {
      margin-left: 0.25rem;
    }
  }
}
</style>
