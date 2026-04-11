<script setup lang="ts">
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
}>()

const trackRef = ref<HTMLDivElement | null>(null)

/** Convert a pixel X offset on the track to a video timestamp. */
function xToTime(x: number): number {
	const rect = trackRef.value!.getBoundingClientRect()
	const ratio = Math.max(0, Math.min(1, (x - rect.left) / rect.width))
	return ratio * props.duration
}

function onClick(e: MouseEvent): void {
	emit('seek', xToTime(e.clientX))
}

function onKeyDown(e: KeyboardEvent): void {
	if (e.key === 'm' || e.key === 'M') {
		emit('addMarker', props.currentTime)
	}
}

/** Position of the scrubber as a percentage. */
const scrubberLeft = computed(() =>
	props.duration > 0 ? (props.currentTime / props.duration) * 100 : 0
)

/** GIF selection overlay geometry. */
const gifSelectionStyle = computed(() => {
	if (!props.gifMode || props.gifStart == null || props.gifEnd == null) return null
	const left = props.duration > 0 ? (props.gifStart / props.duration) * 100 : 0
	const right = props.duration > 0 ? (props.gifEnd / props.duration) * 100 : 0
	return { left: `${left}%`, width: `${right - left}%` }
})

/** Position of a marker as a percentage. */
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
		<!-- Current time label -->
		<div class="flex justify-between text-xs text-[var(--color-text-muted)] px-1">
			<span>{{ formatTime(currentTime) }}</span>
			<span class="text-[var(--color-text-muted)]">
				<kbd class="px-1 py-0.5 rounded bg-[var(--color-surface-overlay)] font-mono text-xs">←</kbd>
				<kbd class="px-1 py-0.5 rounded bg-[var(--color-surface-overlay)] font-mono text-xs">→</kbd>
				scrub &nbsp;·&nbsp;
				<kbd class="px-1 py-0.5 rounded bg-[var(--color-surface-overlay)] font-mono text-xs">M</kbd>
				marker
			</span>
			<span>{{ formatTime(duration) }}</span>
		</div>

		<!-- Track -->
		<div
			ref="trackRef"
			class="relative h-20 rounded-lg overflow-hidden cursor-pointer bg-[var(--color-surface-overlay)] border border-[var(--color-border)]"
			:style="thumbnailStripUrl ? `background-image: url(${thumbnailStripUrl}); background-size: 100% 100%; background-repeat: no-repeat;` : ''"
			@click="onClick"
		>
			<!-- Loading skeleton while thumbnail strip is being generated -->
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

			<!-- GIF mode selection overlay -->
			<template v-if="gifMode && gifSelectionStyle">
				<!-- dark mask outside selection -->
				<div class="absolute inset-0 bg-black/50 pointer-events-none z-20" />
				<!-- teal highlight inside selection -->
				<div
					class="absolute top-0 bottom-0 bg-teal-400/20 border-x-2 border-teal-400/70 pointer-events-none z-20"
					:style="gifSelectionStyle"
				/>
			</template>
			<!-- Scrubber -->
			<div
				class="absolute top-0 bottom-0 w-0.5 bg-white opacity-90 pointer-events-none z-10"
				:style="{ left: `${scrubberLeft}%` }"
			>
				<div class="absolute -top-1 left-1/2 -translate-x-1/2 w-3 h-3 rounded-full bg-white shadow" />
			</div>

			<!-- Marker pins -->
			<div
				v-for="marker in markers"
				:key="marker.id"
				class="absolute top-0 bottom-0 w-0.5 bg-[var(--color-accent)] z-20 pointer-events-none"
				:style="{ left: `${markerLeft(marker.time)}%` }"
			>
				<div class="absolute -top-1 left-1/2 -translate-x-1/2 w-2.5 h-2.5 rounded-full bg-[var(--color-accent)]" />
			</div>
		</div>
	</div>
</template>
