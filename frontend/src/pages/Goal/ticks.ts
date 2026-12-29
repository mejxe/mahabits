/** Round axis values from 0 up to at least `max`, in whole numbers. */
export function axisTicks(max: number, intervals = 4): number[] {
  const rough = Math.max(max, 1) / intervals
  const magnitude = 10 ** Math.floor(Math.log10(rough))
  const factor = [1, 2, 5, 10].find((candidate) => candidate * magnitude >= rough) ?? 10
  const step = Math.max(1, factor * magnitude)
  const count = Math.ceil(Math.max(max, 1) / step)

  return Array.from({ length: count + 1 }, (_, i) => i * step)
}
