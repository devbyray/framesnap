<script setup lang="ts">
import { MAX_GIF_DURATION } from '~/composables/useGif'
import type { Marker } from '~/composables/useMarkers'

const props = defineProps<{
	duration: number
	currentTime: number
	markers: Marker[]
	thumbnailStripUrl: string | null
	isFetchingStrip: boolean
	gifMode?: boolean
	gifStart?: number | null
	gifEnd?: number | null
}>()

const emit = defineEmits<{
	seek: [time: number]
	addMarker: [time: number]
	'update:gifStart': [value: number]
	'update:gifEnd': [value: number]
}>()

const trackRef = ref<HTMLDivElement | null>(null)

// ── GIF drag state ──────────────────────────────────────────────────────────
type DragHandle = 'start' | 'end'
const draggingHandle = ref<DragHandle | null>(null)

/** Convert clientX to a clamped video timestamp. */
function clientXToTime(clientX: number): number {
	if (!trackRef.value) return 0
	const rect = trackRef.value.getBoundingClientRect()
	const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width))
	return ratio * props.duration
}

// ── Track interaction ────────────────────────────────────────────────────────
function onTrackClick(e: MouseEvent): void {
	// Ignore if we just finished a drag (mouseup fires before click).
	if (draggingHandle.value !== null) return

	if (props.gifMode) {
		// In GIF mode a click anchors the start; end = start + 5 s (or end of video).
		const start = clientXToTime(e.clientX)
		const end = Math.min(props.duration, start + 5)
		emit('update:gifStart', start)
		emit('update:gifEnd', end)
	} else {
		emit('seek', clientXToTime(e.clientX))
	}
}

function onKeyDown(e: KeyboardEvent): void {
	if (e.key === 'm' || e.key === 'M') {
		emit('addMarker', props.currentTime)
	}
}

// ── GIF handle dragging ──────────────────────────────────────────────────────
function onHandlePointerDown(handle: DragHandle, e: PointerEvent): void {
	draggingHandle.value = handle
	// Capture pointer so we receive events even if the cursor leaves the element.
	;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
	e.stopPropagation()
	e.preventDefault()
}

function onHandlePointerMove(e: PointerEvent): void {
	if (!draggingHandle.value) return
	const t = clientXToTime(e.clientX)

	if (draggingHandle.value === 'start') {
		const maxStart = props.gifEnd != null ? Math.min(props.gifEnd - 0.1, props.duration) : props.duration
		const newStart = Math.max(0, Math.min(t, maxStart))
		// Pull the end along if the gap would exceed MAX_GIF_DURATION.
		if (props.gifEnd != null && props.gifEnd - newStart > MAX_GIF_DURATION) {
			emit('update:gifEnd', Math.min(newStart + MAX_GIF_DURATION, props.duration))
		}
		emit('update:gifStart', newStart)
	} else {
		const minEnd = props.gifStart != null ? Math.max(props.gifStart + 0.1, 0) : 0
		const newEnd = Math.max(minEnd, Math.min(t, props.duration))
		// Push the start back if the gap would exceed MAX_GIF_DURATION.
		if (props.gifStart != null && newEnd - props.gifStart > MAX_GIF_DURATION) {
			emit('update:gifStart', Math.max(newEnd - MAX_GIF_DURATION, 0))
		}
		emit('update:gifEnd', newEnd)
	}
}

function onHandlePointerUp(): void {
	draggingHandle.value = null
}

// ── Computed positions ───────────────────────────────────────────────────────
const scrubberLeft = computed(() =>
	props.duration > 0 ? (props.currentTime / props.duration) * 100 : 0
)

const gifSelectionStyle = computed(() => {
	if (!props.gifMode || props.gifStart == null || props.gifEnd == null) return null
	const left = props.duration > 0 ? (props.gifStart / props.duration) * 100 : 0
	const right = props.duration > 0 ? (props.gifEnd / props.duration) * 100 : 0
	return { left: `${left}%`, width: `${right - left}%` }
})

const gifDuration = computed(() =>
	props.gifStart != null && props.gifEnd != null
		? props.gifEnd - props.gifStart
		: 0
)

const atLimit = computed(() => gifDuration.value >= MAX_GIF_DURATION - 0.05)

function handleLeftPct(handle: DragHandle): string {
	const t = handle === 'start' ? props.gifStart : props.gifEnd
	return props.duration > 0 && t != null ? `${(t / props.duration) * 100}%` : '0%'
}

function markerLeft(time: number): number {
	return props.duration > 0 ? (time / props.duration) * 100 : 0
}

function formatTime(t: number): string {
	const h = Math.floor(t / 3600)
	const m = Math.floor((t % 3600) / 60)
	const s = Math.floor(t % 60)
	const ms = Math.floor((t % 1) * 1000)
	return `${h > 0 ? `${h}:` : ''}${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${String(ms).padStart(3, '0')}`
}
</script>

