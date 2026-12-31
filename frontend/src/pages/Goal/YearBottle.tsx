import type { PeriodUnit } from '../../api/goals'
import { plural } from '../../lib/plural'
import { Bottle, FilledBottle } from './Bottle'
import { PERIOD_NOUN } from './periods'
import { PERIODS_PER_BOTTLE } from './yearProgress'
import styles from './YearBottle.module.css'

type Props = {
  unit: PeriodUnit
  periodsInBottle: number
  filledBottles: number
}

export function YearBottle({ unit, periodsInBottle, filledBottles }: Props) {
  const noun = PERIOD_NOUN[unit]
  const capacity = PERIODS_PER_BOTTLE[unit]
  const left = capacity - periodsInBottle

  return (
    <div className={styles.layout}>
      <Bottle share={periodsInBottle / capacity} />
      <div className={styles.text}>
        <p className={styles.next}>
          {left === 0 ? 'Filled to the top!' : `${plural(left, `more ${noun}`)} to fill it`}
        </p>
        <p className={styles.hint}>Every {noun} with an entry adds a pinch of sand.</p>
        {filledBottles > 0 && (
          <div className={styles.filled}>
            <div className={styles.bottles} aria-hidden="true">
              {Array.from({ length: filledBottles }, (_, i) => (
                <FilledBottle key={i} />
              ))}
            </div>
            <p className={styles.hint}>{plural(filledBottles, 'bottle')} filled this year</p>
          </div>
        )}
      </div>
    </div>
  )
}
