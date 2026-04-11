import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useExport } from '~/composables/useExport'
import type { ProcessingOptions } from '~/composables/useImageOptions'

const mockFetch = vi.fn()
vi.stubGlobal('fetch', mockFetch)
vi.stubGlobal('URL', {
	createObjectURL: vi.fn(() => 'blob:zip-url'),
	revokeObjectURL: vi.fn(),
})
vi.stubGlobal('document', {
	createElement: vi.fn(() => ({
		href: '',
		download: '',
		click: vi.fn(),
		style: {},
	})),
	body: { appendChild: vi.fn(), removeChild: vi.fn() },
})

describe('useExport — processing options forwarding', () => {
	beforeEach(() => {
		mockFetch.mockReset()
	})

	it('sends processing options when provided', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: true,
			blob: async () => new Blob(['PK..'], { type: 'application/zip' }),
		})

		const { exportFrames } = useExport()
		const opts: ProcessingOptions = {
			crop: { x: 0.1, y: 0.1, width: 0.8, height: 0.8 },
			maxWidth: 1920,
		}
		await exportFrames('sess-1', [1.0, 5.0, 10.0], opts)

		const body = JSON.parse(
			(mockFetch.mock.calls[0][1] as RequestInit).body as string
		)
		expect(body.processing.crop.width).toBe(0.8)
		expect(body.processing.maxWidth).toBe(1920)
		expect(body.timestamps).toEqual([1.0, 5.0, 10.0])
	})

	it('sends empty processing object when no options provided', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: true,
			blob: async () => new Blob(['PK..'], { type: 'application/zip' }),
		})

		const { exportFrames } = useExport()
		await exportFrames('sess-2', [2.0])

		const body = JSON.parse(
			(mockFetch.mock.calls[0][1] as RequestInit).body as string
		)
		expect(body.processing).toEqual({})
	})

	it('sets error on server failure', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: false,
			status: 500,
			text: async () => 'Internal Server Error',
		})

		const { exportFrames, exportError } = useExport()
		await exportFrames('sess-3', [1.0])
		expect(exportError.value).toBeTruthy()
	})

	it('sets isExporting to false after completion', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: true,
			blob: async () => new Blob(['PK..'], { type: 'application/zip' }),
		})

		const { exportFrames, isExporting } = useExport()
		await exportFrames('sess-4', [1.0])
		expect(isExporting.value).toBe(false)
	})
})
