import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useTimeline } from '~/composables/useTimeline'

const mockFetch = vi.fn()
vi.stubGlobal('fetch', mockFetch)
vi.stubGlobal('URL', {
	createObjectURL: vi.fn(() => 'blob:mock-url'),
	revokeObjectURL: vi.fn(),
})

describe('useTimeline', () => {
	beforeEach(() => {
		mockFetch.mockReset()
	})

	it('starts at time 0 with no URLs', () => {
		const { currentTime, thumbnailStripUrl, previewFrameUrl } = useTimeline()
		expect(currentTime.value).toBe(0)
		expect(thumbnailStripUrl.value).toBeNull()
		expect(previewFrameUrl.value).toBeNull()
	})

	it('updates currentTime via setCurrentTime', () => {
		const { currentTime, setCurrentTime } = useTimeline()
		setCurrentTime(12.5)
		expect(currentTime.value).toBe(12.5)
	})

	it('loads thumbnail strip and sets URL', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: true,
			blob: async () => new Blob(['img'], { type: 'image/webp' }),
		})

		const { thumbnailStripUrl, loadThumbnailStrip } = useTimeline()
		await loadThumbnailStrip('session-1')

		expect(mockFetch).toHaveBeenCalledWith('http://localhost:8080/api/thumbnails/session-1')
		expect(thumbnailStripUrl.value).toBe('blob:mock-url')
	})

	it('sets previewFrameUrl after loadFramePreview', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: true,
			blob: async () => new Blob(['png'], { type: 'image/png' }),
		})

		const { previewFrameUrl, loadFramePreview } = useTimeline()
		await loadFramePreview('session-1', 5.123)

		expect(mockFetch).toHaveBeenCalledWith(
			expect.stringContaining('/api/frame/session-1?t=5.123')
		)
		expect(previewFrameUrl.value).toBe('blob:mock-url')
	})
})
