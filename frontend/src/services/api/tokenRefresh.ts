import { refreshToken as callRefreshToken, type LoginResponse } from '@/services/api-schema'

export function storeTokens(tokens: LoginResponse) {
  localStorage.setItem('arcadia_token', tokens.token)
  localStorage.setItem('arcadia_refreshToken', tokens.refresh_token)
}

// a refresh token can only be redeemed once, so concurrent callers share the same refresh
let pendingRefresh: Promise<string> | null = null

export async function refreshAccessToken(): Promise<string> {
  const refresh = localStorage.getItem('arcadia_refreshToken')
  if (!refresh) return Promise.reject(new Error('no refresh token'))
  pendingRefresh ??= callRefreshToken({ refresh_token: refresh })
    .then((tokens) => {
      storeTokens(tokens)
      return tokens.token
    })
    .finally(() => {
      pendingRefresh = null
    })
  return pendingRefresh
}
