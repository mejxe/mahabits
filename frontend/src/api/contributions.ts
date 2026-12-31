import { apiGet } from './client'
import type { components } from './schema'

export type Contribution = components['schemas']['GoalContribution']
type ContributionsResponse = components['schemas']['GoalContributionsResponse']

export async function getContributions(
  username: string,
  goalId: string,
  signal?: AbortSignal,
): Promise<Contribution[]> {
  const path = `/users/${encodeURIComponent(username)}/${encodeURIComponent(goalId)}/all`
  const { contributions } = await apiGet<ContributionsResponse>(path, signal)
  return Object.values(contributions)
}
