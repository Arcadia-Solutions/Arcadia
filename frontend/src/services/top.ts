import type { LocationQuery, LocationQueryRaw } from 'vue-router'
import { TagMatchMode, type TopPeriod } from '@/services/api-schema'
import { formatDateToLocalString, parseDateStringToLocal, routeValue } from '@/services/helpers'

export type TagFilter = {
  tags: string[]
  tag_match_mode: TagMatchMode
}

export const tagFilterFromQuery = (query: LocationQuery): TagFilter => ({
  tags: [query.tags ?? []].flat().filter((tag) => tag !== null),
  tag_match_mode: Object.values(TagMatchMode).find((mode) => mode === query.tag_match_mode) ?? TagMatchMode.All,
})

export const customPeriodTypes = ['day', 'month', 'year', 'range'] as const
export type CustomPeriodType = (typeof customPeriodTypes)[number]

export type CustomPeriod = {
  type: CustomPeriodType
  /** the first and last days of the period */
  from: Date
  to: Date
}

/** What a container of the page lists */
export type TopSelection = {
  containerTitle: string
  period: TopPeriod | CustomPeriod
  tagFilter: TagFilter
}

/** The day, month or year `date` is in */
export const customPeriodOf = (type: Exclude<CustomPeriodType, 'range'>, date: Date): CustomPeriod => {
  switch (type) {
    case 'day':
      return { type, from: date, to: date }
    case 'month':
      return { type, from: new Date(date.getFullYear(), date.getMonth(), 1), to: new Date(date.getFullYear(), date.getMonth() + 1, 0) }
    case 'year':
      return { type, from: new Date(date.getFullYear(), 0, 1), to: new Date(date.getFullYear(), 11, 31) }
  }
}

/** The parts of the dates that are the same are only written once, e.g. `December 2026` for a month */
export const customPeriodLabel = ({ type, from, to }: CustomPeriod): string =>
  new Intl.DateTimeFormat('default', {
    year: 'numeric',
    month: type === 'year' ? undefined : 'long',
    day: type === 'day' || type === 'range' ? 'numeric' : undefined,
  }).formatRange(from, to)

export const customPeriodFromQuery = (query: LocationQuery): CustomPeriod => {
  const from = parseDateStringToLocal(routeValue(query.from)) ?? new Date()
  return {
    type: customPeriodTypes.find((type) => type === query.period) ?? 'day',
    from,
    to: parseDateStringToLocal(routeValue(query.to)) ?? from,
  }
}

export const customPeriodToQuery = ({ type, from, to }: CustomPeriod): LocationQueryRaw => ({
  period: type,
  from: formatDateToLocalString(from),
  to: formatDateToLocalString(to),
})
