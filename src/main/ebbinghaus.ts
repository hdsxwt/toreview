const INTERVALS = [1, 2, 4, 7, 15, 30]

export interface ReviewDate {
  dayNumber: number
  date: string
}

export function generateReviewDates(startDate: string): ReviewDate[] {
  const start = new Date(startDate + 'T00:00:00')
  return INTERVALS.map((interval) => {
    const d = new Date(start)
    d.setDate(d.getDate() + interval)
    return {
      dayNumber: interval,
      date: d.toISOString().split('T')[0]
    }
  })
}

export function inheritPriority(parentPriority: number): number {
  return Math.min(parentPriority + 1, 4)
}
