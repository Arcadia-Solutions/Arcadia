import { flushPromises, mount } from '@vue/test-utils'
import { createPinia } from 'pinia'
import PrimeVue from 'primevue/config'
import { expect, it, vi } from 'vitest'
import { useUserStore } from '@/stores/user'
import EditUserDialog from '../EditUserDialog.vue'

vi.mock('vue-i18n', () => ({ useI18n: () => ({ t: (key: string) => key }) }))
vi.mock('@/main', () => ({ showToast: vi.fn() }))
vi.mock('@/services/api-schema', () => ({ editUser: vi.fn(), staffEditUser: vi.fn() }))
vi.mock('@/components/community/BBCodeEditor.vue', () => ({ default: { template: '<div />' } }))

const mountDialog = async (userId?: number) => {
  const pinia = createPinia()
  const user = useUserStore(pinia)
  user.permissions = ['edit_user']
  const wrapper = mount(EditUserDialog, {
    props: { userId, initialUser: { email: 'user@example.com', description: '' } },
    global: { plugins: [pinia, PrimeVue] },
  })
  await flushPromises()
  return { wrapper, user }
}

it('requires reset permission only for the email when editing another user', async () => {
  const { wrapper, user } = await mountDialog(42)
  const email = wrapper.get<HTMLInputElement>('input[name="email"]')
  expect(email.element.disabled).toBe(true)
  expect(wrapper.get<HTMLInputElement>('input[name="avatar"]').element.disabled).toBe(false)

  user.permissions.push('generate_reset_password_token')
  await flushPromises()
  expect(email.element.disabled).toBe(false)
})

it('allows changing your own email with your current password', async () => {
  const { wrapper } = await mountDialog()
  const email = wrapper.get<HTMLInputElement>('input[name="email"]')
  expect(email.element.disabled).toBe(false)
  await email.setValue('new@example.com')
  expect(wrapper.find('input[name="current_password"]').exists()).toBe(true)
})
