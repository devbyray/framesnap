import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useGif, MAX_GIF_DURATION, GIF_QUALITY_PRESETS } from '~/composables/useGif'
import type { ProcessingOptions } from '~/composables/useImageOptions'

const mockFetch = vi.fn()
vi.stubGlobal('fetch', mockFetch)
vi.stubGlobal('URL', {
	createObjectURL: vi.fn(() => 'blob:gif-url'),
	revokeObjectURL: vi.fn(),
})

describe('useGif — processing options forwarding', () => {
	beforeEach(() => {
		mockFetch.mockReset()
	})

	it('sends processing options in request body', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: true,
			blob: async () => new Blob(['GIF89a'], { type: 'image/gif' }),
		})

		const { setRange, generateGif } = useGif()
		setRange(0, 5)

		const opts: ProcessingOptions = {
			maxWidth: 1280,
			watermark: {
				enabled: true,
				type: 'text',
				text: '© Test',
				color: '#ffffff',
				fontSize: 24,
				position: 'bottom-right',
			},
		}
		await generateGif('sess-1', opts)

		const body = JSON.parse(
			(mockFetch.mock.calls[0][1] as RequestInit).body as string
		)
		expect(body.processing.maxWidth).toBe(1280)
		expect(body.processing.watermark.text).toBe('© Test')
		expect(body.processing.watermark.enabled).toBe(true)
	})

	it('sends empty processing object when no options given', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: true,
			blob: async () => new Blob(['GIF89a'], { type: 'image/gif' }),
		})

		const { setRange, generateGif } = useGif()
		setRange(1, 6)
		await generateGif('sess-2')

		const body = JSON.parse(
			(mockFetch.mock.calls[0][1] as RequestInit).body as string
		)
		expect(body.processing).toEqual({})
	})
})

describe('GIF_QUALITY_PRESETS', () => {
	it('has 3 presets', () => {
		expect(GIF_QUALITY_PRESETS).toHaveLength(3)
	})

	it('small preset has smallest width', () => {
		const small = GIF_QUALITY_PRESETS.find((p) => p.id === 'small')
		const high  = GIF_QUALITY_PRESETS.find((p) => p.id === 'high')
		expect(small!.width).toBeLessThan(high!.width)
	})

	it('max duration limit is 10', () => {
		expect(MAX_GIF_DURATION).toBe(10)
	})
})
