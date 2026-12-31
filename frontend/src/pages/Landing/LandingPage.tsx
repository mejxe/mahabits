import styles from './LandingPage.module.css'

export function LandingPage() {
  return (
    <>
      <title>mahabits</title>
      <section className={styles.hero}>
        <h1 className={styles.title}>Keep track of your habits.</h1>
        <p className={styles.lead}>
          Pages read, kilometers run, commits pushed. If you can count it, you can track it.
        </p>
      </section>
      <div className={styles.sections}>
        <section className={styles.about}>
          <h2>The app</h2>
          <p>
            You create a goal, choose what you are counting and add a number for
            each day. mahabits keeps the history and the total. Every user has a
            public profile with a list of their goals.
          </p>
        </section>
        <section className={styles.api}>
          <h2>The API</h2>
          <p>
            Everything goes through a JSON API, so you can log your progress from a
            script, a shortcut or your own app. Reading is open to everyone. To add
            goals and entries you need the API key you get when you create an
            account.
          </p>
        </section>
        <section className={styles.author}>
          <h2>The author</h2>
          <p>mahabits is made by Maciej Laskowski, also known as mejxe.</p>
        </section>
      </div>
    </>
  )
}
