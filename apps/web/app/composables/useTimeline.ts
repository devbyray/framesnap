import { ref, computed } from 'vue'
import type { Ref } from 'vue'

export interface UseTimeline {
	currentTime: Ref<number>
	thumbnailStripUrl: Ref<string | null>
	isFetchingStrip: Ref<boolean>
	previewFrameUrl: Ref<string | null>
	isFetchingFrame: Ref<boolean>
	setCurrentTime: (t: number) => void
	loadThumbnailStrip: (sessionId: string) => Promise<void>
	loadFramePreview: (sessionId: string, t: number) => Promise<void>
}

export function useTimeline(): UseTimeline {
	const config = useRuntimeConfig()

	const currentTime = ref(0)
	const thumbnailStripUrl = ref<string | null>(null)
	const isFetchingStrip = ref(false)
	const previewFrameUrl = ref<string | null>(null)
	const isFetchingFrame = ref(false)

	function setCurrentTime(t: number): void {
		currentTime.value = t
	}

	async function loadThumbnailStrip(sessionId: string): Promise<void> {
		isFetchingStrip.value = true
		try {
			const resp = await fetch(`${config.public.apiBase}/api/thumbnails/${sessionId}`)
			if (!resp.ok) throw new Error(`Thumbnail fetch failed: ${resp.status}`)
			const blob = await resp.blob()
			thumbnailStripUrl.value = URL.createObjectURL(blob)
		} finally {
			isFetchingStrip.value = false
		}
	}

	async function loadFramePreview(sessionId: string, t: number): Promise<void> {
		isFetchingFrame.value = true
		try {
			const resp = await fetch(
				`${config.public.apiBase}/api/frame/${sessionId}?t=${t.toFixed(6)}`
			)
			if (!resp.ok) throw new Error(`Frame fetch failed: ${resp.status}`)
			const blob = await resp.blob()
			// Revoke previous object URL to avoid memory leaks.
			if (previewFrameUrl.value) URL.revokeObjectURL(previewFrameUrl.value)
			previewFrameUrl.value = URL.createObjectURL(blob)
		} finally {
			isFetchingFrame.value = false
		}
	}

	return {
		currentTime,
		thumbnailStripUrl,
		isFetchingStrip,
		previewFrameUrl,
		isFetchingFrame,
		setCurrentTime,
		loadThumbnailStrip,
		loadFramePreview,
	}
}
