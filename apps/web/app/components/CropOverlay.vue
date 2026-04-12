<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import type { CropRect, CropAspectRatio } from '~/composables/useImageOptions'

const props = defineProps<{
	modelValue: CropRect
	/** Natural video width (px) — needed for aspect-ratio pixel math */
	videoWidth: number
	/** Natural video height (px) */
	videoHeight: number
	/** Locked aspect ratio; 'free' means no locking */
	aspectRatio?: CropAspectRatio
}>()

const emit = defineEmits<{
	'update:modelValue': [CropRect]
}>()

const containerRef = ref<HTMLElement | null>(null)

/** Internal mutable copy of the crop rect (0–1 normalised). */
const rect = ref<CropRect>({ ...props.modelValue })
watch(() => props.modelValue, (v) => { rect.value = { ...v } }, { deep: true })

/** When the aspect ratio preset changes, immediately snap the rect to match. */
watch(() => props.aspectRatio, (ar) => {
	if (!ar || ar === 'free') return
	const ratio = targetRatio()
	if (!ratio) return
	const [rw, rh] = ratio
	let { x, y, width, height } = rect.value
	// Try keeping width, derive height
	const newH = (width * props.videoWidth * (rh / rw)) / props.videoHeight
	if (newH >= 0.05 && y + newH <= 1) {
		height = newH
	} else {
		// Fallback: keep height, derive width
		const newW = (height * props.videoHeight * (rw / rh)) / props.videoWidth
		width = Math.max(0.05, Math.min(newW, 1 - x))
		height = (width * props.videoWidth * (rh / rw)) / props.videoHeight
		height = Math.max(0.05, Math.min(height, 1 - y))
	}
	rect.value = { x, y, width, height }
	emit('update:modelValue', { ...rect.value })
})

// ── Dragging state ────────────────────────────────────────────────────────────
type HandleId = 'tl' | 'tc' | 'tr' | 'ml' | 'mr' | 'bl' | 'bc' | 'br' | 'move' | null

const activeHandle = ref<HandleId>(null)
const startPointer = ref({ x: 0, y: 0 })
const startRect = ref<CropRect>({ ...props.modelValue })

/** Cursor class to show on the container while dragging. */
const containerCursor = computed(() => {
	const map: Record<string, string> = {
		tl: 'cursor-nw-resize', tc: 'cursor-n-resize',  tr: 'cursor-ne-resize',
		ml: 'cursor-w-resize',  mr: 'cursor-e-resize',
		bl: 'cursor-sw-resize', bc: 'cursor-s-resize',  br: 'cursor-se-resize',
		move: 'cursor-move',
	}
	return activeHandle.value ? (map[activeHandle.value] ?? '') : ''
})

/** Returns the [widthRatio, heightRatio] for the selected aspect ratio in pixel space. */
function targetRatio(): [number, number] | null {
	const ar = props.aspectRatio ?? 'free'
	const map: Record<string, [number, number]> = {
		'1:1':  [1, 1],
		'16:9': [16, 9],
		'9:16': [9, 16],
		'4:3':  [4, 3],
		'3:4':  [3, 4],
	}
	return map[ar] ?? null
}

function containerRect() {
	return containerRef.value?.getBoundingClientRect() ?? { left: 0, top: 0, width: 1, height: 1 }
}

/**
 * Given a raw normalised width, compute the matching height so that the
 * crop rect maintains the target aspect ratio in pixel space.
 */
function lockHeight(normW: number): number {
	const ratio = targetRatio()
	if (!ratio) return rect.value.height
	const [rw, rh] = ratio
	const pixelW = normW * props.videoWidth
	const pixelH = pixelW * (rh / rw)
	return pixelH / props.videoHeight
}

/**
 * Given a raw normalised height, compute the matching width.
 */
