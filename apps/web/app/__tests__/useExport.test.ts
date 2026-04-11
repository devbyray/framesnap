import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useExport } from '~/composables/useExport'

const mockFetch = vi.fn()
vi.stubGlobal('fetch', mockFetch)

// Stub browser APIs not available in happy-dom
vi.stubGlobal('URL', {
	createObjectURL: vi.fn(() => 'blob:mock'),
	revokeObjectURL: vi.fn(),
})

describe('useExport', () => {
	beforeEach(() => {
		mockFetch.mockReset()
	})

	it('starts not exporting', () => {
		const { isExporting, exportError } = useExport()
		expect(isExporting.value).toBe(false)
		expect(exportError.value).toBeNull()
	})

	it('sets exportError when no timestamps provided', async () => {
		const { exportError, exportFrames } = useExport()
		await exportFrames('session-1', [])
		expect(exportError.value).toBe('No markers to export')
	})

	it('calls POST /api/export with timestamps', async () => {
		const mockBlob = new Blob(['zip-data'], { type: 'application/zip' })
		mockFetch.mockResolvedValueOnce({ ok: true, blob: async () => mockBlob })

		// Stub document.createElement for download link
		const mockClick = vi.fn()
		vi.spyOn(document, 'createElement').mockReturnValueOnce({
			href: '',
			download: '',
			click: mockClick,
		} as unknown as HTMLAnchorElement)

		const { exportFrames, isExporting } = useExport()
		await exportFrames('session-1', [1.0, 5.5, 10.0])

		expect(mockFetch).toHaveBeenCalledWith(
			'http://localhost:8080/api/export/session-1',
			expect.objectContaining({
				method: 'POST',
				body: JSON.stringify({ timestamps: [1.0, 5.5, 10.0], processing: {} }),
			})
		)
		expect(isExporting.value).toBe(false)
	})

	it('sets exportError on failed export without throwing', async () => {
		mockFetch.mockResolvedValueOnce({ ok: false, status: 500, text: async () => 'Server error' })

		const { exportError, exportFrames } = useExport()
		await exportFrames('session-1', [1.0])
		expect(exportError.value).toBe('Server error')
	})
})
