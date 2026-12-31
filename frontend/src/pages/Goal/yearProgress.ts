import type { Contribution } from '../../api/contributions'
import type { PeriodUnit } from '../../api/goals'
import { toApiDate } from '../../lib/dates'
import { periodKey } from './periods'

/** Active periods, not amounts, fill the bottle, so progress does not depend on the unit. */
export const PERIODS_PER_BOTTLE: Record<PeriodUnit, number> = {
  days: 30,
  weeks: 10,
  months: 6,
}

export function yearProgress(today: Date, contributions: Contribution[], unit: PeriodUnit) {
  const from = `${today.getFullYear()}0101`
  const to = toApiDate(today)
  const active = contributions.filter(
    ({ date, value }) => value > 0 && date >= from && date <= to,
  )
  const activePeriods = new Set(active.map(({ date }) => periodKey(date, unit))).size
  const capacity = PERIODS_PER_BOTTLE[unit]
  const remainder = activePeriods % capacity
  const isJustFilled = activePeriods > 0 && remainder === 0

  return {
    activePeriods,
    total: active.reduce((sum, { value }) => sum + value, 0),
    filledBottles: Math.floor(activePeriods / capacity),
    /** A full bottle stays full until the next active period starts a new one. */
    periodsInBottle: isJustFilled ? capacity : remainder,
  }
}
