import { describe, it, expect } from 'vitest'

const EBBINGHAUS_INTERVALS = [1, 2, 4, 7, 15, 30]

function generateReviewDates(startDateStr: string): { dayNumber: number; date: string }[] {
  const [year, month, day] = startDateStr.split('-').map(Number)
  const start = new Date(Date.UTC(year, month - 1, day))
  return EBBINGHAUS_INTERVALS.map(interval => {
    const d = new Date(Date.UTC(year, month - 1, day + interval))
    return {
      dayNumber: interval,
      date: d.toISOString().split('T')[0],
    }
  })
}

function inheritPriority(parentPriority: number): number {
  return Math.min(parentPriority + 1, 4)
}

describe('Ebbinghaus review dates', () => {
  it('generates 6 review dates', () => {
    const dates = generateReviewDates('2026-01-01')
    expect(dates).toHaveLength(6)
  })

  it('day 1 is start date + 1 day', () => {
    const dates = generateReviewDates('2026-01-01')
    expect(dates[0].date).toBe('2026-01-02')
    expect(dates[0].dayNumber).toBe(1)
  })

  it('correct intervals for day numbers', () => {
    const dates = generateReviewDates('2026-01-01')
    const intervals = dates.map(d => d.dayNumber)
    expect(intervals).toEqual([1, 2, 4, 7, 15, 30])
  })

  it('day 30 is start + 30 days', () => {
    const dates = generateReviewDates('2026-01-01')
    expect(dates[5].date).toBe('2026-01-31')
  })

  it('handles month boundary', () => {
    const dates = generateReviewDates('2026-01-31')
    expect(dates[0].date).toBe('2026-02-01')
  })

  it('handles leap year', () => {
    const dates = generateReviewDates('2024-02-28')
    expect(dates[0].date).toBe('2024-02-29')
  })
})

describe('Priority inheritance', () => {
  it('demotes by 1', () => {
    expect(inheritPriority(1)).toBe(2)
    expect(inheritPriority(2)).toBe(3)
    expect(inheritPriority(3)).toBe(4)
  })

  it('clamps at 4', () => {
    expect(inheritPriority(4)).toBe(4)
    expect(inheritPriority(5)).toBe(4)
    expect(inheritPriority(10)).toBe(4)
  })
})
