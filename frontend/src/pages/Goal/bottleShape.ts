export const COLUMNS = 92
export const ROWS = 127
/** Above the rim there is only falling sand, no glass. */
export const RIM_ROW = 10

const CENTER = COLUMNS / 2
const NECK_WIDTH = 7
const BELLY = { row: 90, radius: 42 }

// The shoulder is an arc tangent to both the straight neck and the round belly.
const SHOULDER_RADIUS = 12
const SHOULDER_ROW =
  BELLY.row - Math.sqrt((BELLY.radius + SHOULDER_RADIUS) ** 2 - (NECK_WIDTH + SHOULDER_RADIUS) ** 2)
const BELLY_START =
  BELLY.row - ((BELLY.row - SHOULDER_ROW) * BELLY.radius) / (BELLY.radius + SHOULDER_RADIUS)

export function wallsAt(row: number): { left: number; right: number } {
  const width = halfWidth(row)
  return { left: CENTER - width, right: CENTER + width }
}

export function isInside(x: number, y: number): boolean {
  if (y < 0 || y >= ROWS) return false
  const { left, right } = wallsAt(y + 0.5)
  return x + 0.5 > left && x + 0.5 < right
}

function halfWidth(row: number): number {
  if (row <= SHOULDER_ROW) return NECK_WIDTH
  if (row <= BELLY_START) {
    return NECK_WIDTH + SHOULDER_RADIUS - arc(SHOULDER_RADIUS, row - SHOULDER_ROW)
  }
  return arc(BELLY.radius, row - BELLY.row)
}

function arc(radius: number, offset: number): number {
  return Math.sqrt(radius ** 2 - offset ** 2)
}
