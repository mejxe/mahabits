import type { CSSProperties } from 'react'
import { formatMonth } from '../../lib/dates'
import { DayPopup } from './DayPopup'
import type { Day } from './days'
import { axisTicks } from './ticks'
import styles from './DailyBars.module.css'

type Props = {
  days: Day[]
  unit: string
}

const tickFormat = new Intl.NumberFormat('en-GB', { notation: 'compact' })

export function DailyBars({ days, unit }: Props) {
  const ticks = axisTicks(Math.max(...days.map((day) => day.value ?? 0)))
  const top = ticks[ticks.length - 1]

  return (
    <div className={styles.chart}>
      <div className={styles.axis} aria-hidden="true">
        {ticks.map((tick) => (
          <span key={tick} className={styles.tick} style={at(tick / top)}>
            {tickFormat.format(tick)}
          </span>
        ))}
      </div>
      <div className={styles.plot}>
        {ticks.map((tick) => (
          <span key={tick} className={styles.gridline} style={at(tick / top)} />
        ))}
        <ol className={styles.days}>
          {days.map((day, i) => (
            <li
              key={day.date.getTime()}
              className={styles.day}
              style={at((day.value ?? 0) / top)}
            >
              <span className={styles.bar} />
              <span className={styles.label} aria-hidden="true">
                {day.date.getDate()}
                {startsMonth(days, i) && (
                  <span>{formatMonth(day.date)}</span>
                )}
              </span>
              <DayPopup day={day} unit={unit} position={i / (days.length - 1)} />
            </li>
          ))}
        </ol>
      </div>
    </div>
  )
}

function at(share: number) {
  return { '--at': share } as CSSProperties
}

/** The first bar is labelled too, unless the next one starts a new month and would collide. */
function startsMonth(days: Day[], index: number): boolean {
  if (index === 0) return days[1]?.date.getDate() !== 1
  return days[index].date.getDate() === 1
}
