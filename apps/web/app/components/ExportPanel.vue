<script setup lang="ts">
const props = defineProps<{
	markerCount: number
	isExporting: boolean
	exportError: string | null
}>()

const emit = defineEmits<{
	export: []
}>()
</script>

<template>
	<div class="flex flex-col gap-3 w-full">
		<h3 class="text-sm font-semibold text-[var(--color-text-muted)] uppercase tracking-wider px-1">
			Export
		</h3>

		<p class="text-sm text-[var(--color-text-muted)] px-1">
			{{ props.markerCount }} frame{{ props.markerCount !== 1 ? 's' : '' }} ready to export.
		</p>

		<button
			:disabled="props.markerCount === 0 || props.isExporting"
			class="flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg font-medium text-sm transition-colors disabled:opacity-40 disabled:cursor-not-allowed"
			:class="props.isExporting ? 'bg-[var(--color-surface-overlay)] text-[var(--color-text-muted)]' : 'bg-[var(--color-accent)] hover:bg-[var(--color-accent-hover)] text-white'"
			@click="emit('export')"
		>
			<svg v-if="props.isExporting" class="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
				<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
				<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
			</svg>
			<svg v-else class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
				<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a2 2 0 002 2h12a2 2 0 002-2v-1M8 12l4 4m0 0l4-4m-4 4V4" />
			</svg>
			{{ props.isExporting ? 'Exporting…' : 'Export as PNG (ZIP)' }}
		</button>

		<p v-if="props.exportError" class="text-sm text-[var(--color-danger)] px-1">{{ props.exportError }}</p>
	</div>
</template>
