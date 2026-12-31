import type { components } from './schema'

type ErrorResponse = components['schemas']['ErrorResponse']

const BASE_URL = '/api'

export class ApiError extends Error {
  readonly status: number | null
  readonly retryable: boolean

  constructor(message: string, status: number | null, retryable: boolean) {
    super(message)
    this.name = 'ApiError'
    this.status = status
    this.retryable = retryable
  }
}

export async function apiGet<T>(path: string, signal?: AbortSignal): Promise<T> {
  const { response, body } = await send(path, signal)
  const json = parseJson(body)

  if (!response.ok) {
    throw toApiError(response.status, body, json)
  }
  if (!isObject(json) || !('response' in json)) {
    throw new ApiError('Unexpected response from the server', response.status, false)
  }
  return json.response as T
}

async function send(path: string, signal?: AbortSignal) {
  try {
    const response = await fetch(BASE_URL + path, { signal })
    return { response, body: await response.text() }
  } catch (error) {
    if (signal?.aborted) throw error
    throw new ApiError('Could not reach the server', null, true)
  }
}

function toApiError(status: number, body: string, json: unknown): ApiError {
  if (isErrorResponse(json)) {
    return new ApiError(json.error, status, json.retryable)
  }
  return new ApiError(body || `Request failed (${status})`, status, status >= 500)
}

function parseJson(body: string): unknown {
  try {
    return JSON.parse(body)
  } catch {
    return undefined
  }
}

function isErrorResponse(value: unknown): value is ErrorResponse {
  return (
    isObject(value) &&
    typeof value.error === 'string' &&
    typeof value.retryable === 'boolean'
  )
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null
}
