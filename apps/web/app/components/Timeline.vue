<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from 'vue'
import { MAX_GIF_DURATION } from '~/composables/useGif'
import type { Marker } from '~/composables/useMarkers'
import type { GifSlot } from '~/composables/useGifSlots'

const props = defineProps<{
	duration: number
	currentTime: number
	markers: Marker[]
	thumbnailStripUrl: string | null
	isFetchingStrip: boolean
	gifMode?: boolean
	/** Multi-slot mode — replaces gifStart/gifEnd when provided. */
	gifSlots?: GifSlot[]
	/** Legacy single-slot props (used when gifSlots is not provided). */
	gifStart?: number | null
	gifEnd?: number | null
}>()

const emit = defineEmits<{
	seek: [time: number]
	addMarker: [time: number]
	'update:gifStart': [value: number]
	'update:gifEnd': [value: number]
	/** Emitted in multi-slot mode when the active slot's end handle is dragged. */
	'update:gifSlotEnd': [id: string, value: number]
}>()

const trackRef = ref<HTMLDivElement | null>(null)

// ── Drag state (plain vars — no need to be reactive) ──────────────────────
type DragHandle = 'start' | 'end'
let activeHandle: DragHandle | null = null
let dragMoved = false
/** ID of the slot being dragged (multi-slot mode only). */
let draggingSlotId: string | null = null

const HANDLE_HIT_PX = 18 // px radius for handle hit detection

// ── Coordinate helpers ────────────────────────────────────────────────────
function clientXToTime(clientX: number): number {
	if (!trackRef.value) return 0
	const rect = trackRef.value.getBoundingClientRect()
	return Math.max(0, Math.min(1, (clientX - rect.left) / rect.width)) * props.duration
}

function timeToClientX(t: number): number {
	if (!trackRef.value) return 0
	const rect = trackRef.value.getBoundingClientRect()
	return rect.left + (t / props.duration) * rect.width
}

// ── Pointer handlers on the TRACK div ────────────────────────────────────
function onTrackPointerDown(e: PointerEvent): void {
	if (!props.gifMode) return

	if (props.gifSlots) {
		// Multi-slot mode: drag the end of the last slot.
		const lastSlot = props.gifSlots.at(-1)
		if (!lastSlot) return
		const distEnd = Math.abs(e.clientX - timeToClientX(lastSlot.end))
		if (distEnd < HANDLE_HIT_PX) {
			activeHandle = 'end'
			draggingSlotId = lastSlot.id
			dragMoved = false
			trackRef.value!.setPointerCapture(e.pointerId)
			e.preventDefault()
		}
		return
	}

	// Legacy single-slot mode.
	if (props.gifEnd == null) return
	const distEnd = Math.abs(e.clientX - timeToClientX(props.gifEnd))
	if (distEnd < HANDLE_HIT_PX) {
		activeHandle = 'end'
		draggingSlotId = null
		dragMoved = false
		trackRef.value!.setPointerCapture(e.pointerId)
		e.preventDefault()
	}
}

function onTrackPointerMove(e: PointerEvent): void {
	if (!activeHandle) return
	dragMoved = true
	const t = clientXToTime(e.clientX)

	if (props.gifSlots && draggingSlotId) {
		// Multi-slot mode: update the active slot's end.
		const slot = props.gifSlots.find((s) => s.id === draggingSlotId)
		if (!slot) return
		const minEnd = slot.start + 0.05
		const newEnd = Math.max(minEnd, Math.min(t, props.duration))
		const maxEnd = Math.min(newEnd, slot.start + MAX_GIF_DURATION)
		emit('update:gifSlotEnd', draggingSlotId, maxEnd)
		return
	}

	// Legacy single-slot mode.
	if (activeHandle === 'start') {
		const maxStart = props.gifEnd != null
			? Math.min(props.gifEnd - 0.05, props.duration)
			: props.duration
		const newStart = Math.max(0, Math.min(t, maxStart))
		if (props.gifEnd != null && props.gifEnd - newStart > MAX_GIF_DURATION) {
			emit('update:gifEnd', Math.min(newStart + MAX_GIF_DURATION, props.duration))
		}
		emit('update:gifStart', newStart)
	} else {
		const minEnd = props.gifStart != null ? Math.max(props.gifStart + 0.05, 0) : 0
		const newEnd = Math.max(minEnd, Math.min(t, props.duration))
		if (props.gifStart != null && newEnd - props.gifStart > MAX_GIF_DURATION) {
			emit('update:gifStart', Math.max(newEnd - MAX_GIF_DURATION, 0))
		}
		emit('update:gifEnd', newEnd)
	}
}

function onTrackPointerUp(): void {
	activeHandle = null
	draggingSlotId = null
}

// ── Click: seek in both photo and GIF mode ────────────────────────────────
function onTrackClick(e: MouseEvent): void {
	// If a handle drag just finished, ignore this synthetic click.
	if (dragMoved) {
		dragMoved = false
		return
	}
	// In both modes, click = seek. In GIF mode the range will auto-update via editor.vue watcher.
	emit('seek', clientXToTime(e.clientX))
}

function onKeyDown(e: KeyboardEvent): void {
	if (e.key === 'm' || e.key === 'M') emit('addMarker', props.currentTime)
}

// ── Display helpers ───────────────────────────────────────────────────────
const scrubberLeft = computed(() =>
	props.duration > 0 ? (props.currentTime / props.duration) * 100 : 0
)

function timePct(t: number): string {
	return props.duration > 0 ? `${(t / props.duration) * 100}%` : '0%'
}

