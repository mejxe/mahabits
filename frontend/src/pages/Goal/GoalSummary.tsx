import type { GoalDetails } from '../../api/goals'
import { formatDay, parseApiDate } from '../../lib/dates'
import { plural } from '../../lib/plural'
import { PERIOD_NOUN } from './periods'
import styles from './GoalSummary.module.css'

export function GoalSummary({ goal }: { goal: GoalDetails }) {
  const { frequency, streak } = goal

  return (
    <header>
      <h1 className={styles.name}>{goal.displayName}</h1>
      {frequency && (
        <p className={styles.frequency}>
          every {PERIOD_NOUN[frequency.period]}
          {frequency.hardcore && <span className={styles.hardcore}>hardcore</span>}
        </p>
      )}
      <dl className={styles.facts}>
        {streak && (
          <div>
            <dt>Streak</dt>
            <dd className={streak.length > 0 ? styles.streak : undefined}>
              {plural(streak.length, PERIOD_NOUN[streak.periods])}
            </dd>
          </div>
        )}
        <div>
          <dt>Total</dt>
          <dd>
            {goal.contributionsSum.toLocaleString('en-GB')} {goal.unit}
          </dd>
        </div>
        <div>
          <dt>Created</dt>
          <dd>{formatDay(parseApiDate(goal.createdAt))}</dd>
        </div>
        <div>
          <dt>Goal id</dt>
          <dd>{goal.idName}</dd>
        </div>
      </dl>
    </header>
  )
}
