import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { AxiosError, CanceledError, type AxiosResponse, type InternalAxiosRequestConfig } from 'axios'
import { flushPromises } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { useUserStore } from '@/stores/user'

const { showToast } = vi.hoisted(() => ({ showToast: vi.fn() }))
vi.mock('@/main', () => ({
  showToast,
  i18n: { global: { t: (key: string, params: unknown[]) => `${key}:${params.join(' ')}` } },
}))

const REFRESH_URL = '/api/auth/refresh-token'
const EXPIRED = { status: 401, body: 'jwt token expired' }

type Reply = { status?: number; body: unknown }
const respond = (config: InternalAxiosRequestConfig, { status = 200, body }: Reply): AxiosResponse => {
  const isText = typeof body === 'string'
  const contentType = isText ? 'text/plain' : 'application/json'
  const text = isText ? body : JSON.stringify(body)
  const response = {
    status,
    statusText: '',
    config,
    headers: { 'content-type': contentType },
    data: config.responseType === 'blob' ? new Blob([text], { type: contentType }) : text,
  }
  if (status >= 400) throw new AxiosError(`status ${status}`, undefined, config, null, response)
  return response
}
const success = (data: unknown, sideEffects: unknown[] = []): Reply => ({ body: { data, side_effects: sideEffects } })

let api: typeof import('../api').default

// what the backend accepts, each refresh replaces both tokens
let validToken: string
let validRefreshToken: string
let requests: { url?: string; method?: string; authorization: unknown; data: unknown }[]
const handleRefresh = vi.fn<(refreshToken: string) => Reply>()
const handleRequest = vi.fn<(authorization: unknown) => Reply | Promise<Reply>>()
const replaceLocation = vi.fn()
const deleteCookie = vi.fn()

const requestsTo = (url: string) => requests.filter((request) => request.url === url)
const storedTokens = () => [localStorage.getItem('arcadia_token'), localStorage.getItem('arcadia_refreshToken')]
const storeTokens = (token: string, refreshToken?: string) => {
  localStorage.setItem('arcadia_token', token)
  if (refreshToken) localStorage.setItem('arcadia_refreshToken', refreshToken)
}
const expectLoggedOut = () => {
  expect(storedTokens()).toEqual([null, null])
  expect(deleteCookie).toHaveBeenCalledWith({ name: 'arcadia_logged_in', path: '/' })
  expect(replaceLocation).toHaveBeenCalledWith('/login?redirect=%2Ftorrents%3Fpage%3D2')
}
// a request answered by the redirection to the login page never settles
const isPending = async (promise: Promise<unknown>) => {
  const settled = vi.fn()
  promise.then(settled, settled)
  await flushPromises()
  return settled.mock.calls.length === 0
}

beforeEach(async () => {
  // fresh modules, as a refresh answered by a redirection stays pending at module level
  vi.resetModules()
  api = (await import('../api')).default
  validToken = 'access-2'
  validRefreshToken = 'refresh-1'
  requests = []
  localStorage.clear()
  storeTokens('access-1', 'refresh-1')
  setActivePinia(createPinia())
  vi.stubGlobal('location', { pathname: '/torrents', search: '?page=2', replace: replaceLocation })
  vi.stubGlobal('cookieStore', { delete: deleteCookie })
  vi.spyOn(console, 'error').mockImplementation(() => {})
  handleRefresh.mockImplementation((refreshToken) => {
    if (refreshToken !== validRefreshToken) return { status: 401, body: { error: 'invalid or expired refresh token' } }
    const generation = Number(validRefreshToken.split('-')[1]) + 1
    validToken = `access-${generation}`
    validRefreshToken = `refresh-${generation}`
    return success({ token: validToken, refresh_token: validRefreshToken })
  })
  handleRequest.mockImplementation((authorization) => (authorization === `Bearer ${validToken}` ? success('ok') : EXPIRED))
  api.defaults.adapter = async (config) => {
    requests.push({ url: config.url, method: config.method, authorization: config.headers.Authorization, data: config.data })
    return respond(
      config,
      config.url === REFRESH_URL ? handleRefresh(JSON.parse(config.data).refresh_token) : await handleRequest(config.headers.Authorization),
    )
  }
})

afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
  vi.resetAllMocks()
})

