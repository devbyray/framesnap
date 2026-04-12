import { describe, it, expect } from 'vitest'

/**
 * Unit tests for M-key marker shortcut logic.
 *
 * We extract the guard logic to test it in isolation —
 * the actual handler in editor.vue follows the same rules.
 */

type EditorMode = 'photo' | 'gif'

function shouldAddMarkerOnKeydown(
	key: string,
	mode: EditorMode,
	targetTagName: string,
): boolean {
	if (targetTagName === 'input' || targetTagName === 'textarea') return false
	if (key.toLowerCase() !== 'm') return false
	if (mode !== 'photo') return false
	return true
}

describe('M-key marker shortcut guard logic', () => {
	it('adds marker when M pressed in photo mode', () => {
		expect(shouldAddMarkerOnKeydown('m', 'photo', 'div')).toBe(true)
	})

	it('adds marker when M pressed on body in photo mode', () => {
		expect(shouldAddMarkerOnKeydown('m', 'photo', 'body')).toBe(true)
	})

	it('adds marker when Caps Lock is on (key = "M")', () => {
		expect(shouldAddMarkerOnKeydown('M', 'photo', 'div')).toBe(true)
	})

	it('does NOT add marker when M pressed in gif mode', () => {
		expect(shouldAddMarkerOnKeydown('m', 'gif', 'div')).toBe(false)
	})

	it('does NOT add marker when M pressed while input is focused', () => {
		expect(shouldAddMarkerOnKeydown('m', 'photo', 'input')).toBe(false)
	})

	it('does NOT add marker when M pressed while textarea is focused', () => {
		expect(shouldAddMarkerOnKeydown('m', 'photo', 'textarea')).toBe(false)
	})

	it('does NOT add marker for other keys', () => {
		expect(shouldAddMarkerOnKeydown('ArrowLeft', 'photo', 'div')).toBe(false)
		expect(shouldAddMarkerOnKeydown('ArrowRight', 'photo', 'div')).toBe(false)
		expect(shouldAddMarkerOnKeydown(' ', 'photo', 'div')).toBe(false)
		expect(shouldAddMarkerOnKeydown('n', 'photo', 'div')).toBe(false)
	})
})
