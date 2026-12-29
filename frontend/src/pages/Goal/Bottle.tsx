import { useEffect, useRef } from 'react'
import { BottleAnimation } from './bottleAnimation'
import { COLUMNS, RIM_ROW, ROWS, wallsAt } from './bottleShape'
import { SCALE } from './drawSand'
import styles from './Bottle.module.css'

/** Keeps the stroke outside of the sand. */
const GLASS_GAP = 1
const GLASS = glassOutline()
const { left: RIM_LEFT, right: RIM_RIGHT } = wallsAt(RIM_ROW)

/** `share` is 0 for an empty bottle and 1 for a full one. */
export function Bottle({ share }: { share: number }) {
  const buttonRef = useRef<HTMLButtonElement>(null)
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const animationRef = useRef<BottleAnimation>(null)

  useEffect(() => {
    const context = canvasRef.current?.getContext('2d')
    if (!buttonRef.current || !context) return

    const animation = new BottleAnimation(buttonRef.current, context, share)
    animationRef.current = animation
    return () => animation.stop()
  }, [share])

  return (
    <button
      ref={buttonRef}
      type="button"
      className={styles.bottle}
      aria-label="Pour the sand again"
      onClick={() => animationRef.current?.replay()}
    >
      <svg className={styles.frame} viewBox={`-2 0 ${COLUMNS + 4} ${ROWS + 4}`}>
        <path className={styles.glass} d={GLASS} />
        <path className={styles.rim} d={`M ${RIM_LEFT - 1} ${RIM_ROW} h -2.5 M ${RIM_RIGHT + 1} ${RIM_ROW} h 2.5`} />
      </svg>
      <canvas
        ref={canvasRef}
        className={styles.sand}
        width={COLUMNS * SCALE}
        height={ROWS * SCALE}
      />
    </button>
  )
}

export function FilledBottle() {
  return (
    <svg className={styles.filled} viewBox={`-4 ${RIM_ROW - 4} ${COLUMNS + 8} ${ROWS - RIM_ROW + 8}`}>
      <path d={GLASS} />
    </svg>
  )
}

/** Open at the top: down the left wall, along the floor and up the right wall. */
function glassOutline(): string {
  const rows = Array.from({ length: ROWS - RIM_ROW + 1 }, (_, i) => RIM_ROW + i)
  const left = rows.map((y) => `${wallsAt(y).left - GLASS_GAP} ${y}`)
  const right = rows.map((y) => `${wallsAt(y).right + GLASS_GAP} ${y}`).reverse()
  const floor = ROWS + GLASS_GAP
  const { left: floorLeft, right: floorRight } = wallsAt(ROWS)
  return `M ${[...left, `${floorLeft + 1} ${floor}`, `${floorRight - 1} ${floor}`, ...right].join(' L ')}`
}