describe('expired access token', () => {
  it('is refreshed once for the requests failing at the same time, which are all sent again unchanged', async () => {
    const responses = await Promise.all([api.get('/api/a'), api.post('/api/b', { name: 'x' }), api.get('/api/c')])

    expect(responses.map(({ data }) => data.data)).toEqual(['ok', 'ok', 'ok'])
    expect(handleRefresh.mock.calls).toEqual([['refresh-1']])
    for (const url of ['/api/a', '/api/b', '/api/c']) {
      expect(requestsTo(url).map(({ authorization }) => authorization)).toEqual(['Bearer access-1', 'Bearer access-2'])
    }
    expect(requestsTo('/api/b').map(({ method, data }) => [method, data])).toEqual([
      ['post', '{"name":"x"}'],
      ['post', '{"name":"x"}'],
    ])
    expect(storedTokens()).toEqual(['access-2', 'refresh-2'])
    expect(replaceLocation).not.toHaveBeenCalled()
    expect(showToast).not.toHaveBeenCalled()
  })

  it('is refreshed for a file download, whose errors are blobs too', async () => {
    handleRequest.mockImplementation((authorization) => (authorization === `Bearer ${validToken}` ? { body: 'd4:infoe' } : EXPIRED))

    const { data } = await api.get<Blob>('/api/torrents?id=1', { responseType: 'blob' })

    expect(await data.text()).toBe('d4:infoe')
    expect(requestsTo('/api/torrents?id=1').map(({ authorization }) => authorization)).toEqual(['Bearer access-1', 'Bearer access-2'])
    expect(storedTokens()).toEqual(['access-2', 'refresh-2'])
    expect(replaceLocation).not.toHaveBeenCalled()
  })

  it('is refreshed with the latest refresh token on each expiry', async () => {
    await api.get('/api/a')
    validToken = 'none'
    await api.get('/api/a')

    expect(handleRefresh.mock.calls).toEqual([['refresh-1'], ['refresh-2']])
    expect(storedTokens()).toEqual(['access-3', 'refresh-3'])
  })

  it('is refreshed again for a request refused after the refresh of another one finished', async () => {
    let refuse = () => {}
    handleRequest.mockReturnValueOnce(new Promise((resolve) => (refuse = () => resolve(EXPIRED))))
    const lateRequest = api.get('/api/late')
    await flushPromises()
    await api.get('/api/a')
    expect(storedTokens()).toEqual(['access-2', 'refresh-2'])

    refuse()
    expect((await lateRequest).data.data).toBe('ok')
    expect(requestsTo('/api/late').map(({ authorization }) => authorization)).toEqual(['Bearer access-1', `Bearer ${validToken}`])
    expect(storedTokens()).toEqual([validToken, validRefreshToken])
    expect(replaceLocation).not.toHaveBeenCalled()
  })

  it('logs out instead of looping when the retried request is refused too', async () => {
    // finite, so that a loop fails the test instead of hanging it
    for (let i = 0; i < 5; i++) handleRequest.mockReturnValueOnce(EXPIRED)

    expect(await isPending(api.get('/api/a'))).toBe(true)
    expect(requestsTo('/api/a')).toHaveLength(2)
    expect(handleRefresh).toHaveBeenCalledTimes(1)
    expectLoggedOut()
  })

  it('logs out when the refresh token was already redeemed', async () => {
    validRefreshToken = 'refresh-9'

    const [first, second] = [api.get('/api/a'), api.get('/api/b')]
    expect(await isPending(first)).toBe(true)
    expect(await isPending(second)).toBe(true)
    expect(handleRefresh).toHaveBeenCalledTimes(1)
    expect(requestsTo('/api/a')).toHaveLength(1)
    expectLoggedOut()
  })

  it('logs out and rejects the request, and the next login can refresh again', async () => {
    handleRefresh.mockReturnValueOnce({ status: 500, body: { error: 'database down' } })

    await expect(api.get('/api/a')).rejects.toMatchObject({ response: { status: 500 } })
    expect(requestsTo('/api/a')).toHaveLength(1)
    expectLoggedOut()

    storeTokens('access-1', 'refresh-1')
    expect((await api.get('/api/a')).data.data).toBe('ok')
    expect(storedTokens()).toEqual(['access-2', 'refresh-2'])
  })

  it('logs out without calling the backend when there is no refresh token', async () => {
    localStorage.removeItem('arcadia_refreshToken')

    await expect(api.get('/api/a')).rejects.toThrow('no refresh token')
    expect(handleRefresh).not.toHaveBeenCalled()
    expectLoggedOut()
  })
})

