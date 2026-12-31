import { Link } from 'react-router'
import type { GoalAction } from '../../api/goals'
import styles from './GoalActions.module.css'

const KIND_LABEL: Record<GoalAction['kind'], string> = {
  increment: 'adds to',
  set: 'fills if empty',
}

type Props = { username: string; actions: GoalAction[] }

export function GoalActions({ username, actions }: Props) {
  return (
    <table className={styles.actions}>
      <caption>Special entry</caption>
      <tbody>
        {actions.map(({ goal, kind }) => (
          <tr key={goal}>
            <th scope="row">{KIND_LABEL[kind]}</th>
            <td>
              <Link to={`/users/${encodeURIComponent(username)}/${encodeURIComponent(goal)}`}>
                {goal}
              </Link>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  )
}
