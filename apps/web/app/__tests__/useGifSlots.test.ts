import { describe, it, expect, vi, beforeEach } from 'vitest'
import { useGifSlots } from '~/composables/useGifSlots'
import { MAX_GIF_DURATION } from '~/composables/useGif'

// Mock Nuxt's useRuntimeConfig
vi.mock('#app', () => ({
	useRuntimeConfig: () => ({ public: { apiBase: 'http://localhost:3001' } }),
}))

describe('useGifSlots', () => {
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
})
