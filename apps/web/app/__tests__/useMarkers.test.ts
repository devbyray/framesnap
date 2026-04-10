import { describe, it, expect, beforeEach, vi } from 'vitest'

// Mock useRuntimeConfig and global fetch for composable tests
vi.stubGlobal('useRuntimeConfig', () => ({ public: { apiBase: 'http://localhost:8080' } }))

describe('useMarkers', () => {
	beforeEach(async () => {
		// Reset module-level counter by re-importing (dynamic)
		vi.resetModules()
	})

	it('starts with empty markers', async () => {
		const { useMarkers } = await import('~/composables/useMarkers')
		const { markers } = useMarkers()
		expect(markers.value).toHaveLength(0)
	})

	it('adds a marker at the given time', async () => {
		const { useMarkers } = await import('~/composables/useMarkers')
		const { markers, addMarker } = useMarkers()
		addMarker(5.0)
		expect(markers.value).toHaveLength(1)
		expect(markers.value[0]!.time).toBe(5.0)
	})

	it('does not add duplicate markers within 100ms', async () => {
		const { useMarkers } = await import('~/composables/useMarkers')
		const { markers, addMarker } = useMarkers()
		addMarker(5.0)
		addMarker(5.05)
		expect(markers.value).toHaveLength(1)
	})

	it('allows markers more than 100ms apart', async () => {
		const { useMarkers } = await import('~/composables/useMarkers')
		const { markers, addMarker } = useMarkers()
		addMarker(5.0)
		addMarker(5.2)
		expect(markers.value).toHaveLength(2)
	})

	it('keeps markers sorted by time', async () => {
		const { useMarkers } = await import('~/composables/useMarkers')
		const { markers, addMarker } = useMarkers()
		addMarker(10.0)
		addMarker(3.0)
		addMarker(7.0)
		expect(markers.value.map((m) => m.time)).toEqual([3.0, 7.0, 10.0])
	})

	it('removes a marker by id', async () => {
		const { useMarkers } = await import('~/composables/useMarkers')
		const { markers, addMarker, removeMarker } = useMarkers()
		addMarker(5.0)
		const id = markers.value[0]!.id
		removeMarker(id)
		expect(markers.value).toHaveLength(0)
	})

	it('clears all markers', async () => {
		const { useMarkers } = await import('~/composables/useMarkers')
		const { markers, addMarker, clearMarkers } = useMarkers()
		addMarker(1.0)
		addMarker(2.0)
		clearMarkers()
		expect(markers.value).toHaveLength(0)
	})
})
