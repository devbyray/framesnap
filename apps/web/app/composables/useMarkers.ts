import { ref } from 'vue'
import type { Ref } from 'vue'

export interface Marker {
	id: string
	time: number
}

export interface UseMarkers {
	markers: Ref<Marker[]>
	addMarker: (time: number) => void
	removeMarker: (id: string) => void
	clearMarkers: () => void
}

let markerSeq = 0

export function useMarkers(): UseMarkers {
	const markers = ref<Marker[]>([])

	function addMarker(time: number): void {
		// Prevent duplicate markers within 100ms of each other.
		const exists = markers.value.some((m) => Math.abs(m.time - time) < 0.1)
		if (exists) return
		markers.value = [...markers.value, { id: `m-${++markerSeq}`, time }].sort(
			(a, b) => a.time - b.time
		)
	}

	function removeMarker(id: string): void {
		markers.value = markers.value.filter((m) => m.id !== id)
	}

	function clearMarkers(): void {
		markers.value = []
	}

	return { markers, addMarker, removeMarker, clearMarkers }
}
