import type { ReactNode } from 'react'
import styles from './ChartSection.module.css'

type Props = {
  title: string
  summary: string
  children: ReactNode
}

export function ChartSection({ title, summary, children }: Props) {
  return (
    <section className={styles.section}>
      <header className={styles.header}>
        <h2>{title}</h2>
        <p className={styles.summary}>{summary}</p>
      </header>
      {children}
    </section>
  )
}
