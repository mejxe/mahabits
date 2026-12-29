import type { CSSProperties } from 'react'
import { describeDay, type Day } from './days'
import styles from './DayPopup.module.css'

type Props = {
  day: Day
  unit: string
  /** 0 for the first column of the chart, 1 for the last one. */
  position: number
}

export function DayPopup({ day, unit, position }: Props) {
  return (
    <span className={styles.popup} style={{ '--position': position } as CSSProperties}>
      {describeDay(day, unit)}
    </span>
  )
}
