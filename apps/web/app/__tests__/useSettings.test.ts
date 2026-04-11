import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useSettings } from '~/composables/useSettings'

vi.stubGlobal('$fetch', vi.fn())

describe('useSettings', () => {
	beforeEach(() => {
		vi.clearAllMocks()
		// Reset module-level singleton between tests by reimporting
	})

	it('fetches settings and caches them', async () => {
		const mockResponse = {
			watermarkLocked: false,
			defaultWatermark: null,
		}
		vi.stubGlobal('$fetch', vi.fn().mockResolvedValue(mockResponse))

		const { fetchSettings, settings } = useSettings()
		await fetchSettings()
		expect(settings.value).toEqual(mockResponse)
	})

	it('sets error on fetch failure', async () => {
		vi.stubGlobal('$fetch', vi.fn().mockRejectedValue(new Error('network')))
		const { fetchSettings, error } = useSettings()
		const result = await fetchSettings()
		expect(result).toBeNull()
		expect(error.value).toBe('network')
	})
})
