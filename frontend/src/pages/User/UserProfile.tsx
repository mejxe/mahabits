import type { Goal, User } from '../../api/users'
import styles from './UserPage.module.css'

export function UserProfile({ user }: { user: User }) {
  return (
    <>
      <header className={styles.profile}>
        <h1 className={styles.name}>{user.displayName}</h1>
        <p className={styles.muted}>@{user.username}</p>
      </header>
      <section>
        <h2 className={styles.heading}>Goals</h2>
        <GoalList goals={user.goals} />
      </section>
    </>
  )
}

function GoalList({ goals }: { goals: Goal[] }) {
  if (goals.length === 0) {
    return <p className={styles.muted}>No goals yet.</p>
  }

  return (
    <ul className={styles.goals}>
      {goals.map((goal) => (
        <li key={goal.idName} className={styles.goal}>
          <span>{goal.displayName}</span>
          <span className={styles.unit}>{goal.unit}</span>
        </li>
      ))}
    </ul>
  )
}
