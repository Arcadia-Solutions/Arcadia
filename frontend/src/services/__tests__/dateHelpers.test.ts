import { describe, expect, it, vi } from 'vitest'
import { formatDateToLocalString, parseDateStringToLocal } from '@/services/helpers'

vi.mock('@/main', () => ({ i18n: { global: { t: (key: string) => key } } }))

describe('local date string helpers', () => {
  it.each(['2024-05-10', '2024-01-01', '1999-12-31', '2024-02-29', '0050-07-04', '0000-02-29'])(
    'round-trips %s without shifting the calendar day',
    (dateStr) => {
      const parsed = parseDateStringToLocal(dateStr)
      expect(parsed).toBeInstanceOf(Date)
      expect(parsed && formatDateToLocalString(parsed)).toBe(dateStr)
    },
  )

  it('extracts the YYYY-MM-DD prefix from ISO timestamps without timezone shift', () => {
    const parsed = parseDateStringToLocal('2024-05-10T00:00:00Z')
    expect(parsed).toBeInstanceOf(Date)
    expect(parsed && formatDateToLocalString(parsed)).toBe('2024-05-10')
  })

  it('returns null for invalid date strings', () => {
    expect(parseDateStringToLocal('')).toBeNull()
    expect(parseDateStringToLocal('not-a-date')).toBeNull()
    expect(parseDateStringToLocal('2024-5-1')).toBeNull()
  })
})
