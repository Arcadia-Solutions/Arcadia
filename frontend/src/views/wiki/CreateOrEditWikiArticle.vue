<template>
  <div v-if="isPageReady">
    <FloatLabel class="wiki-title" variant="in">
      <InputText v-model="wikiArticle.title" name="title" :format="false" />
      <label for="title">{{ t('general.title') }}</label>
    </FloatLabel>
    <BBCodeEditor ref="bbcodeEditor" :rows="30" :initial-value="wikiArticle.body" :label="t('wiki.article_body')" @value-change="wikiArticle.body = $event">
      <template #buttons>
        <Button v-if="isEditMode" :label="t('general.confirm')" :loading @click="editArticle" />
        <Button v-else :label="t('wiki.create_article')" :loading @click="createArticle" />
      </template>
    </BBCodeEditor>
  </div>
</template>

<script setup lang="ts">
import { routeValue } from '@/services/helpers'
import { computed, ref } from 'vue'
import { onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import BBCodeEditor from '@/components/community/BBCodeEditor.vue'
import { useI18n } from 'vue-i18n'
import { Button, FloatLabel, InputText } from 'primevue'
import { createWikiArticle, editWikiArticle, getWikiArticle, type EditedWikiArticle } from '@/services/api-schema'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const isEditMode = computed(() => useRoute().path.endsWith('/edit'))

const loading = ref(false)
const bbcodeEditor = ref<InstanceType<typeof BBCodeEditor>>()
const isPageReady = ref(false)
const wikiArticle = ref<EditedWikiArticle>({ id: 0, body: '', title: '' })

const editArticle = () => {
  loading.value = true
  editWikiArticle(wikiArticle.value)
    .then((data) => {
      bbcodeEditor.value?.markSaved()
      router.push(`/wiki/article/${data.id}`)
    })
    .catch(() => (loading.value = false))
}

const createArticle = () => {
  loading.value = true
  createWikiArticle(wikiArticle.value)
    .then((data) => {
      bbcodeEditor.value?.markSaved()
      router.push(`/wiki/article/${data.id}`)
    })
    .catch(() => (loading.value = false))
}

onMounted(() => {
  if (isEditMode.value) {
    getWikiArticle(parseInt(routeValue(route.params.id))).then((article) => {
      wikiArticle.value = article
      isPageReady.value = true
    })
  } else {
    isPageReady.value = true
  }
})
</script>

<style scoped>
.wiki-title {
  margin-bottom: 1rem;
  input {
    width: 100%;
  }
}
</style>
