<script setup lang="ts">
import type { Marker } from '~/composables/useMarkers'

const props = defineProps<{
	markers: Marker[]
	previewUrls: Record<string, string>
}>()

const emit = defineEmits<{
	seek: [time: number]
	remove: [id: string]
}>()

function formatTime(t: number): string {
	const m = Math.floor(t / 60)
	const s = Math.floor(t % 60)
	const ms = Math.floor((t % 1) * 1000)
	return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${String(ms).padStart(3, '0')}`
}
</script>

<template>
	<div v-if="markers.length > 0" class="flex flex-col gap-3">
		<h3 class="text-xs font-semibold text-[var(--color-text-muted)] uppercase tracking-wider">
			Selected Frames ({{ markers.length }})
		</h3>
		<div class="grid grid-cols-3 gap-2 sm:grid-cols-4">
			<div
				v-for="(marker, index) in markers"
				:key="marker.id"
				class="relative group rounded-lg overflow-hidden bg-neutral-800 aspect-video cursor-pointer"
				@click="emit('seek', marker.time)"
			>
				<!-- Frame thumbnail or placeholder -->
				<img
					v-if="previewUrls[marker.id]"
					:src="previewUrls[marker.id]"
					:alt="`Frame at ${formatTime(marker.time)}`"
					class="w-full h-full object-cover"
				/>
				<div
					v-else
					class="w-full h-full flex items-center justify-center"
				>
					<svg class="w-6 h-6 animate-spin text-neutral-600" fill="none" viewBox="0 0 24 24">
						<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
						<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
					</svg>
				</div>

				<!-- Index badge -->
				<span class="absolute top-1 left-1 bg-black/60 text-white text-[10px] px-1 rounded font-mono">
					{{ index + 1 }}
				</span>

				<!-- Timestamp overlay -->
				<div class="absolute bottom-0 left-0 right-0 bg-black/60 text-[10px] text-neutral-200 px-1 py-0.5 font-mono truncate opacity-0 group-hover:opacity-100 transition-opacity">
					{{ formatTime(marker.time) }}
				</div>

				<!-- Remove button -->
				<button
					type="button"
					class="absolute top-1 right-1 w-5 h-5 rounded-full bg-red-600 text-white text-xs flex items-center justify-center opacity-0 group-hover:opacity-100 transition-opacity"
					title="Remove marker"
					@click.stop="emit('remove', marker.id)"
				>×</button>
			</div>
		</div>
	</div>
</template>
