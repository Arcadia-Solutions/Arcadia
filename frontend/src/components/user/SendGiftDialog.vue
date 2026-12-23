<template>
  <div class="send-gift">
    <Message v-if="massGiftReceivers" severity="info" size="small">
      {{ t('user.gift.mass_gift_hint') }}
    </Message>
    <FloatLabel v-if="publicArcadiaSettings.displayable_user_stats.includes(DisplayableUserStats.BonusPoints)">
      <InputNumber name="bonus_points" v-model="displayBonusPoints" :min="0" fluid @input="({ value }) => (displayBonusPoints = Number(value ?? 0))" />
      <label for="bonus_points">{{ publicArcadiaSettings.bonus_points_alias }}</label>
    </FloatLabel>
    <FloatLabel v-if="publicArcadiaSettings.displayable_user_stats.includes(DisplayableUserStats.FreeleechTokens)">
      <InputNumber
        name="freeleech_tokens"
        v-model="gift.freeleech_tokens"
        :min="0"
        fluid
        @input="({ value }) => (gift.freeleech_tokens = Number(value ?? 0))"
      />
      <label for="freeleech_tokens">{{ t('user.gift.freeleech_tokens') }}</label>
    </FloatLabel>
    <Message v-if="massGiftReceivers" severity="info" size="small">
      {{ t('user.gift.mass_gift_total', [massGiftReceivers.amount.toLocaleString(), massGiftTotal]) }}
    </Message>
    <FloatLabel>
      <Textarea class="message" name="message" v-model="gift.message" rows="5" />
      <label for="message">{{ t('user.gift.message') }}</label>
    </FloatLabel>
    <Button :label="t('user.gift.send')" size="small" :loading :disabled="!gift.bonus_points && !gift.freeleech_tokens" @click="sendGift()" />
  </div>
</template>

<script setup lang="ts">
import { showToast } from '@/main'
import { formatBp, rawToDisplayBp, displayToRawBp } from '@/services/helpers'
import { createGift, createMassGift, DisplayableUserStats, type MassGiftRequest, type UserCreatedGift } from '@/services/api-schema'
import { Textarea, FloatLabel, InputNumber, Message } from 'primevue'
import Button from 'primevue/button'
import { ref, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'

type GiftContent = Omit<UserCreatedGift, 'receiver_id'>

const props = defineProps<{
  /** the id of a user, or a filter to send the gift to every user matching it, with the amount of users matching it */
  receiver: number | { filter: Omit<MassGiftRequest, keyof GiftContent>; amount: number }
}>()

const { t } = useI18n()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()

const gift = ref<GiftContent>({
  bonus_points: 0,
  freeleech_tokens: 0,
  message: '',
})
const massGiftReceivers = computed(() => (typeof props.receiver === 'number' ? null : props.receiver))
const displayBonusPoints = computed({
  get: () => rawToDisplayBp(gift.value.bonus_points, publicArcadiaSettings.bonus_points_decimal_places),
  set: (value: number) => {
    gift.value.bonus_points = displayToRawBp(value, publicArcadiaSettings.bonus_points_decimal_places)
  },
})

const massGiftTotal = computed(() => {
  const receiversAmount = massGiftReceivers.value?.amount ?? 0
  const totals: string[] = []
  if (publicArcadiaSettings.displayable_user_stats.includes(DisplayableUserStats.BonusPoints)) {
    const bonusPoints = formatBp(gift.value.bonus_points * receiversAmount, publicArcadiaSettings.bonus_points_decimal_places, true)
    totals.push(`${bonusPoints} ${publicArcadiaSettings.bonus_points_alias}`)
  }
  if (publicArcadiaSettings.displayable_user_stats.includes(DisplayableUserStats.FreeleechTokens)) {
    totals.push(`${(gift.value.freeleech_tokens * receiversAmount).toLocaleString()} ${t('user.gift.freeleech_tokens')}`)
  }
  return totals.join(', ')
})

const loading = ref(false)

const emit = defineEmits<{
  sent: []
}>()

const sendGift = () => {
  loading.value = true
  const successMessage =
    typeof props.receiver === 'number'
      ? createGift({ ...gift.value, receiver_id: props.receiver }).then(() => t('user.gift.sent_success'))
      : createMassGift({ ...gift.value, ...props.receiver.filter }).then((result) => t('user.gift.mass_sent_success', [result.gifts_sent]))
  successMessage
    .then((message) => {
      showToast('Success', message, 'success', 4000)
      emit('sent')
    })
    .finally(() => {
      loading.value = false
    })
}
</script>

<style scoped>
.send-gift {
  padding-top: 20px;
  width: 30em;
  max-width: 100%;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  gap: 1rem;
}
.message {
  width: 25em;
  max-width: 100%;
}
</style>