describe('other errors', () => {
  it('logs out on any other 401, without refreshing nor showing an error', async () => {
    handleRequest.mockReturnValue({ status: 401, body: 'authentication error' })

    expect(await isPending(api.get('/api/a'))).toBe(true)
    expect(requests).toHaveLength(1)
    expect(showToast).not.toHaveBeenCalled()
    expectLoggedOut()
  })

  const failWith = (error: () => Error) =>
    handleRequest.mockImplementation(() => {
      throw error()
    })

  it.each<[string, () => void]>([
    ['a two factor authentication request', () => handleRequest.mockReturnValue({ status: 428, body: { error: 'code required' } })],
    ['a cancelled request', () => failWith(() => new CanceledError())],
    ['a request aborted by the navigation', () => failWith(() => new AxiosError('Request aborted', AxiosError.ECONNABORTED))],
  ])('rejects %s without showing an error', async (_, fail) => {
    fail()
    await expect(api.get('/api/a')).rejects.toBeInstanceOf(AxiosError)
    expect(showToast).not.toHaveBeenCalled()
    expect(storedTokens()).toEqual(['access-1', 'refresh-1'])
  })

  const GENERIC = 'An unexpected error occurred.'
  it.each<[string, () => void, string]>([
    ['the message of the backend', () => handleRequest.mockReturnValue({ status: 409, body: { error: 'duplicate torrent' } }), 'duplicate torrent'],
    ['a generic message for a json body without message', () => handleRequest.mockReturnValue({ status: 500, body: {} }), GENERIC],
    ['a generic message for a text body', () => handleRequest.mockReturnValue({ status: 502, body: 'Bad Gateway' }), GENERIC],
    ['a generic message for a network error', () => failWith(() => new AxiosError('Network Error', AxiosError.ERR_NETWORK)), GENERIC],
    ['a generic message for a timeout', () => failWith(() => new AxiosError('timeout', AxiosError.ETIMEDOUT)), GENERIC],
  ])('shows %s and rejects', async (_, fail, message) => {
    fail()
    await expect(api.get('/api/a')).rejects.toBeInstanceOf(AxiosError)
    expect(showToast.mock.calls).toEqual([['error', message, 'error', 4000]])
    expect(storedTokens()).toEqual(['access-1', 'refresh-1'])
  })
})

describe('errors of a file download', () => {
  it('log out on a 401 for another reason than an expired token', async () => {
    handleRequest.mockReturnValue({ status: 401, body: 'authentication error' })

    expect(await isPending(api.get('/api/a', { responseType: 'blob' }))).toBe(true)
    expect(requests).toHaveLength(1)
    expectLoggedOut()
  })

  it.each<[unknown, string]>([
    [{ error: 'not enough bonus points' }, 'not enough bonus points'],
    [{}, 'An unexpected error occurred.'],
    ['Bad Gateway', 'An unexpected error occurred.'],
    ['', 'An unexpected error occurred.'],
  ])('with the body %j show %j', async (body, message) => {
    handleRequest.mockReturnValue({ status: 403, body })

    await expect(api.get('/api/a', { responseType: 'blob' })).rejects.toMatchObject({ response: { status: 403, data: body } })
    expect(showToast.mock.calls).toEqual([['error', message, 'error', 4000]])
  })
})

describe('requests', () => {
  it.each([
    ['/api/torrents', 'access-1', 'Bearer access-1'],
    ['/api/torrents', null, undefined],
    ['/api/auth/login', 'access-1', undefined],
    ['/api/auth/register', 'access-1', undefined],
  ])('to %s with the stored token %s has the Authorization header %s', async (url, token, expected) => {
    localStorage.clear()
    if (token) storeTokens(token)
    handleRequest.mockReturnValue(success('ok'))
    await api.get(url)
    expect(requests[0].authorization).toBe(expected)
  })

  it.each([
    [{ ids: [1, 2], name: 'x' }, 'ids[]=1&ids[]=2&name=x'],
    [{ a: null, b: undefined, c: 0, d: false, e: '' }, 'c=0&d=false&e='],
    [{ empty: [] }, ''],
    [{ 'k&y': 'a&b=c d/é#', tags: ['x&y'] }, 'k%26y=a%26b%3Dc%20d%2F%C3%A9%23&tags[]=x%26y'],
  ])('serializes the params %j', (params, expected) => {
    expect(api.getUri({ baseURL: '', url: '/api/a', params })).toBe(expected ? `/api/a?${expected}` : '/api/a')
  })
})

it('shows the custom message of a response', async () => {
  handleRequest.mockReturnValue(success('ok', [{ type: 'custom_message', message: 'Something to know' }]))

  await api.get('/api/a')

  expect(showToast.mock.calls).toEqual([['', 'Something to know', 'info', 8000]])
})

describe('bonus points side effect', () => {
  it('adds the points to the user and shows them in the unit of the site', async () => {
    useUserStore().bonus_points = 1000
    usePublicArcadiaSettingsStore().$patch({ bonus_points_decimal_places: 2, bonus_points_alias: 'BP' })
    handleRequest.mockReturnValue(success('ok', [{ type: 'other' }, { type: 'bonus_points', amount: 500 }]))

    await api.post('/api/a')

    expect(useUserStore().bonus_points).toBe(1500)
    expect(showToast.mock.calls).toEqual([['', 'side_effects.bonus_points_earned:5 BP', 'success', 4000]])
  })

  it('leaves the user alone without it', async () => {
    useUserStore().bonus_points = 1000
    handleRequest.mockReturnValue(success('ok'))

    await api.post('/api/a')

    expect(useUserStore().bonus_points).toBe(1000)
    expect(showToast).not.toHaveBeenCalled()
  })
})
