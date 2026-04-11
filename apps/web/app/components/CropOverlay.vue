<script setup lang="ts">
import { ref, watch } from 'vue'
import type { CropRect } from '~/composables/useImageOptions'

const props = defineProps<{
	modelValue: CropRect
	/** Natural video width (px) — used for display only */
	videoWidth: number
	/** Natural video height (px) */
	videoHeight: number
}>()

const emit = defineEmits<{
	'update:modelValue': [CropRect]
}>()

const containerRef = ref<HTMLElement | null>(null)

/** Internal mutable copy of the crop rect (0–1 normalised). */
const rect = ref<CropRect>({ ...props.modelValue })
watch(() => props.modelValue, (v) => { rect.value = { ...v } }, { deep: true })

// ── Dragging state ────────────────────────────────────────────────────────────
type HandleId = 'tl' | 'tc' | 'tr' | 'ml' | 'mr' | 'bl' | 'bc' | 'br' | 'move' | null

const activeHandle = ref<HandleId>(null)
const startPointer = ref({ x: 0, y: 0 })
const startRect = ref<CropRect>({ ...props.modelValue })

function containerRect() {
	return containerRef.value?.getBoundingClientRect() ?? { left: 0, top: 0, width: 1, height: 1 }
}

function onPointerDown(e: PointerEvent, handle: HandleId) {
	e.preventDefault()
	activeHandle.value = handle
	startPointer.value = { x: e.clientX, y: e.clientY }
	startRect.value = { ...rect.value }
	;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
}

function onPointerMove(e: PointerEvent) {
	if (!activeHandle.value) return
	const bounds = containerRect()
	const dx = (e.clientX - startPointer.value.x) / bounds.width
	const dy = (e.clientY - startPointer.value.y) / bounds.height
	const s = startRect.value
	let { x, y, width, height } = s

	const MIN = 0.05

	if (activeHandle.value === 'move') {
		x = clamp(s.x + dx, 0, 1 - s.width)
		y = clamp(s.y + dy, 0, 1 - s.height)
	} else {
		// Horizontal
		if (activeHandle.value.endsWith('l')) {
			const nx = clamp(s.x + dx, 0, s.x + s.width - MIN)
			width = s.width - (nx - s.x)
			x = nx
		} else if (activeHandle.value.endsWith('r')) {
			width = clamp(s.width + dx, MIN, 1 - s.x)
		}
		// Vertical
		if (activeHandle.value.startsWith('t')) {
			const ny = clamp(s.y + dy, 0, s.y + s.height - MIN)
			height = s.height - (ny - s.y)
			y = ny
		} else if (activeHandle.value.startsWith('b')) {
			height = clamp(s.height + dy, MIN, 1 - s.y)
		}
		// Midpoints (tc/bc/ml/mr) only affect one axis — already handled above.
	}

	rect.value = { x, y, width, height }
	emit('update:modelValue', { ...rect.value })
}

function onPointerUp() {
	activeHandle.value = null
}

function clamp(v: number, min: number, max: number) {
	return Math.max(min, Math.min(max, v))
}

/** CSS styles for the selection overlay */
function overlayStyle() {
	const r = rect.value
	return {
		left: `${r.x * 100}%`,
		top: `${r.y * 100}%`,
		width: `${r.width * 100}%`,
		height: `${r.height * 100}%`,
	}
}
</script>

<template>
	<div
		ref="containerRef"
		class="absolute inset-0 overflow-hidden"
		@pointermove="onPointerMove"
		@pointerup="onPointerUp"
		@pointerleave="onPointerUp"
	>
		<!-- Dark mask -->
		<div class="absolute inset-0 bg-black/50 pointer-events-none" />

		<!-- Selection rect -->
		<div
			class="absolute border-2 border-teal-400 cursor-move"
			:style="overlayStyle()"
			@pointerdown.stop="onPointerDown($event, 'move')"
		>
			<!-- Clear inner so the video shows through -->
			<div class="absolute inset-0 bg-transparent" />

			<!-- Corner handles -->
			<template v-for="(handle, cls) in {
				tl: 'top-0 left-0 cursor-nw-resize',
				tr: 'top-0 right-0 cursor-ne-resize',
				bl: 'bottom-0 left-0 cursor-sw-resize',
				br: 'bottom-0 right-0 cursor-se-resize',
			}" :key="handle">
				<div
					:class="`absolute w-3 h-3 bg-teal-400 rounded-sm -translate-x-1/2 -translate-y-1/2 ${cls}`"
					@pointerdown.stop="onPointerDown($event, handle as any)"
				/>
			</template>

			<!-- Edge handles -->
			<template v-for="(handle, cls) in {
				tc: 'top-0 left-1/2 cursor-n-resize',
				bc: 'bottom-0 left-1/2 cursor-s-resize',
				ml: 'top-1/2 left-0 cursor-w-resize',
				mr: 'top-1/2 right-0 cursor-e-resize',
			}" :key="handle">
				<div
					:class="`absolute w-2.5 h-2.5 bg-teal-300 rounded-sm -translate-x-1/2 -translate-y-1/2 ${cls}`"
					@pointerdown.stop="onPointerDown($event, handle as any)"
				/>
			</template>
		</div>
	</div>
</template>
