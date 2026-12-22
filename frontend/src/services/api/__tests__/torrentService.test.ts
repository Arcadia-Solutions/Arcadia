import { expect, it, vi } from 'vitest'
import type { InternalAxiosRequestConfig } from 'axios'
import api from '../api'
import { uploadTorrent } from '../torrentService'

vi.mock('@/main', () => ({}))

it('uploads the torrent as multipart, with one field per log and without the empty values', async () => {
  const requests: InternalAxiosRequestConfig[] = []
  api.defaults.adapter = async (config) => {
    requests.push(config)
    return { status: 200, statusText: '', headers: {}, config, data: { data: { id: 7 }, side_effects: [] } }
  }
  const torrentFile = new File(['d4:infoe'], 'a.torrent')

  const torrent = await uploadTorrent({
    torrent_file: torrentFile,
    logs: ['first, log', 'second log'],
    extras: ['booklet', 'trailer'],
    features: [],
    uploaded_as_anonymous: false,
    bonus_points_snatch_cost: 0,
    description: '',
    video_codec: null,
    version: undefined,
  })

  expect(torrent).toEqual({ id: 7 })
  expect(requests).toHaveLength(1)
  expect(requests[0]).toMatchObject({ method: 'post', url: '/api/torrents' })
  expect(requests[0].headers.getContentType()).toBe('multipart/form-data')
  const data: FormData = requests[0].data
  expect(data).toBeInstanceOf(FormData)
  expect([...data.entries()].filter(([key]) => key !== 'torrent_file')).toEqual([
    ['logs', 'first, log'],
    ['logs', 'second log'],
    ['extras', 'booklet,trailer'],
    ['features', ''],
    ['uploaded_as_anonymous', 'false'],
    ['bonus_points_snatch_cost', '0'],
    ['description', ''],
  ])
  expect(data.get('torrent_file')).toBe(torrentFile)
})
