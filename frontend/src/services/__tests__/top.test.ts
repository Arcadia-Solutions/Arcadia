import { describe, expect, it } from 'vitest'
import { customPeriodFromQuery, customPeriodLabel, customPeriodOf, customPeriodToQuery, tagFilterFromQuery } from '../top'

describe('customPeriodOf', () => {
  it('covers the whole day, month and year of the date', () => {
    const date = new Date(2024, 1, 15)
    expect(customPeriodOf('day', date)).toEqual({ type: 'day', from: date, to: date })
    expect(customPeriodOf('month', date)).toEqual({ type: 'month', from: new Date(2024, 1, 1), to: new Date(2024, 1, 29) })
    expect(customPeriodOf('year', date)).toEqual({ type: 'year', from: new Date(2024, 0, 1), to: new Date(2024, 11, 31) })
  })
})

describe('customPeriodLabel', () => {
  it('only writes the parts that define the period', () => {
    const date = new Date(2024, 1, 15)
    expect(customPeriodLabel(customPeriodOf('year', date))).toBe('2024')
    expect(customPeriodLabel(customPeriodOf('month', date))).toBe(date.toLocaleDateString('default', { month: 'long', year: 'numeric' }))
    expect(customPeriodLabel(customPeriodOf('day', date))).toBe(date.toLocaleDateString('default', { day: 'numeric', month: 'long', year: 'numeric' }))
  })
})

describe('customPeriodFromQuery', () => {
  it('reads back what is written in the url', () => {
    const query = { period: 'range', from: '2024-01-05', to: '2024-02-10' }
    expect(customPeriodToQuery(customPeriodFromQuery(query))).toEqual(query)
  })

  it('falls back to a single day', () => {
    const day = new Date(2024, 0, 5)
    expect(customPeriodFromQuery({ period: 'unknown', from: '2024-01-05' })).toEqual({ type: 'day', from: day, to: day })
  })
})

describe('tagFilterFromQuery', () => {
  it('accepts no tag, a single one and several ones', () => {
    expect(tagFilterFromQuery({})).toEqual({ tags: [], tag_match_mode: 'all' })
    expect(tagFilterFromQuery({ tags: 'drama', tag_match_mode: 'any' })).toEqual({ tags: ['drama'], tag_match_mode: 'any' })
    expect(tagFilterFromQuery({ tags: ['drama', 'live'] })).toEqual({ tags: ['drama', 'live'], tag_match_mode: 'all' })
  })
})
