// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react'
import { MemoryRouter } from 'react-router'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { App } from '../../App'
import { toApiDate } from '../../lib/dates'
import { DailyBars } from './DailyBars'
import { lastDays, lastMonths } from './days'
import { FULL_BOTTLE, Sand } from './sand'
import { axisTicks } from './ticks'
import { yearProgress } from './yearProgress'

// jsdom has no canvas
beforeEach(() => {
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null)
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

test('shows the goal returned by the API', async () => {
  const goal = {
    idName: 'books',
    displayName: 'Read more',
    createdAt: '20261201',
    contributionsSum: 1234,
    unit: 'pages',
    frequency: { period: 'weeks', hardcore: true },
    readOnly: false,
    streak: { length: 3, periods: 'weeks' },
    actions: [{ goal: 'reading', kind: 'increment' }],
  }
  const today = toApiDate(new Date())
  const contributions = { [today]: { date: today, value: 42 } }
  const fetchMock = vi.fn(async (url: string) => {
    const responses: Record<string, unknown> = {
      '/api/users/ada/books/verbose': goal,
      '/api/users/ada/books/all': { idName: 'books', contributions },
    }
    return new Response(JSON.stringify({ response: responses[url] }))
  })
  vi.stubGlobal('fetch', fetchMock)
  render(
    <MemoryRouter initialEntries={['/users/ada/books']}>
      <App />
    </MemoryRouter>,
  )

  await screen.findByRole('heading', { name: 'Read more' })
  expect(screen.getByText('1,234 pages')).toBeTruthy()
  expect(screen.getByText('every week')).toBeTruthy()
  expect(screen.getByText('3 weeks')).toBeTruthy()
  expect(screen.getByText('1 Dec 2026')).toBeTruthy()
  expect(screen.getByText('42 pages')).toBeTruthy()
  expect(screen.getByText('9 more weeks to fill it')).toBeTruthy()
  expect(screen.getByText('active on 1 day')).toBeTruthy()
  expect(screen.getByRole('link', { name: 'reading' }).getAttribute('href')).toBe(
    '/users/ada/reading',
  )
})

test('describes every day of the chart', () => {
  const days = lastDays(2, new Date(2026, 11, 28), [{ date: '20261227', value: 45 }])
  render(<DailyBars days={days} unit="pages" />)

  expect(screen.getByText('27 Dec: 45 pages')).toBeTruthy()
  expect(screen.getByText('28 Dec: no entry')).toBeTruthy()
})

test('places contributions on the right days across a year boundary', () => {
  const today = new Date(2027, 0, 3, 23, 30)
  const contributions = [
    { date: '20261231', value: 7 },
    { date: '20270103', value: 2 },
  ]

  expect(lastDays(5, today, contributions).map((day) => day.value)).toEqual([
    null, 7, null, null, 2,
  ])
  const months = lastMonths(2, today, contributions)
  expect(months.map((month) => month.days.length)).toEqual([31, 3])
  expect(months[0].days[30].value).toBe(7)
})

test('counts active days of the current year and starts a new bottle after 30', () => {
  const today = new Date(2026, 11, 28)
  const contributions = [
    { date: '20251231', value: 5 },
    { date: '20261227', value: 0 },
    { date: '20261229', value: 5 },
    ...Array.from({ length: 31 }, (_, i) => ({ date: String(20260101 + i), value: 2 })),
  ]

  expect(yearProgress(today, contributions, 'days')).toEqual({
    activePeriods: 31, total: 62, filledBottles: 1, periodsInBottle: 1,
  })
  expect(yearProgress(today, contributions.slice(0, -1), 'days')).toMatchObject({
    filledBottles: 1, periodsInBottle: 30,
  })
})

test('the bottle holds all its sand and can be emptied', () => {
  const sand = new Sand()
  sand.pour(1)
  sand.settle()
  expect(sand.cells.filter(Boolean)).toHaveLength(FULL_BOTTLE)

  sand.drain()
  sand.settle()
  expect(sand.cells.some(Boolean)).toBe(false)
})

test('weekly and monthly goals fill the bottle by periods, not days', () => {
  const today = new Date(2026, 11, 28)
  // Monday and Sunday of one week, then the Monday after it, already in the next month.
  const contributions = ['20261123', '20261129', '20261130', '20261201'].map((date) => ({
    date, value: 1,
  }))

  expect(yearProgress(today, contributions, 'weeks').periodsInBottle).toBe(2)
  expect(yearProgress(today, contributions, 'months').periodsInBottle).toBe(2)
})

test('axis ticks are round, whole and cover the maximum', () => {
  expect(axisTicks(0)).toEqual([0, 1])
  expect(axisTicks(3)).toEqual([0, 1, 2, 3])
  expect(axisTicks(45)).toEqual([0, 20, 40, 60])
  expect(axisTicks(4294967295).at(-1)).toBeGreaterThanOrEqual(4294967295)
})
