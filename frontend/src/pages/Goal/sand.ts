import { COLUMNS, isInside, ROWS } from './bottleShape'

/** Specks of sand that fill the bottle up to its neck. */
export const FULL_BOTTLE = 5100

/** Chance that a falling speck lags behind, which keeps the stream loose. */
const LAG = 0.2
/** Chance that a free cell above the bottle gets a new speck in one step. */
const FLOW = 0.6

/** Falling sand: every speck moves down if it can, otherwise it slides to a side. */
export class Sand {
  /** 0 is empty, anything else is the id of a speck. */
  readonly cells = new Uint16Array(COLUMNS * ROWS)
  private waiting = 0
  private isDraining = false

  /** `share` is 0 for an empty bottle and 1 for a full one. */
  pour(share: number) {
    this.isDraining = false
    this.waiting = Math.round(share * FULL_BOTTLE)
  }

  /** Lets the sand out through the bottom. */
  drain() {
    this.isDraining = true
    this.waiting = 0
  }

  /** Returns false when everything has settled. */
  step(): boolean {
    let moved = this.isDraining && this.emptyLastRow()
    for (let y = ROWS - 2; y >= 0; y--) {
      const reverse = Math.random() < 0.5
      for (let i = 0; i < COLUMNS; i++) {
        const x = reverse ? COLUMNS - 1 - i : i
        if (this.cells[index(x, y)] && this.moveDown(x, y)) moved = true
      }
    }
    return this.addSpecks() || moved
  }

  settle() {
    while (this.step());
  }

  private emptyLastRow(): boolean {
    const lastRow = this.cells.subarray(index(0, ROWS - 1))
    const hadSand = lastRow.some(Boolean)
    lastRow.fill(0)
    return hadSand
  }

  private addSpecks(): boolean {
    let hasRoom = false
    for (let x = 0; x < COLUMNS && this.waiting > 0; x++) {
      if (!this.isFree(x, 0)) continue
      hasRoom = true
      if (Math.random() < FLOW) this.cells[index(x, 0)] = this.waiting--
    }
    return hasRoom
  }

  private moveDown(x: number, y: number): boolean {
    if (this.isFree(x, y + 1) && Math.random() < LAG) return true

    const target = this.findPlaceBelow(x, y)
    if (target === null) return false

    this.cells[index(target, y + 1)] = this.cells[index(x, y)]
    this.cells[index(x, y)] = 0
    return true
  }

  private findPlaceBelow(x: number, y: number): number | null {
    if (this.isFree(x, y + 1)) return x

    // Every third speck is rough: it stops on a slope that others would slide down.
    const isRough = this.cells[index(x, y)] % 3 === 0 && isInside(x, y + 1)
    const side = Math.random() < 0.5 ? 1 : -1
    for (const dx of [side, -side]) {
      if (!this.isFree(x + dx, y)) continue
      if (this.isFree(x + dx, y + 1)) return x + dx
      if (!isRough && this.isFree(x + 2 * dx, y + 1)) return x + 2 * dx
    }
    return null
  }

  private isFree(x: number, y: number): boolean {
    return isInside(x, y) && this.cells[index(x, y)] === 0
  }
}

function index(x: number, y: number): number {
  return y * COLUMNS + x
}
