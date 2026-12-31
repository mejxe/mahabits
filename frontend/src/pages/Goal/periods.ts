import type { PeriodUnit } from '../../api/goals'
import { addDays, parseApiDate, toApiDate } from '../../lib/dates'

export const PERIOD_NOUN: Record<PeriodUnit, string> = {
  days: 'day',
  weeks: 'week',
  months: 'month',
}

/** The same for every date within one period. Weeks start on Monday, as in the API. */
export function periodKey(date: string, unit: PeriodUnit): string {
  switch (unit) {
    case 'days':
      return date
    case 'weeks': {
      const day = parseApiDate(date)
      return toApiDate(addDays(day, -((day.getDay() + 6) % 7)))
    }
    case 'months':
      return date.slice(0, 6)
  }
}
