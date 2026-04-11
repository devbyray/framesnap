import { ref, computed } from 'vue'
import type { Ref } from 'vue'
import type { ProcessingOptions } from './useImageOptions'

export type GifQuality = 'small' | 'medium' | 'high'

export interface GifRange {
	start: number
	end: number
}

export interface GifQualityPreset {
	id: GifQuality
	label: string
	width: number
	fps: number
	description: string
}

export const GIF_QUALITY_PRESETS: GifQualityPreset[] = [
	{ id: 'small',  label: 'Small',  width: 320, fps: 10, description: '320px · 10fps' },
	{ id: 'medium', label: 'Medium', width: 640, fps: 15, description: '640px · 15fps' },
	{ id: 'high',   label: 'High',   width: 960, fps: 20, description: '960px · 20fps' },
]

export const MAX_GIF_DURATION = 10

export interface UseGif {
	gifRange: Ref<GifRange | null>
	quality: Ref<GifQuality>
	isGenerating: Ref<boolean>
	gifUrl: Ref<string | null>
	error: Ref<string | null>
	rangeDuration: Ref<number>
	setRange: (start: number, end: number) => void
	clearRange: () => void
	setQuality: (q: GifQuality) => void
	generateGif: (sessionId: string, processing?: ProcessingOptions) => Promise<void>
	clearGif: () => void
}

export function useGif(): UseGif {
	const config = useRuntimeConfig()

	const gifRange = ref<GifRange | null>(null)
	const quality = ref<GifQuality>('medium')
	const isGenerating = ref(false)
	const gifUrl = ref<string | null>(null)
	const error = ref<string | null>(null)

	const rangeDuration = computed(() => {
		if (!gifRange.value) return 0
		return gifRange.value.end - gifRange.value.start
	})

	function setRange(start: number, end: number): void {
		const clampedEnd = Math.min(end, start + MAX_GIF_DURATION)
		gifRange.value = { start, end: clampedEnd }
		clearGif()
	}

	function clearRange(): void {
		gifRange.value = null
		clearGif()
	}

	function setQuality(q: GifQuality): void {
		quality.value = q
		clearGif()
	}

	function clearGif(): void {
		if (gifUrl.value) {
			URL.revokeObjectURL(gifUrl.value)
			gifUrl.value = null
		}
		error.value = null
	}

	async function generateGif(sessionId: string, processing: ProcessingOptions = {}): Promise<void> {
		if (!gifRange.value) {
			error.value = 'No range selected'
			return
		}
		isGenerating.value = true
		error.value = null
		try {
			const resp = await fetch(`${config.public.apiBase}/api/gif/${sessionId}`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					start: gifRange.value.start,
					end: gifRange.value.end,
					quality: quality.value,
					processing,
				}),
			})
			if (!resp.ok) {
				const msg = await resp.text()
				throw new Error(msg || `Server error ${resp.status}`)
			}
			const blob = await resp.blob()
			if (gifUrl.value) URL.revokeObjectURL(gifUrl.value)
			gifUrl.value = URL.createObjectURL(blob)
		} catch (e) {
			error.value = e instanceof Error ? e.message : 'GIF generation failed'
		} finally {
			isGenerating.value = false
		}
	}

	return {
		gifRange,
		quality,
		isGenerating,
		gifUrl,
		error,
		rangeDuration,
		setRange,
		clearRange,
		setQuality,
		generateGif,
		clearGif,
	}
}
