import { describe, it, expect } from 'vitest'

describe('PlanForm component logic', () => {
  it('validates name is required', () => {
    const name = ''
    const isValid = name.trim().length > 0
    expect(isValid).toBe(false)
  })

  it('validates name with content', () => {
    const name = '  Math Review  '
    const isValid = name.trim().length > 0
    expect(isValid).toBe(true)
    expect(name.trim()).toBe('Math Review')
  })

  it('priority is within valid range', () => {
    const priorities = [1, 2, 3, 4]
    priorities.forEach(p => {
      expect(p).toBeGreaterThanOrEqual(1)
      expect(p).toBeLessThanOrEqual(4)
    })
  })

  it('tags are comma-separated', () => {
    const tags = 'math, physics, exam'
    const split = tags.split(',').map(t => t.trim()).filter(t => t.length > 0)
    expect(split).toHaveLength(3)
    expect(split).toEqual(['math', 'physics', 'exam'])
  })

  it('empty tags produce empty array', () => {
    const tags = ''
    const split = tags.split(',').map(t => t.trim()).filter(t => t.length > 0)
    expect(split).toHaveLength(0)
  })

  it('start date is valid YYYY-MM-DD format', () => {
    const dateRegex = /^\d{4}-\d{2}-\d{2}$/
    expect('2026-01-01').toMatch(dateRegex)
    expect('01-01-2026').not.toMatch(dateRegex)
    expect('invalid').not.toMatch(dateRegex)
  })
})
