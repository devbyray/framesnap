import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useGif, MAX_GIF_DURATION } from '~/composables/useGif'

const mockFetch = vi.fn()
vi.stubGlobal('fetch', mockFetch)
vi.stubGlobal('URL', {
	createObjectURL: vi.fn(() => 'blob:gif-url'),
	revokeObjectURL: vi.fn(),
})

describe('useGif', () => {
	beforeEach(() => {
		mockFetch.mockReset()
	})

	it('starts with null range and medium quality', () => {
		const { gifRange, quality, isGenerating, gifUrl, error } = useGif()
		expect(gifRange.value).toBeNull()
		expect(quality.value).toBe('medium')
		expect(isGenerating.value).toBe(false)
		expect(gifUrl.value).toBeNull()
		expect(error.value).toBeNull()
	})

	it('setRange clamps end to start + MAX_GIF_DURATION', () => {
		const { gifRange, setRange } = useGif()
		setRange(0, 20)
		expect(gifRange.value?.end).toBe(MAX_GIF_DURATION)
	})

	it('setRange sets range correctly within limit', () => {
		const { gifRange, setRange } = useGif()
		setRange(5, 12)
		expect(gifRange.value?.start).toBe(5)
		expect(gifRange.value?.end).toBe(12) // within the 10s limit, stored as-is
	})

	it('setRange within 10s is stored as-is', () => {
		const { gifRange, setRange } = useGif()
		setRange(2, 8)
		expect(gifRange.value?.start).toBe(2)
		expect(gifRange.value?.end).toBe(8)
	})

	it('clearRange resets to null', () => {
		const { gifRange, setRange, clearRange } = useGif()
		setRange(1, 5)
		clearRange()
		expect(gifRange.value).toBeNull()
	})

	it('setQuality updates quality', () => {
		const { quality, setQuality } = useGif()
		setQuality('high')
		expect(quality.value).toBe('high')
	})

	it('rangeDuration reflects end - start', () => {
		const { rangeDuration, setRange } = useGif()
		setRange(3, 8)
		expect(rangeDuration.value).toBe(5)
	})

	it('generateGif calls correct endpoint and sets gifUrl', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: true,
			blob: async () => new Blob(['GIF89a'], { type: 'image/gif' }),
		})

		const { setRange, generateGif, gifUrl } = useGif()
		setRange(0, 5)
		await generateGif('session-abc')

		expect(mockFetch).toHaveBeenCalledWith(
			'http://localhost:8080/api/gif/session-abc',
			expect.objectContaining({
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: expect.stringContaining('"quality":"medium"'),
			})
		)
		expect(gifUrl.value).toBe('blob:gif-url')
	})

	it('generateGif sets error on non-ok response', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: false,
			status: 400,
			text: async () => 'Selection exceeds maximum of 10 seconds',
		})

		const { setRange, generateGif, error } = useGif()
		setRange(0, 5)
		await generateGif('session-abc')

		expect(error.value).toBe('Selection exceeds maximum of 10 seconds')
	})

	it('generateGif sets error when no range selected', async () => {
		const { generateGif, error } = useGif()
		await generateGif('session-abc')
		expect(error.value).toBe('No range selected')
		expect(mockFetch).not.toHaveBeenCalled()
	})
})
