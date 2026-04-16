import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useGifSlots } from '~/composables/useGifSlots'
import { MAX_GIF_DURATION } from '~/composables/useGif'

// Mock Nuxt's useRuntimeConfig
vi.mock('#app', () => ({
	useRuntimeConfig: () => ({ public: { apiBase: 'http://localhost:3001' } }),
}))

// Mock $fetch for persistence tests
const mockFetch = vi.fn().mockResolvedValue([])
vi.stubGlobal('$fetch', mockFetch)

describe('useGifSlots', () => {
	beforeEach(() => {
		vi.clearAllMocks()
		mockFetch.mockResolvedValue([])
	})

	describe('addSlot', () => {
		it('adds a slot with the given start/end', () => {
			const { slots, addSlot } = useGifSlots()
			addSlot(5, 10)
			expect(slots.value).toHaveLength(1)
			expect(slots.value[0].start).toBe(5)
			expect(slots.value[0].end).toBe(10)
		})

		it('clamps end to start + MAX_GIF_DURATION', () => {
			const { slots, addSlot } = useGifSlots()
			addSlot(0, 999)
			expect(slots.value[0].end).toBe(MAX_GIF_DURATION)
		})

		it('sets the new slot as active', () => {
			const { activeSlotId, addSlot } = useGifSlots()
			const slot = addSlot(1, 5)
			expect(activeSlotId.value).toBe(slot.id)
		})

		it('can add multiple slots', () => {
			const { slots, addSlot } = useGifSlots()
			addSlot(0, 5)
			addSlot(10, 15)
			expect(slots.value).toHaveLength(2)
		})

		it('initialises gifUrl and error as null', () => {
			const { slots, addSlot } = useGifSlots()
			addSlot(0, 5)
			expect(slots.value[0].gifUrl).toBeNull()
			expect(slots.value[0].error).toBeNull()
			expect(slots.value[0].isGenerating).toBe(false)
		})
	})

	describe('removeSlot', () => {
		it('removes the slot by id', () => {
			const { slots, addSlot, removeSlot } = useGifSlots()
			const slot = addSlot(0, 5)
			removeSlot(slot.id)
			expect(slots.value).toHaveLength(0)
		})

		it('updates activeSlotId to the last remaining slot when active is removed', () => {
			const { activeSlotId, addSlot, removeSlot } = useGifSlots()
			const a = addSlot(0, 5)
			const b = addSlot(10, 15)
			removeSlot(b.id)
			expect(activeSlotId.value).toBe(a.id)
		})

		it('sets activeSlotId to null when all slots removed', () => {
			const { activeSlotId, addSlot, removeSlot } = useGifSlots()
			const slot = addSlot(0, 5)
			removeSlot(slot.id)
			expect(activeSlotId.value).toBeNull()
		})

		it('calls DELETE endpoint when sessionId is provided', () => {
			const { addSlot, removeSlot } = useGifSlots()
			const slot = addSlot(0, 5)
			removeSlot(slot.id, 'session-abc')
			expect(mockFetch).toHaveBeenCalledWith(
				`/api/session/session-abc/gif-slots/${slot.id}`,
				{ method: 'DELETE' },
			)
		})
	})

	describe('updateSlot', () => {
		it('updates start and end for the matching id', () => {
			const { slots, addSlot, updateSlot } = useGifSlots()
			const slot = addSlot(0, 5)
			updateSlot(slot.id, 2, 8)
			expect(slots.value[0].start).toBe(2)
			expect(slots.value[0].end).toBe(8)
		})

		it('clamps end to start + MAX_GIF_DURATION', () => {
			const { slots, addSlot, updateSlot } = useGifSlots()
			const slot = addSlot(0, 5)
			updateSlot(slot.id, 3, 999)
			expect(slots.value[0].end).toBe(3 + MAX_GIF_DURATION)
		})

		it('resets gifUrl and error after update', () => {
			const { slots, addSlot, updateSlot } = useGifSlots()
			const slot = addSlot(0, 5)
			// Manually set a gifUrl to simulate a generated GIF
			slots.value = slots.value.map((s) =>
				s.id === slot.id ? { ...s, gifUrl: 'blob:fake', error: 'old error' } : s,
			)
			updateSlot(slot.id, 1, 4)
			expect(slots.value[0].gifUrl).toBeNull()
			expect(slots.value[0].error).toBeNull()
		})
	})

	describe('anyGenerating', () => {
		it('is false when no slots are generating', () => {
			const { anyGenerating, addSlot } = useGifSlots()
			addSlot(0, 5)
			expect(anyGenerating.value).toBe(false)
		})

		it('is true when at least one slot is generating', () => {
			const { slots, anyGenerating, addSlot } = useGifSlots()
			const slot = addSlot(0, 5)
			slots.value = slots.value.map((s) =>
				s.id === slot.id ? { ...s, isGenerating: true } : s,
			)
			expect(anyGenerating.value).toBe(true)
		})
	})

	describe('setQuality', () => {
		it('updates the shared quality ref', () => {
			const { quality, setQuality } = useGifSlots()
			expect(quality.value).toBe('medium')
			setQuality('high')
			expect(quality.value).toBe('high')
		})
	})

	describe('loadSlots', () => {
		it('populates slots from backend response', async () => {
			mockFetch.mockResolvedValueOnce([
				{ id: 'slot-1', start: 1, end: 4, quality: 'high' },
				{ id: 'slot-2', start: 10, end: 15, quality: 'high' },
			])
			const { slots, loadSlots } = useGifSlots()
			await loadSlots('session-xyz')
			expect(slots.value).toHaveLength(2)
			expect(slots.value[0].id).toBe('slot-1')
			expect(slots.value[1].start).toBe(10)
		})

		it('does not throw when backend returns empty array', async () => {
			mockFetch.mockResolvedValueOnce([])
			const { slots, loadSlots } = useGifSlots()
			await expect(loadSlots('session-xyz')).resolves.toBeUndefined()
			expect(slots.value).toHaveLength(0)
		})

		it('restores quality from first slot', async () => {
			mockFetch.mockResolvedValueOnce([
				{ id: 'slot-1', start: 0, end: 3, quality: 'low' },
			])
			const { quality, loadSlots } = useGifSlots()
			await loadSlots('session-xyz')
			expect(quality.value).toBe('low')
		})

		it('does not throw on fetch error', async () => {
			mockFetch.mockRejectedValueOnce(new Error('Network error'))
			const { loadSlots } = useGifSlots()
			await expect(loadSlots('session-xyz')).resolves.toBeUndefined()
		})
	})

	describe('saveSlots', () => {
		it('calls PUT endpoint with serialised slots', async () => {
			const { addSlot, saveSlots } = useGifSlots()
			addSlot(2, 6)
			await saveSlots('session-abc')
			expect(mockFetch).toHaveBeenCalledWith(
				'/api/session/session-abc/gif-slots',
				expect.objectContaining({ method: 'PUT' }),
			)
		})

		it('does not call endpoint when slots are empty', async () => {
			const { saveSlots } = useGifSlots()
			await saveSlots('session-abc')
			// Only calls if there are slots
			expect(mockFetch).not.toHaveBeenCalledWith(
				expect.stringContaining('/gif-slots'),
				expect.objectContaining({ method: 'PUT' }),
			)
		})

		it('does not throw on fetch error', async () => {
			mockFetch.mockRejectedValueOnce(new Error('Network error'))
			const { addSlot, saveSlots } = useGifSlots()
			addSlot(0, 5)
			await expect(saveSlots('session-abc')).resolves.toBeUndefined()
		})
	})
})
