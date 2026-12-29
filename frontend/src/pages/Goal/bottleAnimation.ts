import { drawSand } from './drawSand'
import { Sand } from './sand'

const STEPS_PER_SECOND = 200

export class BottleAnimation {
  private readonly sand = new Sand()
  private readonly button: HTMLElement
  private readonly context: CanvasRenderingContext2D
  private readonly share: number
  private readonly isStill = matchMedia('(prefers-reduced-motion: reduce)').matches
  private isPlaying = false
  private cancel = () => {}

  constructor(button: HTMLElement, context: CanvasRenderingContext2D, share: number) {
    this.button = button
    this.context = context
    this.share = share

    if (this.isStill) {
      this.sand.pour(share)
      this.sand.settle()
      drawSand(context, this.sand)
    } else {
      this.whenVisible(() => this.fill())
    }
  }

  replay() {
    if (this.isStill || this.isPlaying) return

    this.cancel()
    this.setPlaying(true)
    this.sand.drain()
    this.run(() => this.fill())
  }

  stop() {
    this.cancel()
    this.setPlaying(false)
  }

  private fill() {
    this.setPlaying(true)
    this.sand.pour(this.share)
    this.run(() => this.setPlaying(false))
  }

  private setPlaying(isPlaying: boolean) {
    this.isPlaying = isPlaying
    // Not `disabled`, which would take the keyboard focus away.
    this.button.setAttribute('aria-disabled', String(isPlaying))
  }

  /** Runs the simulation until the sand settles. */
  private run(done: () => void) {
    const startedAt = performance.now()
    let steps = 0

    const tick = (now: number) => {
      // Tied to the clock, so that a 144 Hz screen does not pour faster than a 60 Hz one.
      const due = ((now - startedAt) / 1000) * STEPS_PER_SECOND
      let moving = true
      for (let batch = 0; steps < due && moving && batch < 10; batch++, steps++) {
        moving = this.sand.step()
      }
      drawSand(this.context, this.sand)
      if (moving) schedule()
      else done()
    }
    const schedule = () => {
      const frame = requestAnimationFrame(tick)
      this.cancel = () => cancelAnimationFrame(frame)
    }
    schedule()
  }

  private whenVisible(start: () => void) {
    const observer = new IntersectionObserver(
      (entries) => {
        if (!entries.some((entry) => entry.isIntersecting)) return
        observer.disconnect()
        start()
      },
      { threshold: 0.6 },
    )
    observer.observe(this.button)
    this.cancel = () => observer.disconnect()
  }
}
