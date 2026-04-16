import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useImageOptions } from '~/composables/useImageOptions'
import type { AppSettings } from '~/composables/useSettings'

// Mock $fetch used by uploadWatermarkPng
vi.stubGlobal('$fetch', vi.fn())

describe('useImageOptions', () => {
	beforeEach(() => {
		vi.clearAllMocks()
	})

	it('initialises with no crop, no maxWidth, no watermark by default', () => {
		const opts = useImageOptions(null)
		expect(opts.cropEnabled.value).toBe(false)
		expect(opts.maxWidth.value).toBeNull()
		expect(opts.watermarkEnabled.value).toBe(false)
	})

	it('seeds watermark from server settings', () => {
		const settings: AppSettings = {
			ollamaUrl: 'http://localhost:11434',
			ollamaModel: 'gemma3:4b',
			ollamaTimeoutSecs: 60,
			watermark: {
				type: 'text',
				text: 'My Brand',
				color: '#ff0000',
				bgColor: '#000000',
				fontSize: 32,
				textOpacity: 85,
				bgOpacity: 40,
				imageOpacity: 100,
				position: 'top-left',
				margin: 10,
				imageSize: 25,
				locked: false,
			},
		}
		const opts = useImageOptions(settings)
		expect(opts.watermarkEnabled.value).toBe(true)
		expect(opts.watermarkText.value).toBe('My Brand')
		expect(opts.watermarkColor.value).toBe('#ff0000')
		expect(opts.watermarkFontSize.value).toBe(32)
		expect(opts.watermarkPosition.value).toBe('top-left')
	})

	it('reflects watermarkLocked from settings', () => {
		const settings: AppSettings = {
			ollamaUrl: 'http://localhost:11434',
			ollamaModel: 'gemma3:4b',
			ollamaTimeoutSecs: 60,
			watermark: {
				type: null,
				text: '',
				color: '#ffffff',
				bgColor: '#000000',
				fontSize: 24,
				textOpacity: 85,
				bgOpacity: 40,
				imageOpacity: 100,
				position: 'bottom-right',
				margin: 10,
				imageSize: 25,
				locked: true,
			},
		}
		const opts = useImageOptions(settings)
		expect(opts.watermarkLocked.value).toBe(true)
	})

	it('toProcessingOptions returns empty object when nothing is set', () => {
		const opts = useImageOptions(null)
		const result = opts.toProcessingOptions()
		expect(result.crop).toBeUndefined()
		expect(result.maxWidth).toBeUndefined()
		expect(result.watermark).toBeUndefined()
	})

	it('toProcessingOptions includes maxWidth when set', () => {
		const opts = useImageOptions(null)
		opts.maxWidth.value = 1280
		const result = opts.toProcessingOptions()
		expect(result.maxWidth).toBe(1280)
	})

	it('toProcessingOptions omits crop when not meaningful', () => {
		const opts = useImageOptions(null)
		opts.cropEnabled.value = true
		opts.crop.value = { x: 0, y: 0, width: 1, height: 1 }
		const result = opts.toProcessingOptions()
		expect(result.crop).toBeUndefined()
	})

	it('toProcessingOptions includes crop when enabled and meaningful', () => {
		const opts = useImageOptions(null)
		opts.cropEnabled.value = true
		opts.crop.value = { x: 0.1, y: 0.1, width: 0.8, height: 0.8 }
		const result = opts.toProcessingOptions()
		expect(result.crop).toEqual({ x: 0.1, y: 0.1, width: 0.8, height: 0.8 })
	})

	it('toProcessingOptions includes text watermark when enabled', () => {
		const opts = useImageOptions(null)
		opts.watermarkEnabled.value = true
		opts.watermarkText.value = 'Hello'
		opts.watermarkColor.value = '#00ff00'
		const result = opts.toProcessingOptions()
		expect(result.watermark?.enabled).toBe(true)
		expect(result.watermark?.type).toBe('text')
		expect(result.watermark?.text).toBe('Hello')
		expect(result.watermark?.color).toBe('#00ff00')
	})

	it('uploadWatermarkPng calls $fetch with FormData', async () => {
		const mockFetch = vi.fn().mockResolvedValue('ok')
		vi.stubGlobal('$fetch', mockFetch)
		const opts = useImageOptions(null)
		const file = new File(['png'], 'wm.png', { type: 'image/png' })
		const ok = await opts.uploadWatermarkPng('sess-123', file)
		expect(ok).toBe(true)
		expect(mockFetch).toHaveBeenCalledWith('/api/session/sess-123/watermark', expect.objectContaining({ method: 'POST' }))
	})

	it('uploadWatermarkPng sets error on failure', async () => {
		vi.stubGlobal('$fetch', vi.fn().mockRejectedValue(new Error('500')))
		const opts = useImageOptions(null)
		const file = new File(['png'], 'wm.png', { type: 'image/png' })
		const ok = await opts.uploadWatermarkPng('sess-123', file)
		expect(ok).toBe(false)
		expect(opts.watermarkUploadError.value).toBe('500')
	})
})
