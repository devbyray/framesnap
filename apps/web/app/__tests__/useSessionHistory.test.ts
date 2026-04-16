import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useSessionHistory } from '~/composables/useSessionHistory'

vi.mock('#app', () => ({
	useRuntimeConfig: () => ({ public: { apiBase: 'http://localhost:8080' } }),
}))

const mockFetch = vi.fn()
vi.stubGlobal('$fetch', mockFetch)

const mockSessions = [
	{
		sessionId: 'abc-123',
		duration: 120.5,
		width: 1920,
		height: 1080,
		createdAt: 1713260000,
		isPhotoOnly: false,
		thumbnailUrl: '/api/frame/abc-123?t=0',
	},
	{
		sessionId: 'def-456',
		duration: 0,
		width: 0,
		height: 0,
		createdAt: 1713260100,
		isPhotoOnly: true,
		thumbnailUrl: null,
	},
]

describe('useSessionHistory', () => {
	beforeEach(() => {
		vi.clearAllMocks()
	})

	describe('loadSessions', () => {
		it('populates sessions on success', async () => {
			mockFetch.mockResolvedValue(mockSessions)
			const { sessions, loadSessions } = useSessionHistory()

			await loadSessions()

			expect(sessions.value).toHaveLength(2)
			expect(sessions.value[0].sessionId).toBe('abc-123')
			expect(sessions.value[1].isPhotoOnly).toBe(true)
		})

		it('sets loading to true during fetch and false after', async () => {
			let resolvePromise!: (v: unknown) => void
			mockFetch.mockImplementation(
				() =>
					new Promise((resolve) => {
						resolvePromise = resolve
					}),
			)

			const { loading, loadSessions } = useSessionHistory()
			const promise = loadSessions()

			expect(loading.value).toBe(true)
			resolvePromise([])
			await promise
			expect(loading.value).toBe(false)
		})

		it('sets error and leaves sessions empty on failure', async () => {
			mockFetch.mockRejectedValue(new Error('Network error'))
			const { sessions, error, loadSessions } = useSessionHistory()

			await loadSessions()

			expect(sessions.value).toHaveLength(0)
			expect(error.value).toBe('Network error')
		})

		it('resets error to null on successful retry', async () => {
			mockFetch.mockRejectedValueOnce(new Error('fail'))
			mockFetch.mockResolvedValueOnce(mockSessions)

			const { error, loadSessions } = useSessionHistory()
			await loadSessions()
			expect(error.value).toBe('fail')

			await loadSessions()
			expect(error.value).toBeNull()
		})

		it('calls the correct API endpoint', async () => {
			mockFetch.mockResolvedValue([])
			const { loadSessions } = useSessionHistory()

			await loadSessions()

			expect(mockFetch).toHaveBeenCalledWith('http://localhost:8080/api/sessions')
		})
	})
})
