<template>
  <div>
    <FloatLabel>
      <Select
        v-model="minimumUserClassName"
        :options="userClasses"
        optionLabel="name"
        optionValue="name"
        inputId="minimum_user_class"
        class="select"
        showClear
        size="small"
      />
      <label for="minimum_user_class">{{ t('forum.minimum_user_class') }}</label>
    </FloatLabel>
    <p class="hint">{{ t('forum.minimum_user_class_help') }}</p>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { FloatLabel, Select } from 'primevue'
import { getAllUserClasses, type UserClass } from '@/services/api-schema'

const { t } = useI18n()

const minimumUserClassName = defineModel<string | null>({ required: true })

const userClasses = ref<UserClass[]>([])

onMounted(() => {
  getAllUserClasses().then((classes) => (userClasses.value = classes))
})
</script>

<style scoped>
.select {
  min-width: 16rem;
}
.hint {
  font-size: 0.875rem;
  opacity: 0.7;
}
</style>
