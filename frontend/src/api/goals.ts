import { apiGet } from './client'
import type { components } from './schema'

export type GoalDetails = components['schemas']['GoalDetails']
export type PeriodUnit = components['schemas']['PeriodUnit']

export function getGoal(username: string, goalId: string, signal?: AbortSignal) {
  const path = `/users/${encodeURIComponent(username)}/${encodeURIComponent(goalId)}`
  return apiGet<GoalDetails>(path, signal)
}
