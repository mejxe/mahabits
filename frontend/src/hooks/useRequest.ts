import { useEffect, useState } from 'react'
import type { ApiError } from '../api/client'

type RequestState<T> =
  | { status: 'loading' }
  | { status: 'error'; error: ApiError }
  | { status: 'success'; data: T }

/** `load` must keep its identity between renders (useCallback). */
export function useRequest<T>(load: (signal: AbortSignal) => Promise<T>) {
  const [state, setState] = useState<RequestState<T>>({ status: 'loading' })
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    const controller = new AbortController()
    const update = (next: RequestState<T>) => {
      if (!controller.signal.aborted) setState(next)
    }

    load(controller.signal).then(
      (data) => update({ status: 'success', data }),
      (error: ApiError) => update({ status: 'error', error }),
    )

    return () => controller.abort()
  }, [load, attempt])

  function retry() {
    setState({ status: 'loading' })
    setAttempt((current) => current + 1)
  }

  return { state, retry }
}
