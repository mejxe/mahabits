import { useCallback } from 'react'
import { useParams } from 'react-router'
import { getUser } from '../../api/users'
import { LoadError } from '../../components/LoadError/LoadError'
import { useRequest } from '../../hooks/useRequest'
import { UserProfile } from './UserProfile'
import styles from './UserPage.module.css'

export function UserPage() {
  const { username = '' } = useParams()

  return (
    <>
      <title>{`${username} · mahabits`}</title>
      <UserContent key={username} username={username} />
    </>
  )
}

function UserContent({ username }: { username: string }) {
  const load = useCallback((signal: AbortSignal) => getUser(username, signal), [username])
  const { state, retry } = useRequest(load)

  switch (state.status) {
    case 'loading':
      return <p className={styles.muted}>Loading…</p>
    case 'error':
      return (
        <LoadError title="Could not load this profile" error={state.error} onRetry={retry} />
      )
    case 'success':
      return <UserProfile user={state.data} />
  }
}
