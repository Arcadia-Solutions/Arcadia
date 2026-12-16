import type { EditionGroupInfoLite } from '@/services/api-schema'
import { defineStore } from 'pinia'

// the edition group the torrent form uploads to or edits a torrent of, its details decide the media kind of the torrent
export const useEditionGroupStore = defineStore('editionGroup', {
  state: (): Pick<EditionGroupInfoLite, 'id' | 'details'> => {
    return {
      id: 0,
      details: { content_type: 'movie' },
    }
  },
})
