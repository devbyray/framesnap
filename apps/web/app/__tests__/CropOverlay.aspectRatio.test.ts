import { describe, it, expect } from 'vitest'
import type { CropAspectRatio } from '../composables/useImageOptions'

/**
 * Unit tests for crop aspect ratio enforcement math.
 * These mirror the lockHeight / lockWidth helpers in CropOverlay.vue.
 */

const RATIOS: Record<Exclude<CropAspectRatio, 'free'>, [number, number]> = {
	'1:1':  [1, 1],
	'16:9': [16, 9],
	'9:16': [9, 16],
	'4:3':  [4, 3],
	'3:4':  [3, 4],
}

function lockHeight(normW: number, ar: CropAspectRatio, videoW: number, videoH: number): number {
	if (ar === 'free') return normW // no-op sentinel (unused in free mode)
	const [rw, rh] = RATIOS[ar]
	const pixelW = normW * videoW
	const pixelH = pixelW * (rh / rw)
	return pixelH / videoH
}

function lockWidth(normH: number, ar: CropAspectRatio, videoW: number, videoH: number): number {
	if (ar === 'free') return normH
	const [rw, rh] = RATIOS[ar]
	const pixelH = normH * videoH
	const pixelW = pixelH * (rw / rh)
	return pixelW / videoW
}

describe('Crop aspect ratio math — lockHeight', () => {
	const VW = 1920
	const VH = 1080

	it('1:1 square on 16:9 video: width=0.5 → height = 0.5 * 1920/1080 ≈ 0.889', () => {
		const h = lockHeight(0.5, '1:1', VW, VH)
		expect(h).toBeCloseTo(0.5 * (VW / VH), 5)
	})

	it('16:9 on 16:9 video: width=1.0 → height=1.0 (fills frame)', () => {
		const h = lockHeight(1.0, '16:9', VW, VH)
		expect(h).toBeCloseTo(1.0, 5)
	})

	it('4:3 on 1920×1080 video: width=0.8 → height = 0.8*(1920/1080)*(3/4)', () => {
		const h = lockHeight(0.8, '4:3', VW, VH)
		const expected = (0.8 * VW * (3 / 4)) / VH
		expect(h).toBeCloseTo(expected, 5)
	})

	it('9:16 portrait on landscape video: width=0.3 → height > width (portrait)', () => {
		const h = lockHeight(0.3, '9:16', VW, VH)
		// height in normalised coords should be greater than width since video is landscape
		expect(h).toBeGreaterThan(0.3)
	})
})

describe('Crop aspect ratio math — lockWidth', () => {
	const VW = 1920
	const VH = 1080

	it('16:9 on 16:9 video: height=1.0 → width=1.0', () => {
		const w = lockWidth(1.0, '16:9', VW, VH)
		expect(w).toBeCloseTo(1.0, 5)
	})

	it('1:1 on 16:9 video: height=0.5 → width < 0.5 (square in landscape)', () => {
		const w = lockWidth(0.5, '1:1', VW, VH)
		const expected = (0.5 * VH) / VW
		expect(w).toBeCloseTo(expected, 5)
	})

	it('3:4 on 1920×1080 video: height=0.8 → width = height*(3/4)*(VH/VW)', () => {
		const w = lockWidth(0.8, '3:4', VW, VH)
		const expected = (0.8 * VH * (3 / 4)) / VW
		expect(w).toBeCloseTo(expected, 5)
	})
})

describe('Crop aspect ratio round-trip', () => {
	const VW = 1920
	const VH = 1080

	it('lockWidth(lockHeight(w)) ≈ w for all non-free ratios', () => {
		const testW = 0.6
		for (const ar of Object.keys(RATIOS) as Exclude<CropAspectRatio, 'free'>[]) {
			const h = lockHeight(testW, ar, VW, VH)
			const w2 = lockWidth(h, ar, VW, VH)
			expect(w2).toBeCloseTo(testW, 5)
		}
	})
})
