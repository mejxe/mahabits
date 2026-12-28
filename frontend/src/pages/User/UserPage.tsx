import { useParams } from 'react-router'
import { UserError } from './UserError'
import { UserProfile } from './UserProfile'
import { useUser } from './useUser'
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
  const { state, retry } = useUser(username)

  switch (state.status) {
    case 'loading':
      return <p className={styles.muted}>Loading…</p>
    case 'error':
      return <UserError username={username} error={state.error} onRetry={retry} />
    case 'success':
      return <UserProfile user={state.user} />
  }
}