function lockWidth(normH: number): number {
	const ratio = targetRatio()
	if (!ratio) return rect.value.width
	const [rw, rh] = ratio
	const pixelH = normH * props.videoHeight
	const pixelW = pixelH * (rw / rh)
	return pixelW / props.videoWidth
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
	const locked = (props.aspectRatio ?? 'free') !== 'free'

	const MIN = 0.05

	if (activeHandle.value === 'move') {
		x = clamp(s.x + dx, 0, 1 - s.width)
		y = clamp(s.y + dy, 0, 1 - s.height)
	} else {
		// ── Free resize (same as before) ──────────────────────────────────
		if (activeHandle.value.endsWith('l')) {
			const nx = clamp(s.x + dx, 0, s.x + s.width - MIN)
			width = s.width - (nx - s.x)
			x = nx
		} else if (activeHandle.value.endsWith('r')) {
			width = clamp(s.width + dx, MIN, 1 - s.x)
		}
		if (activeHandle.value.startsWith('t')) {
			const ny = clamp(s.y + dy, 0, s.y + s.height - MIN)
			height = s.height - (ny - s.y)
			y = ny
		} else if (activeHandle.value.startsWith('b')) {
			height = clamp(s.height + dy, MIN, 1 - s.y)
		}

		// ── Aspect ratio enforcement (pixel-space) ────────────────────────
		if (locked) {
			const h = activeHandle.value as string
			// Corner handles: whichever axis moved more is dominant
			const isCorner = ['tl', 'tr', 'bl', 'br'].includes(h)
			const isHorizontalEdge = h === 'tc' || h === 'bc'
			const isVerticalEdge = h === 'ml' || h === 'mr'

			if (isCorner || isVerticalEdge) {
				// Width is dominant — enforce height from width
				width = clamp(width, MIN, 1 - x)
				const newH = lockHeight(width)
				if (h.startsWith('t')) {
					// Anchor bottom edge
					const bottom = s.y + s.height
					y = clamp(bottom - newH, 0, bottom - MIN)
					height = bottom - y
				} else {
					height = clamp(newH, MIN, 1 - y)
				}
			} else if (isHorizontalEdge) {
				// Height is dominant — enforce width from height
				height = clamp(height, MIN, 1 - y)
				width = clamp(lockWidth(height), MIN, 1 - x)
			}
		}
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
		:class="containerCursor"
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
			<!-- Corner handles (z-30 so they sit above edge strips) -->
			<div
				class="absolute w-3.5 h-3.5 bg-teal-400 rounded-sm z-30 cursor-nw-resize touch-none"
				style="top: 0; left: 0; transform: translate(-50%, -50%)"
				@pointerdown.stop="onPointerDown($event, 'tl')"
			/>
			<div
				class="absolute w-3.5 h-3.5 bg-teal-400 rounded-sm z-30 cursor-ne-resize touch-none"
				style="top: 0; right: 0; transform: translate(50%, -50%)"
				@pointerdown.stop="onPointerDown($event, 'tr')"
			/>
			<div
				class="absolute w-3.5 h-3.5 bg-teal-400 rounded-sm z-30 cursor-sw-resize touch-none"
				style="bottom: 0; left: 0; transform: translate(-50%, 50%)"
				@pointerdown.stop="onPointerDown($event, 'bl')"
			/>
			<div
				class="absolute w-3.5 h-3.5 bg-teal-400 rounded-sm z-30 cursor-se-resize touch-none"
				style="bottom: 0; right: 0; transform: translate(50%, 50%)"
				@pointerdown.stop="onPointerDown($event, 'br')"
			/>

			<!-- Full-edge strips (z-20, easier to grab than midpoint dots) -->
			<!-- Top edge -->
			<div
				class="absolute top-0 left-3 right-3 h-3 cursor-n-resize z-20 touch-none"
				style="transform: translateY(-50%)"
				@pointerdown.stop="onPointerDown($event, 'tc')"
			/>
			<!-- Bottom edge -->
			<div
				class="absolute bottom-0 left-3 right-3 h-3 cursor-s-resize z-20 touch-none"
				style="transform: translateY(50%)"
				@pointerdown.stop="onPointerDown($event, 'bc')"
			/>
			<!-- Left edge -->
			<div
				class="absolute left-0 top-3 bottom-3 w-3 cursor-w-resize z-20 touch-none"
				style="transform: translateX(-50%)"
				@pointerdown.stop="onPointerDown($event, 'ml')"
			/>
			<!-- Right edge -->
			<div
				class="absolute right-0 top-3 bottom-3 w-3 cursor-e-resize z-20 touch-none"
				style="transform: translateX(50%)"
				@pointerdown.stop="onPointerDown($event, 'mr')"
			/>
		</div>
	</div>
</template>
