import { useState } from 'react'
import type { Contribution } from '../../api/contributions'
import type { VerboseGoal } from '../../api/goals'
import { plural } from '../../lib/plural'
import { ChartSection } from './ChartSection'
import { DailyBars } from './DailyBars'
import { lastDays, lastMonths, type Day } from './days'
import { GoalSummary } from './GoalSummary'
import { MonthLines } from './MonthLines'
import { PERIOD_NOUN } from './periods'
import { YearBottle } from './YearBottle'
import { yearProgress } from './yearProgress'

type Props = {
  username: string
  goal: VerboseGoal
  contributions: Contribution[]
}

export function GoalView({ username, goal, contributions }: Props) {
  const [today] = useState(() => new Date())
  const unit = goal.frequency?.period ?? 'days'
  const year = yearProgress(today, contributions, unit)
  const months = lastMonths(6, today, contributions)
  const days = lastDays(15, today, contributions)
  const activeDays = months.flatMap((month) => month.days).filter((day) => day.value).length

  return (
    <>
      <GoalSummary username={username} goal={goal} />
      <ChartSection
        title="Last 6 months"
        summary={`active on ${plural(activeDays, 'day')}`}
      >
        <MonthLines months={months} unit={goal.unit} />
      </ChartSection>
      <ChartSection
        title="Last 15 days"
        summary={`${sum(days).toLocaleString('en-GB')} ${goal.unit}`}
      >
        <DailyBars days={days} unit={goal.unit} />
      </ChartSection>
      <ChartSection
        title={`${today.getFullYear()} so far`}
        summary={`${plural(year.activePeriods, PERIOD_NOUN[unit])} · ${year.total.toLocaleString('en-GB')} ${goal.unit}`}
      >
        <YearBottle unit={unit} periodsInBottle={year.periodsInBottle} filledBottles={year.filledBottles} />
      </ChartSection>
    </>
  )
}

function sum(days: Day[]): number {
  return days.reduce((total, day) => total + (day.value ?? 0), 0)
}
