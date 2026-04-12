<script setup lang="ts">
import { GIF_QUALITY_PRESETS, MAX_GIF_DURATION } from '~/composables/useGif'
import type { GifQuality } from '~/composables/useGif'

const props = defineProps<{
	quality: GifQuality
	isGenerating: boolean
	gifUrl: string | null
	error: string | null
	rangeSelected: boolean
	rangeDuration: number
	start: number
	end: number
	videoDuration: number
}>()

const emit = defineEmits<{
	'update:quality': [value: GifQuality]
	'update:start': [value: number]
	'update:end': [value: number]
	generate: []
}>()

/** Format seconds as MM:SS (e.g. 65.3 → "01:05") */
function formatMinSec(secs: number): string {
	const m = Math.floor(secs / 60)
	const s = Math.floor(secs % 60)
	return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
}

/** Parse "MM:SS" or plain seconds string into a number. */
function parseMinSec(str: string): number {
	const parts = str.trim().split(':')
	if (parts.length === 2) {
		const m = parseInt(parts[0], 10)
		const s = parseFloat(parts[1])
		if (!isNaN(m) && !isNaN(s)) return m * 60 + s
	}
	const v = parseFloat(str)
	return isNaN(v) ? 0 : v
}

/** Clamp and emit a new start value from the text input. */
function onStartInput(e: Event): void {
	const v = parseMinSec((e.target as HTMLInputElement).value)
	if (isNaN(v)) return
	const clamped = Math.max(0, Math.min(v, props.end - 0.1))
	emit('update:start', clamped)
	// If the new start pushes the range beyond MAX_GIF_DURATION, pull end in.
	if (props.end - clamped > MAX_GIF_DURATION) {
		emit('update:end', clamped + MAX_GIF_DURATION)
	}
}

/** Clamp and emit a new end value from the text input. */
function onEndInput(e: Event): void {
	const v = parseMinSec((e.target as HTMLInputElement).value)
	if (isNaN(v)) return
	const clamped = Math.min(
		props.videoDuration,
		Math.max(v, props.start + 0.1)
	)
	// Enforce max duration.
	const maxEnd = Math.min(clamped, props.start + MAX_GIF_DURATION)
	emit('update:end', maxEnd)
}
</script>

<template>
	<div class="flex flex-col gap-4">
		<!-- Start / End time inputs -->
		<div v-if="rangeSelected">
			<p class="text-xs font-medium text-[var(--color-text-secondary)] mb-2">Range</p>
			<div class="grid grid-cols-2 gap-2">
				<label class="flex flex-col gap-1">
					<span class="text-[10px] text-[var(--color-text-muted)] uppercase tracking-wide">Start</span>
					<input
						type="text"
						:value="formatMinSec(start)"
						placeholder="MM:SS"
						class="w-full px-2 py-1.5 rounded-lg bg-[var(--color-surface-overlay)] border border-[var(--color-border)] text-sm text-[var(--color-text-primary)] focus:outline-none focus:border-teal-500 font-mono"
						@change="onStartInput"
					/>
				</label>
				<label class="flex flex-col gap-1">
					<span class="text-[10px] text-[var(--color-text-muted)] uppercase tracking-wide">End</span>
					<input
						type="text"
						:value="formatMinSec(end)"
						placeholder="MM:SS"
						class="w-full px-2 py-1.5 rounded-lg bg-[var(--color-surface-overlay)] border border-[var(--color-border)] text-sm text-[var(--color-text-primary)] focus:outline-none focus:border-teal-500 font-mono"
						@change="onEndInput"
					/>
				</label>
			</div>
			<p class="text-[10px] text-[var(--color-text-muted)] mt-1">
				Duration: <span class="font-medium" :class="rangeDuration >= MAX_GIF_DURATION - 0.05 ? 'text-amber-400' : 'text-teal-400'">{{ rangeDuration.toFixed(1) }}s</span>
				<span class="opacity-60"> / max {{ MAX_GIF_DURATION }}s</span>
			</p>
		</div>

		<!-- Quality -->
		<div>
			<p class="text-xs font-medium text-[var(--color-text-secondary)] mb-2">Quality</p>
			<div class="flex flex-col gap-1.5">
				<button
					v-for="preset in GIF_QUALITY_PRESETS"
					:key="preset.id"
					class="flex items-center justify-between px-3 py-2 rounded-lg border text-sm transition-colors"
					:class="
						quality === preset.id
							? 'border-teal-500 bg-teal-500/10 text-teal-400'
							: 'border-[var(--color-border)] text-[var(--color-text-secondary)] hover:border-[var(--color-border-hover)]'
					"
					@click="emit('update:quality', preset.id)"
				>
					<span class="font-medium">{{ preset.label }}</span>
					<span class="text-xs opacity-75">{{ preset.description }}</span>
				</button>
			</div>
		</div>

		<!-- Generate button -->
		<button
			class="w-full flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg font-medium text-sm transition-colors"
			:class="
				rangeSelected && !isGenerating
					? 'bg-teal-600 hover:bg-teal-500 text-white'
					: 'bg-[var(--color-surface-overlay)] text-[var(--color-text-muted)] cursor-not-allowed'
			"
			:disabled="!rangeSelected || isGenerating"
			@click="emit('generate')"
		>
			<svg v-if="isGenerating" class="w-4 h-4 animate-spin shrink-0" fill="none" viewBox="0 0 24 24">
				<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
				<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
			</svg>
			<span>{{ isGenerating ? 'Generating…' : 'Generate GIF' }}</span>
		</button>

		<!-- Error -->
		<p v-if="error" class="text-xs text-red-400 bg-red-400/10 rounded-lg px-3 py-2">{{ error }}</p>

		<!-- Download / preview -->
		<div v-if="gifUrl" class="flex flex-col gap-2">
			<img :src="gifUrl" class="rounded-lg border border-[var(--color-border)] w-full" alt="Generated GIF preview" />
			<a
				:href="gifUrl"
				download="animation.gif"
				class="w-full flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg bg-[var(--color-surface-overlay)] hover:bg-[var(--color-surface-hover)] border border-[var(--color-border)] text-sm text-[var(--color-text-secondary)] transition-colors"
			>
				<svg class="w-4 h-4 shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
					<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
				</svg>
				Download GIF
			</a>
		</div>

		<p v-if="!rangeSelected" class="text-xs text-[var(--color-text-muted)] text-center">
			Click the timeline to select a range (max 10s)
		</p>
	</div>
</template>

