import { apiGet } from './client'
import type { components } from './schema'

type Schemas = components['schemas']

export type PeriodUnit = Schemas['PeriodUnit']
export type GoalAction = Schemas['GoalAction']
export type VerboseGoal = Schemas['GoalDetailsVerbose']

export function getVerboseGoal(username: string, goalId: string, signal?: AbortSignal) {
  const path = `/users/${encodeURIComponent(username)}/${encodeURIComponent(goalId)}/verbose`
  return apiGet<VerboseGoal>(path, signal)
}
