import { beforeEach, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { logOut } from '@/components/nav_menu/navItems'
import router from '@/router'
import { logout } from '@/services/api-schema'
import { useNotificationsStore } from '../notifications'
import { useUserStore } from '../user'

vi.mock('@/main', () => ({}))
vi.mock('@/router', () => ({ default: { push: vi.fn() } }))
vi.mock('@/services/api-schema', () => ({ logout: vi.fn() }))

const signIn = () => {
  const user = useUserStore()
  user.setUser({ ...user.$state, id: 7, username: 'staff', bonus_points: 500, avatar: 'a.png', permissions: ['edit_user'] })
  user.permissions.push('read_staff_pm')
  useNotificationsStore().mentions = 3
  return user
}

beforeEach(() => {
  setActivePinia(createPinia())
  vi.stubGlobal('cookieStore', { delete: vi.fn() })
})

it('forgets everything about the user once removed, at each sign in', () => {
  const signedOut = structuredClone({ ...useUserStore().$state, permissions: [] })
  for (let i = 0; i < 2; i++) {
    const user = signIn()
    expect(user).toMatchObject({ id: 7, permissions: ['edit_user', 'read_staff_pm'] })
    user.removeUser()
    expect(user.$state).toEqual(signedOut)
    expect(user).toMatchObject({ id: 0, username: '', bonus_points: 0, avatar: null })
    expect(useNotificationsStore().mentions).toBe(0)
  }
})

it.each<[string, () => Promise<unknown>]>([
  ['done', () => Promise.resolve()],
  ['failed', () => Promise.reject(new Error('chunk not loaded'))],
])('keeps the user until the navigation to the login page is %s, as the page left still displays it', async (_, navigate) => {
  vi.mocked(logout).mockResolvedValue(undefined)
  const user = signIn()
  let idDuringNavigation: number | undefined
  vi.mocked(router.push).mockImplementation(async () => {
    await Promise.resolve()
    idDuringNavigation = user.id
    await navigate()
  })

  await logOut().catch(() => {})

  expect(router.push).toHaveBeenCalledWith('/login')
  expect(idDuringNavigation).toBe(7)
  expect(user).toMatchObject({ id: 0, permissions: [] })
})
