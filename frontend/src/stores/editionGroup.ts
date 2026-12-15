import type { EditionGroupInfoLite } from '@/services/api-schema'
import { defineStore } from 'pinia'

// the edition group the torrent form uploads to or edits a torrent of, its details decide the media kind of the torrent
// and its source whether a rip log can be attached
export const useEditionGroupStore = defineStore('editionGroup', {
  state: (): Pick<EditionGroupInfoLite, 'id' | 'details' | 'source'> => {
    return {
      id: 0,
      details: { content_type: 'movie' },
      source: null,
    }
  },
})
