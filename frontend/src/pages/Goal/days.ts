import type { Contribution } from '../../api/contributions'
import { addDays, formatShortDay, toApiDate } from '../../lib/dates'

export type Day = { date: Date; value: number | null }
export type Month = { firstDay: Date; days: Day[] }

type Values = Map<string, number>

export function lastDays(count: number, today: Date, contributions: Contribution[]): Day[] {
  const values = byDate(contributions)
  return Array.from({ length: count }, (_, i) => toDay(addDays(today, i - count + 1), values))
}

export function lastMonths(
  count: number,
  today: Date,
  contributions: Contribution[],
): Month[] {
  const values = byDate(contributions)
  return Array.from({ length: count }, (_, i) => {
    const firstDay = new Date(today.getFullYear(), today.getMonth() - count + 1 + i, 1)
    const days: Day[] = []
    for (
      let date = firstDay;
      date.getMonth() === firstDay.getMonth() && date <= today;
      date = addDays(date, 1)
    ) {
      days.push(toDay(date, values))
    }
    return { firstDay, days }
  })
}

export function describeDay({ date, value }: Day, unit: string): string {
  const amount = value === null ? 'no entry' : `${value.toLocaleString('en-GB')} ${unit}`
  return `${formatShortDay(date)}: ${amount}`
}

function byDate(contributions: Contribution[]): Values {
  return new Map(contributions.map(({ date, value }) => [date, value]))
}

function toDay(date: Date, values: Values): Day {
  return { date, value: values.get(toApiDate(date)) ?? null }
}
