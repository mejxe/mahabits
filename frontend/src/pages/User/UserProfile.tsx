import { Link } from 'react-router'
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
        <GoalList username={user.username} goals={user.goals} />
      </section>
    </>
  )
}

function GoalList({ username, goals }: { username: string; goals: Goal[] }) {
  if (goals.length === 0) {
    return <p className={styles.muted}>No goals yet.</p>
  }

  return (
    <ul className={styles.goals}>
      {goals.map((goal) => (
        <li key={goal.idName}>
          <Link
            className={styles.goal}
            to={`/users/${encodeURIComponent(username)}/${encodeURIComponent(goal.idName)}`}
          >
            <span>{goal.displayName}</span>
            <span className={styles.unit}>{goal.unit}</span>
          </Link>
        </li>
      ))}
    </ul>
  )
}
