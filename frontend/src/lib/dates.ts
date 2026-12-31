/** Dates in the API are `YYYYMMDD` strings without a time zone, so we read them as local days. */
export function parseApiDate(value: string): Date {
  return new Date(+value.slice(0, 4), +value.slice(4, 6) - 1, +value.slice(6, 8))
}

export function toApiDate(date: Date): string {
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')
  return `${date.getFullYear()}${month}${day}`
}

export function addDays(date: Date, days: number): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate() + days)
}

const dayFormat = new Intl.DateTimeFormat('en-GB', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
})
const shortDayFormat = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short' })
const monthFormat = new Intl.DateTimeFormat('en-GB', { month: 'short' })

export const formatDay = (date: Date) => dayFormat.format(date)
export const formatShortDay = (date: Date) => shortDayFormat.format(date)
export const formatMonth = (date: Date) => monthFormat.format(date)
