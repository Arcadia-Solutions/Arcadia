import { beforeAll, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import PrimeVue from 'primevue/config'
import Tooltip from 'primevue/tooltip'
import DatePicker from 'primevue/datepicker'
import { InputNumber } from 'primevue'
import { nextTick } from 'vue'
import CreateOrEditEditionGroup from '../CreateOrEditEditionGroup.vue'
import { ContentType, Source, type UserCreatedEditionGroup } from '@/services/api-schema'

vi.mock('vue-i18n', () => ({ useI18n: () => ({ t: (key: string) => key }) }))
vi.mock('@/main', () => ({ i18n: { global: { t: (key: string) => key } } }))

beforeAll(() => {
  Object.defineProperty(window, 'matchMedia', {
    writable: true,
    value: vi.fn().mockImplementation((query: string) => ({
      matches: false,
      media: query,
      onchange: null,
      addListener: vi.fn(),
      removeListener: vi.fn(),
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      dispatchEvent: vi.fn(),
    })),
  })
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  )
})

const mountComponent = (props: InstanceType<typeof CreateOrEditEditionGroup>['$props']) =>
  mount(CreateOrEditEditionGroup, {
    props,
    global: {
      plugins: [PrimeVue],
      directives: { tooltip: Tooltip },
    },
  })

const settle = async () => {
  await nextTick()
  await flushPromises()
  await nextTick()
}

describe('CreateOrEditEditionGroup release_date', () => {
  it('prefills release_date from titleGroup as a local Date without shifting by 1 day', async () => {
    const wrapper = mountComponent({
      titleGroup: {
        id: 1,
        content_type: ContentType.Movie,
        original_release_date: '2024-05-10',
        original_release_date_only_year_known: false,
      },
    })

    await settle()

    const input = wrapper.find<HTMLInputElement>('#release_date')
    const datePicker = wrapper.findComponent(DatePicker)
    const modelValue = datePicker.props('modelValue')

    expect(input.element.value).toBe('2024-05-10')
    expect(modelValue).toBeInstanceOf(Date)
    if (modelValue instanceof Date) {
      expect([modelValue.getFullYear(), modelValue.getMonth() + 1, modelValue.getDate()]).toEqual([2024, 5, 10])
    }
    // DatePicker's internal value must stay a Date, never a raw YYYY-MM-DD string
    expect('d_value' in datePicker.vm && datePicker.vm.d_value).toBeInstanceOf(Date)
  })

  it('preserves exact release_date when submitting initialEditionGroupForm and after picking a new date', async () => {
    const initial: UserCreatedEditionGroup = {
      name: 'Blu-ray',
      description: null,
      external_links: [''],
      covers: [''],
      release_date: '2024-05-10',
      release_date_only_year_known: false,
      title_group_id: 1,
      source: Source.BluRay,
      distributor: '',
    }

    const wrapper = mountComponent({
      titleGroup: {
        id: 1,
        content_type: ContentType.Movie,
        original_release_date: '2024-05-10',
        original_release_date_only_year_known: false,
      },
      initialEditionGroupForm: initial,
    })

    await settle()

    const input = wrapper.find<HTMLInputElement>('#release_date')
    expect(input.element.value).toBe('2024-05-10')

    await wrapper.find('form').trigger('submit')
    await settle()

    const firstSubmit = wrapper.emitted('validated')
    expect(firstSubmit).toHaveLength(1)
    expect(firstSubmit?.[0]?.[0]).toMatchObject({ release_date: '2024-05-10' })

    // Pick a different date through DatePicker and resubmit
    const datePicker = wrapper.findComponent(DatePicker)
    datePicker.vm.$emit('update:modelValue', new Date(2024, 4, 15))
    await settle()

    expect(input.element.value).toBe('2024-05-15')

    await wrapper.find('form').trigger('submit')
    await settle()

    const submissions = wrapper.emitted('validated')
    expect(submissions).toHaveLength(2)
    expect(submissions?.[1]?.[0]).toMatchObject({ release_date: '2024-05-15' })
  })

  it('preserves exact release_date when autofilled via updateEditionGroupForm', async () => {
    const wrapper = mountComponent({
      titleGroup: {
        id: 2,
        content_type: ContentType.Movie,
        original_release_date: null,
        original_release_date_only_year_known: false,
      },
    })

    await settle()

    wrapper.vm.updateEditionGroupForm({
      name: 'Director Cut',
      description: null,
      external_links: [''],
      covers: [''],
      release_date: '2023-11-05',
      release_date_only_year_known: false,
      title_group_id: 2,
      source: Source.BluRay,
      distributor: '',
    })

    await settle()

    const input = wrapper.find<HTMLInputElement>('#release_date')
    const datePicker = wrapper.findComponent(DatePicker)
    expect(input.element.value).toBe('2023-11-05')
    expect('d_value' in datePicker.vm && datePicker.vm.d_value).toBeInstanceOf(Date)

    await wrapper.find('form').trigger('submit')
    await settle()

    const submissions = wrapper.emitted('validated')
    expect(submissions).toHaveLength(1)
    expect(submissions?.[0]?.[0]).toMatchObject({ release_date: '2023-11-05' })
  })

  it('clears and re-validates release_date when toggling only_year_known', async () => {
    const wrapper = mountComponent({
      titleGroup: {
        id: 3,
        content_type: ContentType.Movie,
        original_release_date: '2024-05-10',
        original_release_date_only_year_known: false,
      },
      initialEditionGroupForm: {
        name: 'Web',
        description: null,
        external_links: [''],
        covers: [''],
        release_date: '2024-05-10',
        release_date_only_year_known: false,
        title_group_id: 3,
        source: Source.Web,
        distributor: '',
      },
    })

    await settle()

    const checkbox = wrapper.find<HTMLInputElement>('#only_year_known')
    await checkbox.setValue(true)
    await settle()

    // Immediate re-validation on toggle surfaces the required-date error before submit
    expect(wrapper.text()).toContain('error.select_date')

    // Release date is required for movies, so submitting right after toggling must be blocked
    await wrapper.find('form').trigger('submit')
    await settle()
    expect(wrapper.emitted('validated')).toBeUndefined()

    // Entering a year re-validates and clears the error right away
    const yearInput = wrapper.findComponent(InputNumber)
    expect(yearInput.exists()).toBe(true)
    yearInput.vm.$emit('update:modelValue', 2024)
    await settle()
    expect(wrapper.text()).not.toContain('error.select_date')

    await wrapper.find('form').trigger('submit')
    await settle()
    const submissions = wrapper.emitted('validated')
    expect(submissions).toHaveLength(1)
    expect(submissions?.[0]?.[0]).toMatchObject({ release_date: '2024-01-01', release_date_only_year_known: true })
  })
})
