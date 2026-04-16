import { ref, computed } from 'vue'
import type { Ref } from 'vue'
import type { ProcessingOptions } from './useImageOptions'
import { MAX_GIF_DURATION } from './useGif'
import type { GifQuality } from './useGif'

export interface GifSlot {
	id: string
	start: number
	end: number
	gifUrl: string | null
	gifData: Uint8Array | null
	isGenerating: boolean
	error: string | null
}

export interface UseGifSlots {
	slots: Ref<GifSlot[]>
	quality: Ref<GifQuality>
	activeSlotId: Ref<string | null>
	anyGenerating: Ref<boolean>
	addSlot: (start: number, end: number) => GifSlot
	removeSlot: (id: string, sessionId?: string) => void
	updateSlot: (id: string, start: number, end: number, sessionId?: string) => void
	setQuality: (q: GifQuality) => void
	generateSlot: (id: string, sessionId: string, processing?: ProcessingOptions) => Promise<void>
	generateAll: (sessionId: string, processing?: ProcessingOptions) => Promise<void>
	clearAllGifs: () => void
	loadSlots: (sessionId: string) => Promise<void>
	saveSlots: (sessionId: string) => Promise<void>
}

export function useGifSlots(): UseGifSlots {
	const config = useRuntimeConfig()

	const slots = ref<GifSlot[]>([])
	const quality = ref<GifQuality>('medium')
	const activeSlotId = ref<string | null>(null)

	const anyGenerating = computed(() => slots.value.some((s) => s.isGenerating))

	/** Persist current slots to the backend DB (non-fatal on error). */
	async function saveSlots(sessionId: string): Promise<void> {
		if (!sessionId || slots.value.length === 0) return
		try {
			await $fetch(`/api/session/${sessionId}/gif-slots`, {
				method: 'PUT',
				body: {
					slots: slots.value.map(({ id, start, end }) => ({
						id,
						start,
						end,
						quality: quality.value,
					})),
				},
			})
		} catch {
			// Non-fatal
		}
	}

	/** Load slots from the backend DB (non-fatal on error). */
	async function loadSlots(sessionId: string): Promise<void> {
		if (!sessionId) return
		try {
			const rows = await $fetch<Array<{ id: string; start: number; end: number; quality: string }>>(
				`/api/session/${sessionId}/gif-slots`,
			)
			if (rows.length === 0) return
			slots.value = rows.map((r) => ({
				id: r.id,
				start: r.start,
				end: r.end,
				gifUrl: null,
				gifData: null,
				isGenerating: false,
				error: null,
			}))
			if (rows[0]) quality.value = rows[0].quality as GifQuality
			activeSlotId.value = slots.value.at(-1)?.id ?? null
		} catch {
			// Non-fatal
		}
	}

	function addSlot(start: number, end: number): GifSlot {
		const clampedEnd = Math.min(end, start + MAX_GIF_DURATION)
		const slot: GifSlot = {
			id: crypto.randomUUID(),
			start,
			end: clampedEnd,
			gifUrl: null,
			gifData: null,
			isGenerating: false,
			error: null,
		}
		slots.value = [...slots.value, slot]
		activeSlotId.value = slot.id
		return slot
	}

	function removeSlot(id: string, sessionId?: string): void {
		const slot = slots.value.find((s) => s.id === id)
		if (slot?.gifUrl) URL.revokeObjectURL(slot.gifUrl)
		slots.value = slots.value.filter((s) => s.id !== id)
		if (activeSlotId.value === id) {
			activeSlotId.value = slots.value.at(-1)?.id ?? null
		}
		if (sessionId) {
			$fetch(`/api/session/${sessionId}/gif-slots/${id}`, { method: 'DELETE' }).catch(() => {})
		}
	}

	function updateSlot(id: string, start: number, end: number, sessionId?: string): void {
		const clampedEnd = Math.min(end, start + MAX_GIF_DURATION)
		slots.value = slots.value.map((s) =>
			s.id === id ? { ...s, start, end: clampedEnd, gifUrl: null, gifData: null, error: null } : s,
		)
		if (sessionId) saveSlots(sessionId)
	}

	function setQuality(q: GifQuality): void {
		quality.value = q
	}

	async function generateSlot(
		id: string,
		sessionId: string,
		processing: ProcessingOptions = {},
	): Promise<void> {
		const slot = slots.value.find((s) => s.id === id)
		if (!slot) return

		if (slot.gifUrl) URL.revokeObjectURL(slot.gifUrl)

		slots.value = slots.value.map((s) =>
			s.id === id ? { ...s, isGenerating: true, error: null, gifUrl: null, gifData: null } : s,
		)

		try {
			const resp = await fetch(`${config.public.apiBase}/api/gif/${sessionId}`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					start: slot.start,
					end: slot.end,
					quality: quality.value,
					processing,
				}),
			})
			if (!resp.ok) {
				const msg = await resp.text()
				throw new Error(msg || `Server error ${resp.status}`)
			}
			const blob = await resp.blob()
			const gifData = new Uint8Array(await blob.arrayBuffer())
			const gifUrl = URL.createObjectURL(blob)
			slots.value = slots.value.map((s) =>
				s.id === id ? { ...s, isGenerating: false, gifUrl, gifData } : s,
			)
		} catch (e) {
			slots.value = slots.value.map((s) =>
				s.id === id
					? { ...s, isGenerating: false, error: e instanceof Error ? e.message : 'GIF generation failed' }
					: s,
			)
		}
	}

	async function generateAll(sessionId: string, processing: ProcessingOptions = {}): Promise<void> {
		for (const slot of slots.value) {
			await generateSlot(slot.id, sessionId, processing)
		}
	}

	function clearAllGifs(): void {
		for (const s of slots.value) {
			if (s.gifUrl) URL.revokeObjectURL(s.gifUrl)
		}
		slots.value = slots.value.map((s) => ({ ...s, gifUrl: null, gifData: null, error: null }))
	}

	return {
		slots,
		quality,
		activeSlotId,
		anyGenerating,
		addSlot,
		removeSlot,
		updateSlot,
		setQuality,
		generateSlot,
		generateAll,
		clearAllGifs,
		loadSlots,
		saveSlots,
	}
}
