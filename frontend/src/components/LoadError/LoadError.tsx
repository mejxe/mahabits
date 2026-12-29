import type { ApiError } from '../../api/client'
import styles from './LoadError.module.css'

type Props = {
  title: string
  error: ApiError
  onRetry: () => void
}

export function LoadError({ title, error, onRetry }: Props) {
  return (
    <section role="alert">
      <h1 className={styles.title}>{error.status === 404 ? error.message : title}</h1>
      {error.status === 404 ? (
        <p>Check the address for typos.</p>
      ) : (
        <p>{error.message}</p>
      )}
      {error.retryable && (
        <button className={styles.retry} onClick={onRetry}>
          Try again
        </button>
      )}
    </section>
  )
}
