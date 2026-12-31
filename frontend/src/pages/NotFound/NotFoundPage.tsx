import { Link } from 'react-router'
import styles from './NotFoundPage.module.css'

export function NotFoundPage() {
  return (
    <section className={styles.page}>
      <title>Page not found · mahabits</title>
      <h1>Page not found</h1>
      <p>There is nothing at this address.</p>
      <Link to="/">Back to the home page</Link>
    </section>
  )
}
