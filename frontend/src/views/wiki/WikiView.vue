<template>
  <div class="actions text-center">
    <RouterLink to="/wiki/create-article" v-if="userStore.permissions.includes('create_wiki_article')">
      <i class="pi pi-plus" v-tooltip.top="t('wiki.create_article')" />
    </RouterLink>
    <RouterLink to="/wiki/search">
      <i class="pi pi-search" v-tooltip.top="t('wiki.search')" />
    </RouterLink>
  </div>
  <div v-if="wikiArticle" class="wiki-article">
    <ContentContainer :containerTitle="wikiArticle.title" class="main-content">
      <template v-if="userStore.permissions.includes('edit_wiki_article')" #top-right>
        <RouterLink :to="`/wiki/article/${wikiArticle.id}/edit`" v-tooltip.top="t('wiki.edit_article')">
          <i class="pi pi-pen-to-square" style="color: var(--p-text-color)" />
        </RouterLink>
      </template>
      <BBCodeRenderer :content="wikiArticle.body" />
    </ContentContainer>
    <div class="sidebar flex flex-column gap-3">
      <ContentContainer :containerTitle="t('wiki.article_information')">
        <dl class="metadata">
          <dt>{{ t('general.created') }}</dt>
          <dd>
            <TimeAgo :date="wikiArticle.created_at" /> {{ t('general.by') }}
            <UsernameEnriched :user="wikiArticle.created_by" />
          </dd>
          <dt>{{ t('general.updated') }}</dt>
          <dd>
            <TimeAgo :date="wikiArticle.updated_at" /> {{ t('general.by') }}
            <UsernameEnriched :user="wikiArticle.updated_by" />
          </dd>
        </dl>
      </ContentContainer>
      <ContentContainer v-if="wikiArticle.similar_wiki_articles.length > 0 || canLinkSimilarArticles" :containerTitle="t('wiki.similar_articles')">
        <template v-if="canLinkSimilarArticles" #top-right>
          <i
            class="pi pi-plus cursor-pointer"
            style="color: var(--p-text-color)"
            v-tooltip.top="t('wiki.link_similar_article')"
            @click="linkDialogVisible = true"
          />
        </template>
        <ul v-if="wikiArticle.similar_wiki_articles.length > 0" class="similar-list">
          <li v-for="similar in wikiArticle.similar_wiki_articles" :key="similar.id">
            <RouterLink :to="`/wiki/article/${similar.id}`">{{ similar.title }}</RouterLink>
            <i
              v-if="canLinkSimilarArticles"
              class="pi pi-times-circle cursor-pointer ml-1"
              style="font-size: 0.8rem"
              v-tooltip.top="t('wiki.unlink_similar_article')"
              @click="confirmAction(t('wiki.unlink_similar_article'), () => unlinkArticle(similar.id))"
            />
          </li>
        </ul>
      </ContentContainer>
    </div>
  </div>
  <Skeleton v-else height="20rem" borderRadius="10px" class="my-3" aria-hidden="true" />

  <LinkSimilarWikiArticleDialog
    v-if="wikiArticle"
    v-model:visible="linkDialogVisible"
    :articleId="wikiArticle.id"
    :linkedArticleIds="wikiArticle.similar_wiki_articles.map((s) => s.id)"
    @linked="onArticleLinked"
  />
</template>

<script setup lang="ts">
import BBCodeRenderer from '@/components/community/BBCodeRenderer.vue'
import ContentContainer from '@/components/ContentContainer.vue'
import TimeAgo from '@/components/TimeAgo.vue'
import UsernameEnriched from '@/components/user/UsernameEnriched.vue'
import { Skeleton } from 'primevue'
import LinkSimilarWikiArticleDialog from '@/components/wiki/LinkSimilarWikiArticleDialog.vue'
import { computed, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { useUserStore } from '@/stores/user'
import { useI18n } from 'vue-i18n'
import { useConfirmAction } from '@/composables/useConfirmAction'
import { getWikiArticle, unlinkSimilarWikiArticles, type WikiArticleHierarchy, type WikiSearchResult } from '@/services/api-schema'
import { showToast } from '@/main'
import { routeValue } from '@/services/helpers'

const { t } = useI18n()
const confirmAction = useConfirmAction()
const route = useRoute()
const userStore = useUserStore()

const wikiArticle = ref<WikiArticleHierarchy>()
const linkDialogVisible = ref(false)

const canLinkSimilarArticles = computed(() => userStore.permissions.includes('link_similar_wiki_articles'))

const fetchWikiArticle = () => {
  getWikiArticle(parseInt(routeValue(route.params.id))).then((article) => {
    wikiArticle.value = article
  })
}

const onArticleLinked = (linked: WikiSearchResult) => {
  if (!wikiArticle.value) return
  wikiArticle.value.similar_wiki_articles.push({ id: linked.id, title: linked.title })
  wikiArticle.value.similar_wiki_articles.sort((a, b) => a.title.localeCompare(b.title))
}

const unlinkArticle = (similarId: number) => {
  if (!wikiArticle.value) return
  const currentArticle = wikiArticle.value
  unlinkSimilarWikiArticles({
    wiki_article_id_1: currentArticle.id,
    wiki_article_id_2: similarId,
  }).then(() => {
    currentArticle.similar_wiki_articles = currentArticle.similar_wiki_articles.filter((s) => s.id !== similarId)
    showToast('Success', t('wiki.similar_article_unlinked'), 'success', 4000)
  })
}

watch(() => route.params.id, fetchWikiArticle, { immediate: true })
</script>

<style scoped>
.wiki-article {
  margin: 1rem 0;
  display: flex;
  gap: 1rem;
  align-items: flex-start;
}
.main-content {
  flex: 1;
  min-width: 0;
}
.sidebar {
  width: 250px;
  flex-shrink: 0;
}
.metadata {
  margin: 0;
}
.metadata dt {
  font-weight: bold;
}
.metadata dd {
  margin: 0 0 0.5rem;
  overflow-wrap: anywhere;
}
.metadata dd:last-child {
  margin-bottom: 0;
}
.similar-list {
  margin: 0;
  padding-left: 20px;
}
.similar-list li {
  margin: 0.25rem 0;
}
.actions {
  i {
    margin: 0 0.25rem;
    color: var(--p-text-color);
  }
}
@media (width < 768px) {
  .wiki-article {
    flex-direction: column;
  }
  .sidebar {
    width: 100%;
  }
}
</style>
