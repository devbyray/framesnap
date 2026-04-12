import { describe, it, expect } from 'vitest'

/**
 * Unit tests for GifControls time formatting helpers.
 * We extract the logic here to test it in isolation.
 */

function formatMinSec(secs: number): string {
	const m = Math.floor(secs / 60)
	const s = Math.floor(secs % 60)
	return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
}

function parseMinSec(str: string): number {
	const parts = str.trim().split(':')
	if (parts.length === 2) {
		const m = parseInt(parts[0], 10)
		const s = parseFloat(parts[1])
		if (!isNaN(m) && !isNaN(s)) return m * 60 + s
	}
	const v = parseFloat(str)
	return isNaN(v) ? 0 : v
}

describe('formatMinSec', () => {
	it('formats zero as 00:00', () => {
		expect(formatMinSec(0)).toBe('00:00')
	})

	it('formats 65 seconds as 01:05', () => {
		expect(formatMinSec(65)).toBe('01:05')
	})

	it('formats 3599 as 59:59', () => {
		expect(formatMinSec(3599)).toBe('59:59')
	})

	it('truncates fractional seconds (floor)', () => {
		expect(formatMinSec(5.9)).toBe('00:05')
	})

	it('formats 600 as 10:00', () => {
		expect(formatMinSec(600)).toBe('10:00')
	})
})

describe('parseMinSec', () => {
	it('parses "01:05" as 65', () => {
		expect(parseMinSec('01:05')).toBe(65)
	})

	it('parses "00:00" as 0', () => {
		expect(parseMinSec('00:00')).toBe(0)
	})

	it('parses "10:00" as 600', () => {
		expect(parseMinSec('10:00')).toBe(600)
	})

	it('parses plain number string as fallback', () => {
		expect(parseMinSec('30')).toBe(30)
	})

	it('returns 0 for invalid input', () => {
		expect(parseMinSec('abc')).toBe(0)
	})

	it('parses "5:30" (single-digit minutes) as 330', () => {
		expect(parseMinSec('5:30')).toBe(330)
	})

	it('round-trips formatMinSec → parseMinSec', () => {
		const secs = 333
		expect(parseMinSec(formatMinSec(secs))).toBe(secs)
	})
})
