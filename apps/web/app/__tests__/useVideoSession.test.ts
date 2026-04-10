import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useVideoSession } from '~/composables/useVideoSession'

const mockFetch = vi.fn()
vi.stubGlobal('fetch', mockFetch)

describe('useVideoSession', () => {
	beforeEach(() => {
		mockFetch.mockReset()
	})

	it('starts with null session and not uploading', () => {
		const { session, isUploading } = useVideoSession()
		expect(session.value).toBeNull()
		expect(isUploading.value).toBe(false)
	})

	it('sets session on successful upload', async () => {
		const meta = { sessionId: 'abc-123', duration: 60, width: 1920, height: 1080 }
		mockFetch.mockResolvedValueOnce({
			ok: true,
			json: async () => meta,
		})

		const { session, upload } = useVideoSession()
		await upload(new File(['data'], 'video.mp4', { type: 'video/mp4' }))

		expect(session.value).toEqual(meta)
	})

	it('sets uploadError on failed upload without throwing', async () => {
		mockFetch.mockResolvedValueOnce({
			ok: false,
			status: 422,
			text: async () => 'Unsupported format',
		})

		const { uploadError, session, upload } = useVideoSession()
		await upload(new File(['data'], 'video.mp4'))

		expect(uploadError.value).toBe('Unsupported format')
		expect(session.value).toBeNull()
	})

	it('resets session and calls DELETE', async () => {
		const meta = { sessionId: 'abc-123', duration: 60, width: 1920, height: 1080 }
		mockFetch.mockResolvedValueOnce({ ok: true, json: async () => meta })
		mockFetch.mockResolvedValueOnce({ ok: true }) // DELETE response

		const { session, upload, reset } = useVideoSession()
		await upload(new File(['data'], 'video.mp4'))
		await reset()

		expect(session.value).toBeNull()
		expect(mockFetch).toHaveBeenCalledWith(
			expect.stringContaining('/api/session/abc-123'),
			expect.objectContaining({ method: 'DELETE' })
		)
	})
})
