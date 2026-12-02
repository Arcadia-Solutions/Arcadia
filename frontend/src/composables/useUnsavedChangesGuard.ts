import { onMounted, onUnmounted } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'
import { useI18n } from 'vue-i18n'

// Asks for confirmation before leaving the route or closing/reloading the tab while isDirty() is true
export const useUnsavedChangesGuard = (isDirty: () => boolean) => {
  const { t } = useI18n()
  const confirmDiscard = () => !isDirty() || window.confirm(t('general.unsaved_changes_warning'))
  // browsers show their own message, the custom one can't be used here
  const onBeforeUnload = (event: BeforeUnloadEvent) => {
    if (isDirty()) event.preventDefault()
  }
  onMounted(() => window.addEventListener('beforeunload', onBeforeUnload))
  onUnmounted(() => window.removeEventListener('beforeunload', onBeforeUnload))
  onBeforeRouteLeave(confirmDiscard)
  return { confirmDiscard }
}
