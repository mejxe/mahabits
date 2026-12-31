import type { CSSProperties } from 'react'
import { formatMonth } from '../../lib/dates'
import { DayPopup } from './DayPopup'
import type { Day, Month } from './days'
import styles from './MonthLines.module.css'

type Props = {
  months: Month[]
  unit: string
}

const LAST_DAY = 31
const LABELLED_DAYS = [1, 5, 10, 15, 20, 25, 30]

export function MonthLines({ months, unit }: Props) {
  const highest = Math.max(0, ...months.flatMap(({ days }) => days.map((day) => day.value ?? 0)))
  const share = (day: Day) => (day.value ?? 0) / Math.max(highest, 1)
  const today = months.at(-1)?.days.at(-1)

  return (
    <>
      <div className={styles.header} aria-hidden="true">
        {LABELLED_DAYS.map((day) => (
          <span key={day} className={styles.dayLabel} style={vars({ x: position(day) })}>
            {day}
          </span>
        ))}
      </div>
      {months.map(({ firstDay, days }) => (
        <div key={firstDay.getTime()} className={styles.month}>
          <span className={styles.monthLabel}>{formatMonth(firstDay)}</span>
          <TrendLine shares={days.map(share)} monthLength={monthLength(firstDay)} />
          <ol className={styles.days}>
            {days.map((day) => (
              <li
                key={day.date.getTime()}
                className={styles.day}
                style={vars({ x: position(day.date.getDate()), at: share(day) })}
              >
                <span className={day === today ? styles.today : styles.point} />
                <DayPopup day={day} unit={unit} position={position(day.date.getDate())} />
              </li>
            ))}
          </ol>
        </div>
      ))}
      {highest > 0 && (
        <p className={styles.scale}>
          highest day: {highest.toLocaleString('en-GB')} {unit}
        </p>
      )}
    </>
  )
}

/** Where the day lies between the 1st (0) and the 31st (1). */
function position(dayOfMonth: number): number {
  return (dayOfMonth - 1) / (LAST_DAY - 1)
}

function monthLength(firstDay: Date): number {
  return new Date(firstDay.getFullYear(), firstDay.getMonth() + 1, 0).getDate()
}

function vars(values: { x: number; at?: number }) {
  return { '--x': values.x, '--at': values.at } as CSSProperties
}

function TrendLine({ shares, monthLength }: { shares: number[]; monthLength: number }) {
  const line = trendPath(shares)
  const area = `${line} V 1 H 0 Z`

  return (
    <svg
      className={styles.trend}
      viewBox={`0 0 ${LAST_DAY - 1} 1`}
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <path className={styles.baseline} d={`M 0 1 H ${monthLength - 1}`} />
      <path className={styles.area} d={area} />
      <path className={styles.line} d={line} />
    </svg>
  )
}

/** Goes through every point and stays flat at each one, so the curve never overshoots the data. */
function trendPath(shares: number[]): string {
  return shares
    .map((share, i) => {
      const y = 1 - share
      return i === 0 ? `M 0 ${y}` : `C ${i - 0.5} ${1 - shares[i - 1]} ${i - 0.5} ${y} ${i} ${y}`
    })
    .join(' ')
}
