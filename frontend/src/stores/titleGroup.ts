import type { TitleGroupLite } from '@/services/api-schema'
import { defineStore } from 'pinia'
import { enabledContentTypes } from '@/config'

export const useTitleGroupStore = defineStore('titleGroup', {
  // consider either making store type nullish or specifying well known default placeholder values
  state: (): TitleGroupLite => {
    return {
      id: 0,
      content_type: enabledContentTypes[0]!,
      edition_groups: [],
      name: '',
      covers: [],
      original_release_date: '',
      original_release_date_only_year_known: false,
    }
  },
})
