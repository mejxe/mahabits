import { apiGet } from './client'
import type { components } from './schema'

export type User = components['schemas']['UserDataResponse']
export type Goal = components['schemas']['Goal']

export function getUser(username: string, signal?: AbortSignal) {
  return apiGet<User>(`/users/${encodeURIComponent(username)}`, signal)
}
