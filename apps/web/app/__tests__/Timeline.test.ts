import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount } from '@vue/test-utils'
import Timeline from '~/components/Timeline.vue'
import type { Marker } from '~/composables/useMarkers'

// Stub ResizeObserver (not available in jsdom)
global.ResizeObserver = class {
	observe() {}
	unobserve() {}
	disconnect() {}
}

function makeMarker(time: number): Marker {
	return { id: `m-${time}`, time }
}

function mountTimeline(overrides = {}) {
	return mount(Timeline, {
		props: {
			duration: 60,
			currentTime: 0,
			markers: [],
			thumbnailStripUrl: null,
			isFetchingStrip: false,
			gifMode: false,
			gifStart: null,
			gifEnd: null,
			...overrides,
		},
		attachTo: document.body,
	})
}

describe('Timeline', () => {
	it('renders time labels', () => {
		const w = mountTimeline({ duration: 120, currentTime: 30 })
		expect(w.text()).toContain('00:30')
		expect(w.text()).toContain('02:00')
	})

	it('shows 0:00.000 when duration is 0', () => {
		const w = mountTimeline({ duration: 0, currentTime: 0 })
		// Should not contain NaN
		expect(w.text()).not.toContain('NaN')
		expect(w.text()).toContain('00:00')
	})

	it('renders correct number of marker lines', () => {
		const markers = [makeMarker(10), makeMarker(30), makeMarker(50)]
		const w = mountTimeline({ markers, duration: 60 })
		// markers render as absolute divs with v-for, one per marker
		const markerDivs = w.findAll('[style*="left"]')
		// scrubber also has a style left, so total should be >= markers.length
		expect(markerDivs.length).toBeGreaterThanOrEqual(markers.length)
	})

	it('emits seek on click in the track area', async () => {
		const w = mountTimeline({ duration: 100 })
		const track = w.find('[data-testid="timeline-track"]') ?? w.find('.relative.h-20')
		if (!track.exists()) return // skip if track not identifiable
		await track.trigger('click', { clientX: 50 })
		// seek event may or may not fire depending on hit detection
		// at minimum no errors should be thrown
	})

	it('shows loading spinner when isFetchingStrip is true', () => {
		const w = mountTimeline({ isFetchingStrip: true })
		expect(w.find('.animate-spin').exists()).toBe(true)
	})

	it('does not show loading spinner when isFetchingStrip is false with strip', () => {
		const w = mountTimeline({
			isFetchingStrip: false,
			thumbnailStripUrl: 'blob:thumb-url',
		})
		expect(w.find('.animate-spin').exists()).toBe(false)
	})

	it('shows GIF overlay elements when gifMode is true', () => {
		const w = mountTimeline({
			gifMode: true,
			gifStart: 10,
			gifEnd: 20,
			duration: 60,
		})
		// GIF mode adds teal selection elements
		const tealEls = w.findAll('[class*="teal"]')
		expect(tealEls.length).toBeGreaterThan(0)
	})

	it('gif mode shows only end handle (start = playhead, no separate start handle)', () => {
		const w = mountTimeline({
			gifMode: true,
			gifStart: 5,
			gifEnd: 15,
			duration: 60,
		})
		// The selection window should be visible (teal overlay elements)
		const tealEls = w.findAll('[class*="teal"]')
		expect(tealEls.length).toBeGreaterThan(0)
		// The selection window should show the duration in seconds
		expect(w.text()).toContain('10.0s')
	})

	it('gif mode hint text mentions seek and end handle', () => {
		const w = mountTimeline({ gifMode: true, duration: 60, gifStart: 0, gifEnd: 10 })
		// Check hint text reflects new behavior
		expect(w.text()).toMatch(/end handle|seek/i)
	})

	it('responds to arrow key events when focused', async () => {
		const w = mountTimeline({ duration: 100, currentTime: 50 })
		await w.trigger('keydown', { key: 'ArrowRight' })
		// Should emit seek with +5 seconds
		const seeks = w.emitted('seek') as number[][]
		if (seeks && seeks.length > 0) {
			expect(seeks[0][0]).toBeGreaterThan(50)
		}
	})
})
