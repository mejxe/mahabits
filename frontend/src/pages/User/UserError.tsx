import type { ApiError } from '../../api/client'
import styles from './UserPage.module.css'

type Props = {
  username: string
  error: ApiError
  onRetry: () => void
}

export function UserError({ username, error, onRetry }: Props) {
  if (error.status === 404) {
    return (
      <section role="alert">
        <h1 className={styles.heading}>User not found</h1>
        <p>There is no user called “{username}”.</p>
      </section>
    )
  }

  return (
    <section role="alert">
      <h1 className={styles.heading}>Could not load this profile</h1>
      <p>{error.message}</p>
      {error.retryable && (
        <button className={styles.retry} onClick={onRetry}>
          Try again
        </button>
      )}
    </section>
  )
}
