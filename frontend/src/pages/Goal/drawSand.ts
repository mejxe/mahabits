import { COLUMNS, ROWS } from './bottleShape'
import { FULL_BOTTLE, type Sand } from './sand'

/** Canvas pixels per cell; more than one keeps the specks round on dense screens. */
export const SCALE = 3

/** Shades of the sand, as the opacity of the accent color. */
const TONES = [1, 0.92, 0.84, 0.74]

/** Looks are bound to the speck, not to the cell, so they travel with it. */
const LOOKS = Array.from({ length: FULL_BOTTLE + 1 }, () => ({
  tone: Math.floor(Math.random() * TONES.length),
  radius: (0.6 + Math.random() * 0.3) * SCALE,
  dx: (0.5 + (Math.random() - 0.5) * 0.7) * SCALE,
  dy: (0.5 + (Math.random() - 0.5) * 0.7) * SCALE,
}))

export function drawSand(context: CanvasRenderingContext2D, sand: Sand) {
  const paths = TONES.map(() => new Path2D())

  sand.cells.forEach((speck, i) => {
    if (speck === 0) return
    const { tone, radius, dx, dy } = LOOKS[speck]
    const x = (i % COLUMNS) * SCALE + dx
    const y = Math.floor(i / COLUMNS) * SCALE + dy
    paths[tone].moveTo(x + radius, y)
    paths[tone].arc(x, y, radius, 0, 2 * Math.PI)
  })

  context.clearRect(0, 0, COLUMNS * SCALE, ROWS * SCALE)
  context.fillStyle = getComputedStyle(context.canvas).color
  TONES.forEach((opacity, i) => {
    context.globalAlpha = opacity
    context.fill(paths[i])
  })
}
