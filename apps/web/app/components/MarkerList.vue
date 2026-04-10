<script setup lang="ts">
import type { Marker } from '~/composables/useMarkers'

const props = defineProps<{
	markers: Marker[]
}>()

const emit = defineEmits<{
	seek: [time: number]
	remove: [id: string]
}>()

function formatTime(t: number): string {
	const h = Math.floor(t / 3600)
	const m = Math.floor((t % 3600) / 60)
	const s = Math.floor(t % 60)
	const ms = Math.floor((t % 1) * 1000)
	return `${h > 0 ? `${h}:` : ''}${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${String(ms).padStart(3, '0')}`
}
</script>

<template>
	<div class="flex flex-col gap-2 w-full">
		<h3 class="text-sm font-semibold text-[var(--color-text-muted)] uppercase tracking-wider px-1">
			Markers ({{ markers.length }})
		</h3>

		<p v-if="markers.length === 0" class="text-sm text-[var(--color-text-muted)] px-1">
			No markers yet. Click on the timeline or press <kbd class="px-1 py-0.5 rounded bg-[var(--color-surface-overlay)] font-mono text-xs">M</kbd>.
		</p>

		<ul v-else class="flex flex-col gap-1">
			<li
				v-for="(marker, index) in markers"
				:key="marker.id"
				class="flex items-center justify-between gap-2 px-3 py-2 rounded-lg bg-[var(--color-surface-raised)] border border-[var(--color-border)] group"
			>
				<button
					class="flex items-center gap-2 text-left flex-1 hover:text-[var(--color-accent)] transition-colors"
					@click="emit('seek', marker.time)"
				>
					<span class="text-xs text-[var(--color-text-muted)] w-5 text-right">{{ index + 1 }}</span>
					<span class="font-mono text-sm">{{ formatTime(marker.time) }}</span>
				</button>

				<button
					class="w-6 h-6 flex items-center justify-center rounded opacity-0 group-hover:opacity-100 hover:bg-[var(--color-danger)] hover:text-white transition-all text-[var(--color-text-muted)]"
					title="Remove marker"
					@click="emit('remove', marker.id)"
				>
					<svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
					</svg>
				</button>
			</li>
		</ul>
	</div>
</template>
