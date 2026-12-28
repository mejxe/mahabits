import { useEffect, useState } from 'react'
import type { ApiError } from '../../api/client'
import { getUser, type User } from '../../api/users'

type UserState =
  | { status: 'loading' }
  | { status: 'error'; error: ApiError }
  | { status: 'success'; user: User }

export function useUser(username: string) {
  const [state, setState] = useState<UserState>({ status: 'loading' })
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    const controller = new AbortController()
    const update = (next: UserState) => {
      if (!controller.signal.aborted) setState(next)
    }

    getUser(username, controller.signal).then(
      (user) => update({ status: 'success', user }),
      (error: ApiError) => update({ status: 'error', error }),
    )

    return () => controller.abort()
  }, [username, attempt])

  function retry() {
    setState({ status: 'loading' })
    setAttempt((current) => current + 1)
  }

  return { state, retry }
}
