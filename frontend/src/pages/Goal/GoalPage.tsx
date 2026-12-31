import { useCallback } from 'react'
import { Link, useParams } from 'react-router'
import { getContributions } from '../../api/contributions'
import { getVerboseGoal } from '../../api/goals'
import { LoadError } from '../../components/LoadError/LoadError'
import { useRequest } from '../../hooks/useRequest'
import { GoalView } from './GoalView'
import styles from './GoalPage.module.css'

type Props = { username: string; goalId: string }

export function GoalPage() {
  const { username = '', goalId = '' } = useParams()

  return (
    <>
      <title>{`${goalId} · ${username} · mahabits`}</title>
      <Link className={styles.back} to={`/users/${encodeURIComponent(username)}`}>
        ← @{username}
      </Link>
      <GoalContent key={`${username}/${goalId}`} username={username} goalId={goalId} />
    </>
  )
}

function GoalContent({ username, goalId }: Props) {
  const load = useCallback(
    async (signal: AbortSignal) => {
      const [goal, contributions] = await Promise.all([
        getVerboseGoal(username, goalId, signal),
        getContributions(username, goalId, signal),
      ])
      return { goal, contributions }
    },
    [username, goalId],
  )
  const { state, retry } = useRequest(load)

  switch (state.status) {
    case 'loading':
      return <p className={styles.loading}>Loading…</p>
    case 'error':
      return (
        <LoadError title="Could not load this goal" error={state.error} onRetry={retry} />
      )
    case 'success':
      return <GoalView username={username} {...state.data} />
  }
}