/** Style for a single slot band (multi-slot or legacy). */
function slotBandStyle(start: number, end: number): Record<string, string> {
	const left  = props.duration > 0 ? (start / props.duration) * 100 : 0
	const right = props.duration > 0 ? (end   / props.duration) * 100 : 0
	return { left: `${left}%`, width: `${right - left}%` }
}

const gifSelectionStyle = computed(() => {
	if (!props.gifMode || props.gifStart == null || props.gifEnd == null) return null
	return slotBandStyle(props.gifStart, props.gifEnd)
})

const gifDuration = computed(() =>
	props.gifStart != null && props.gifEnd != null ? props.gifEnd - props.gifStart : 0
)

const atLimit = computed(() => gifDuration.value >= MAX_GIF_DURATION - 0.05)

/** Hint text for GIF mode header. */
const gifHintText = computed(() => {
	if (!props.gifMode) return ''
	if (props.gifSlots) {
		return props.gifSlots.length === 0
			? 'Add a GIF clip from the sidebar'
			: 'Drag end handle · seek to reposition'
	}
	return props.gifStart == null ? 'Seek to position' : 'Drag end handle · seek to reposition'
})

function markerLeft(time: number): number {
	return props.duration > 0 ? (time / props.duration) * 100 : 0
}

function formatTime(t: number): string {
	const h  = Math.floor(t / 3600)
	const m  = Math.floor((t % 3600) / 60)
	const s  = Math.floor(t % 60)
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
				{{ gifHintText }}
			</span>
			<span>{{ formatTime(duration) }}</span>
		</div>

		<!-- Track — all pointer events go here -->
		<div
			ref="trackRef"
			class="relative h-20 rounded-lg overflow-hidden border border-[var(--color-border)]"
			:class="gifMode ? 'cursor-crosshair' : 'cursor-pointer'"
			:style="thumbnailStripUrl
				? `background-image: url(${thumbnailStripUrl}); background-size: 100% 100%; background-repeat: no-repeat; background-color: var(--color-surface-overlay)`
				: 'background-color: var(--color-surface-overlay)'"
			@pointerdown="onTrackPointerDown"
			@pointermove="onTrackPointerMove"
			@pointerup="onTrackPointerUp"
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

			<!-- GIF mode overlays -->
			<template v-if="gifMode">
				<!-- Multi-slot mode -->
				<template v-if="gifSlots">
					<template v-if="gifSlots.length > 0">
						<div class="absolute inset-0 bg-black/50 pointer-events-none z-20" />
						<div
							v-for="slot in gifSlots"
							:key="slot.id"
							class="absolute top-0 bottom-0 pointer-events-none z-20"
							:class="
								slot.end - slot.start >= MAX_GIF_DURATION - 0.05
									? 'bg-amber-400/25 border-x-2 border-amber-400/80'
									: 'bg-teal-400/25 border-x-2 border-teal-400/80'
							"
							:style="slotBandStyle(slot.start, slot.end)"
						>
							<span
								class="absolute inset-0 flex items-center justify-center text-[11px] font-semibold pointer-events-none"
								:class="slot.end - slot.start >= MAX_GIF_DURATION - 0.05 ? 'text-amber-200' : 'text-teal-200'"
							>
								{{ (slot.end - slot.start).toFixed(1) }}s
							</span>
							<!-- Draggable end handle only on the last slot -->
							<div
								v-if="slot === gifSlots.at(-1)"
								class="absolute top-0 bottom-0 w-2 -translate-x-1/2 rounded-sm shadow-lg pointer-events-none z-30"
								:class="slot.end - slot.start >= MAX_GIF_DURATION - 0.05 ? 'bg-amber-400' : 'bg-teal-400'"
								:style="{ right: 0 }"
							/>
						</div>
					</template>
				</template>

				<!-- Legacy single-slot mode -->
				<template v-else-if="gifSelectionStyle">
					<!-- Dark mask everywhere -->
					<div class="absolute inset-0 bg-black/50 pointer-events-none z-20" />

					<!-- Teal (or amber) selection window -->
					<div
						class="absolute top-0 bottom-0 pointer-events-none z-20"
						:class="atLimit
							? 'bg-amber-400/25 border-x-2 border-amber-400/80'
							: 'bg-teal-400/25 border-x-2 border-teal-400/80'"
						:style="gifSelectionStyle"
					>
						<span
							class="absolute inset-0 flex items-center justify-center text-[11px] font-semibold pointer-events-none"
							:class="atLimit ? 'text-amber-200' : 'text-teal-200'"
						>
							{{ gifDuration.toFixed(1) }}s{{ atLimit ? ' (max)' : '' }}
						</span>
					</div>

					<!-- End handle only — start is always the playhead (white scrubber) -->
					<div
						class="absolute top-0 bottom-0 w-2 -translate-x-1/2 rounded-sm shadow-lg pointer-events-none z-30"
						:class="atLimit ? 'bg-amber-400' : 'bg-teal-400'"
						:style="{ left: timePct(gifEnd!) }"
					/>
				</template>
			</template>

			<!-- Scrubber (always visible) -->
			<div
				class="absolute top-0 bottom-0 w-0.5 bg-white opacity-90 pointer-events-none z-10"
				:style="{ left: `${scrubberLeft}%` }"
			>
				<div class="absolute -top-1 left-1/2 -translate-x-1/2 w-3 h-3 rounded-full bg-white shadow" />
			</div>

			<!-- Marker pins (photo mode only) -->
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

