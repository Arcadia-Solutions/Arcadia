import { afterEach, describe, expect, it, vi } from 'vitest'
import { titleGroupsPerReleaseYearBarChartOptions, titleGroupsPerReleaseYearChartOptions, zoomableChartOptions } from '@/services/charts'

// helpers.ts imports i18n from @/main, which mounts the app on import
vi.mock('@/main', () => ({ i18n: { global: { t: (key: string) => key } } }))

afterEach(() => {
  document.documentElement.style.cssText = ''
})

describe('zoomableChartOptions', () => {
  it.each(['line', 'area', 'column'] as const)('enables x-axis zooming and shift-panning for %s charts', (type) => {
    const chart = zoomableChartOptions(type)

    expect(chart.type).toBe(type)
    expect(chart.backgroundColor).toBe('transparent')
    expect(chart.zooming?.type).toBe('x')
    expect(chart.panning).toEqual({ enabled: true, type: 'x' })
    expect(chart.panKey).toBe('shift')
  })

  it('styles the reset zoom button from theme CSS variables with fallbacks', () => {
    const fallbackTheme = zoomableChartOptions('line').zooming?.resetButton?.theme
    expect(fallbackTheme?.fill).toBe('#1e1e1e')
    expect(fallbackTheme?.stroke).toBe('#555')
    expect(fallbackTheme?.style).toEqual({ color: '#ccc' })

    document.documentElement.style.setProperty('color', 'rgb(240, 240, 240)')
    document.documentElement.style.setProperty('--color-primary', '#12ab34')
    document.documentElement.style.setProperty('--color-background-primary', '#222222')
    document.documentElement.style.setProperty('--color-background-secondary', '#111111')
    document.documentElement.style.setProperty('--color-border', '#444444')

    const themed = zoomableChartOptions('line').zooming?.resetButton?.theme
    expect(themed?.fill).toBe('#111111')
    expect(themed?.stroke).toBe('#444444')
    expect(themed?.style).toEqual({ color: 'rgb(240, 240, 240)' })
    expect(themed?.states?.hover).toEqual({
      fill: '#222222',
      stroke: '#12ab34',
      style: { color: 'rgb(240, 240, 240)' },
    })
  })
})

describe('release year chart options', () => {
  const labels = { titleGroups: 'Title groups', count: 'Count' }

  it('returns null when no dated title groups exist', () => {
    expect(titleGroupsPerReleaseYearChartOptions([{ year: null, count: 5 }], labels)).toBeNull()
    expect(titleGroupsPerReleaseYearBarChartOptions([], labels)).toBeNull()
  })

  it('enables zooming on both release year chart builders and fills missing years', () => {
    const points = [
      { year: 2020, count: 2 },
      { year: 2022, count: 4 },
    ]
    const area = titleGroupsPerReleaseYearChartOptions(points, labels)
    const bar = titleGroupsPerReleaseYearBarChartOptions(points, labels)

    expect(area?.chart?.type).toBe('area')
    expect(area?.chart?.zooming?.type).toBe('x')
    expect(area?.chart?.panning).toEqual({ enabled: true, type: 'x' })
    expect(area?.xAxis).toMatchObject({ categories: ['2020', '2021', '2022'] })

    expect(bar?.chart?.type).toBe('column')
    expect(bar?.chart?.zooming?.type).toBe('x')
    expect(bar?.chart?.panning).toEqual({ enabled: true, type: 'x' })
    expect(bar?.xAxis).toMatchObject({ categories: ['2020', '2021', '2022'] })
  })
})