<template>
	<div class="w-full flex flex-col gap-2 select-none" tabindex="0" @keydown="onKeyDown">
		<!-- Top labels -->
		<div class="flex justify-between text-xs text-[var(--color-text-muted)] px-1">
			<span>{{ formatTime(currentTime) }}</span>
			<span v-if="!gifMode">
				<kbd class="px-1 py-0.5 rounded bg-[var(--color-surface-overlay)] font-mono text-xs">←</kbd>
				<kbd class="px-1 py-0.5 rounded bg-[var(--color-surface-overlay)] font-mono text-xs">→</kbd>
				scrub &nbsp;·&nbsp;
				<kbd class="px-1 py-0.5 rounded bg-[var(--color-surface-overlay)] font-mono text-xs">M</kbd>
				marker
			</span>
			<span v-else class="text-teal-400/80">
				Click to set range · drag handles to adjust
			</span>
			<span>{{ formatTime(duration) }}</span>
		</div>

		<!-- Track -->
		<div
			ref="trackRef"
			class="relative h-20 rounded-lg overflow-hidden border border-[var(--color-border)]"
			:class="gifMode ? 'cursor-crosshair' : 'cursor-pointer'"
			:style="thumbnailStripUrl ? `background-image: url(${thumbnailStripUrl}); background-size: 100% 100%; background-repeat: no-repeat; background-color: var(--color-surface-overlay)` : 'background-color: var(--color-surface-overlay)'"
			@click="onTrackClick"
		>
			<!-- Loading skeleton -->
			<div
				v-if="isFetchingStrip"
				class="absolute inset-0 flex items-center justify-center gap-3 z-30 bg-[var(--color-surface-overlay)]"
			>
				<svg class="w-4 h-4 animate-spin text-[var(--color-accent)] shrink-0" fill="none" viewBox="0 0 24 24">
					<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
					<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
				</svg>
				<span class="text-xs text-[var(--color-text-muted)]">Generating timeline…</span>
			</div>

			<!-- GIF mode: dark mask + selection highlight + handles -->
			<template v-if="gifMode">
				<!-- Hint when nothing selected yet -->
				<div
					v-if="gifStart == null"
					class="absolute inset-0 flex items-center justify-center pointer-events-none z-10"
				>
					<span class="text-xs text-white/60 bg-black/40 px-3 py-1 rounded-full">Click to start selecting a range</span>
				</div>

				<template v-if="gifSelectionStyle">
					<!-- Dark overlay everywhere -->
					<div class="absolute inset-0 bg-black/50 pointer-events-none z-20" />
					<!-- Teal selection window punched out of the dark overlay -->
					<div
						class="absolute top-0 bottom-0 pointer-events-none z-21"
						:class="atLimit ? 'bg-amber-400/25 border-x-2 border-amber-400/80' : 'bg-teal-400/25 border-x-2 border-teal-400/80'"
						:style="gifSelectionStyle"
					>
						<!-- Duration badge -->
						<span
							class="absolute inset-0 flex items-center justify-center text-[11px] font-semibold pointer-events-none"
							:class="atLimit ? 'text-amber-200' : 'text-teal-200'"
						>
							{{ gifDuration.toFixed(1) }}s{{ atLimit ? ' (max)' : '' }}
						</span>
					</div>

					<!-- Start handle -->
					<div
						class="absolute top-0 bottom-0 z-30 flex items-center justify-center touch-none"
						style="width: 20px; transform: translateX(-50%)"
						:style="{ left: handleLeftPct('start') }"
						@pointerdown="onHandlePointerDown('start', $event)"
						@pointermove="onHandlePointerMove"
						@pointerup="onHandlePointerUp"
					>
						<div
							class="w-2 h-full rounded-sm shadow-lg cursor-ew-resize"
							:class="atLimit ? 'bg-amber-400' : 'bg-teal-400'"
						/>
					</div>

					<!-- End handle -->
					<div
						class="absolute top-0 bottom-0 z-30 flex items-center justify-center touch-none"
						style="width: 20px; transform: translateX(-50%)"
						:style="{ left: handleLeftPct('end') }"
						@pointerdown="onHandlePointerDown('end', $event)"
						@pointermove="onHandlePointerMove"
						@pointerup="onHandlePointerUp"
					>
						<div
							class="w-2 h-full rounded-sm shadow-lg cursor-ew-resize"
							:class="atLimit ? 'bg-amber-400' : 'bg-teal-400'"
						/>
					</div>
				</template>
			</template>

			<!-- Scrubber (always visible) -->
			<div
				class="absolute top-0 bottom-0 w-0.5 bg-white opacity-90 pointer-events-none z-10"
				:style="{ left: `${scrubberLeft}%` }"
			>
				<div class="absolute -top-1 left-1/2 -translate-x-1/2 w-3 h-3 rounded-full bg-white shadow" />
			</div>

			<!-- Marker pins (photo mode) -->
			<template v-if="!gifMode">
				<div
					v-for="marker in markers"
					:key="marker.id"
					class="absolute top-0 bottom-0 w-0.5 bg-[var(--color-accent)] z-20 pointer-events-none"
					:style="{ left: `${markerLeft(marker.time)}%` }"
				>
					<div class="absolute -top-1 left-1/2 -translate-x-1/2 w-2.5 h-2.5 rounded-full bg-[var(--color-accent)]" />
				</div>
			</template>
		</div>
	</div>
</template>

