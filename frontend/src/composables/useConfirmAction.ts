import { useConfirm } from 'primevue/useconfirm'
import { useI18n } from 'vue-i18n'

// Shows a ConfirmDialog titled and with its accept button labelled with the action, and runs it on accept
export const useConfirmAction = () => {
  const confirm = useConfirm()
  const { t } = useI18n()
  return (actionLabel: string, accept: () => void) =>
    confirm.require({
      header: actionLabel,
      message: t('general.are_you_sure'),
      icon: 'pi pi-exclamation-triangle',
      rejectProps: { label: t('general.cancel'), severity: 'secondary', outlined: true, size: 'small' },
      acceptProps: { label: actionLabel, severity: 'danger', size: 'small' },
      accept,
    })
}
