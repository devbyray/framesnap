<script setup lang="ts">
import { MAX_GIF_DURATION } from '~/composables/useGif'

const props = defineProps<{
	duration: number
	start: number | null
	end: number | null
}>()

const emit = defineEmits<{
	'update:start': [value: number]
	'update:end': [value: number]
}>()

const trackRef = ref<HTMLDivElement | null>(null)
const dragging = ref<'start' | 'end' | null>(null)

function timeToPercent(t: number): number {
	return props.duration > 0 ? (t / props.duration) * 100 : 0
}

function clientXToTime(clientX: number): number {
	if (!trackRef.value) return 0
	const rect = trackRef.value.getBoundingClientRect()
	const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width))
	return ratio * props.duration
}

function onHandlePointerDown(handle: 'start' | 'end', e: PointerEvent): void {
	dragging.value = handle
	;(e.target as HTMLElement).setPointerCapture(e.pointerId)
	e.stopPropagation()
}

function onPointerMove(e: PointerEvent): void {
	if (!dragging.value) return
	const t = clientXToTime(e.clientX)

	if (dragging.value === 'start') {
		const newStart = Math.max(0, Math.min(t, (props.end ?? props.duration) - 0.1))
		// If the gap would exceed 10 s, pull end along.
		if (props.end !== null && props.end - newStart > MAX_GIF_DURATION) {
			emit('update:end', newStart + MAX_GIF_DURATION)
		}
		emit('update:start', newStart)
	} else {
		const newEnd = Math.min(props.duration, Math.max(t, (props.start ?? 0) + 0.1))
		// If the gap would exceed 10 s, push start along.
		if (props.start !== null && newEnd - props.start > MAX_GIF_DURATION) {
			emit('update:start', newEnd - MAX_GIF_DURATION)
		}
		emit('update:end', newEnd)
	}
}

function onPointerUp(): void {
	dragging.value = null
}

/** Click on the track (not a handle) sets the start anchor, end = start+5. */
function onTrackClick(e: MouseEvent): void {
	if (dragging.value) return
	const t = clientXToTime(e.clientX)
	const newStart = Math.max(0, Math.min(t, props.duration))
	const newEnd = Math.min(props.duration, newStart + 5)
	emit('update:start', newStart)
	emit('update:end', newEnd)
}

function formatDuration(secs: number): string {
	return `${secs.toFixed(1)}s`
}

const selectionStyle = computed(() => {
	if (props.start === null || props.end === null) return null
	const left = timeToPercent(props.start)
	const width = timeToPercent(props.end) - left
	return { left: `${left}%`, width: `${width}%` }
})

const atLimit = computed(() =>
	props.start !== null && props.end !== null
		? props.end - props.start >= MAX_GIF_DURATION
		: false
)
</script>

<template>
	<div
		ref="trackRef"
		class="relative h-6 cursor-crosshair select-none"
		@click="onTrackClick"
		@pointermove="onPointerMove"
		@pointerup="onPointerUp"
	>
		<!-- Dark overlay for unselected areas -->
		<div class="absolute inset-0 bg-black/40 rounded" />

		<!-- Selected range highlight -->
		<div
			v-if="selectionStyle"
			class="absolute top-0 bottom-0 rounded"
			:class="atLimit ? 'bg-amber-400/30 border border-amber-400/60' : 'bg-teal-400/30 border border-teal-400/60'"
			:style="selectionStyle"
		>
			<!-- Duration label -->
			<span
				class="absolute inset-0 flex items-center justify-center text-[10px] font-medium pointer-events-none"
				:class="atLimit ? 'text-amber-300' : 'text-teal-300'"
			>
				{{ formatDuration((end ?? 0) - (start ?? 0)) }}
				<span v-if="atLimit" class="ml-1 opacity-75">max</span>
			</span>
		</div>

		<!-- Start handle -->
		<div
			v-if="start !== null"
			class="absolute top-0 bottom-0 w-3 -translate-x-1/2 flex items-center justify-center cursor-ew-resize z-10 touch-none"
			:style="{ left: `${timeToPercent(start)}%` }"
			@pointerdown="onHandlePointerDown('start', $event)"
		>
			<div class="w-1.5 h-full rounded-full bg-teal-400 shadow-lg" />
		</div>

		<!-- End handle -->
		<div
			v-if="end !== null"
			class="absolute top-0 bottom-0 w-3 -translate-x-1/2 flex items-center justify-center cursor-ew-resize z-10 touch-none"
			:style="{ left: `${timeToPercent(end)}%` }"
			@pointerdown="onHandlePointerDown('end', $event)"
		>
			<div class="w-1.5 h-full rounded-full bg-teal-400 shadow-lg" />
		</div>

		<!-- Instruction hint when nothing selected yet -->
		<div
			v-if="start === null"
			class="absolute inset-0 flex items-center justify-center pointer-events-none"
		>
			<span class="text-[10px] text-[var(--color-text-muted)]">Click to set range · drag handles to adjust</span>
		</div>
	</div>
</template>
