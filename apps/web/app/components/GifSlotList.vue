<script setup lang="ts">
import { computed, ref } from 'vue'
import { zipSync } from 'fflate'
import { MAX_GIF_DURATION } from '~/composables/useGif'
import type { GifSlot } from '~/composables/useGifSlots'

const props = defineProps<{
	slots: GifSlot[]
	videoDuration: number
}>()

const emit = defineEmits<{
	'add-from-playhead': []
	'remove': [id: string]
	'update': [id: string, start: number, end: number]
	'generate': [id: string]
	'generate-all': []
}>()

const anyGenerating = computed(() => props.slots.some((s) => s.isGenerating))
const generatedSlots = computed(() => props.slots.filter((s) => s.gifUrl))
const isZipping = ref(false)

function formatMinSec(secs: number): string {
	const m = Math.floor(secs / 60)
	const s = (secs % 60).toFixed(1)
	return `${String(m).padStart(2, '0')}:${s.padStart(4, '0')}`
}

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

function slotDuration(slot: GifSlot): number {
	return slot.end - slot.start
}

function onStartChange(slot: GifSlot, e: Event): void {
	const v = parseMinSec((e.target as HTMLInputElement).value)
	if (isNaN(v)) return
	const newStart = Math.max(0, Math.min(v, slot.end - 0.1))
	emit('update', slot.id, newStart, slot.end)
}

function onEndChange(slot: GifSlot, e: Event): void {
	const v = parseMinSec((e.target as HTMLInputElement).value)
	if (isNaN(v)) return
	const newEnd = Math.max(slot.start + 0.1, Math.min(v, props.videoDuration))
	const maxEnd = Math.min(newEnd, slot.start + MAX_GIF_DURATION)
	emit('update', slot.id, slot.start, maxEnd)
}

async function downloadAllAsZip(): Promise<void> {
	const ready = generatedSlots.value
	if (ready.length < 2) return
	isZipping.value = true
	try {
		const files: Record<string, Uint8Array> = {}
		for (const [i, slot] of ready.entries()) {
			if (!slot.gifData) continue
			const name = `gif-clip-${String(i + 1).padStart(2, '0')}_${formatMinSec(slot.start).replace(':', 'm')}s.gif`
			files[name] = slot.gifData
		}
		const zipped = zipSync(files, { level: 0 }) // level 0: store-only (GIFs are already compressed)
		const url = URL.createObjectURL(new Blob([zipped], { type: 'application/zip' }))
		const a = document.createElement('a')
		a.href = url
		a.download = 'gif-clips.zip'
		a.click()
		URL.revokeObjectURL(url)
	} finally {
		isZipping.value = false
	}
}
</script>

<template>
	<div class="flex flex-col gap-3">
		<!-- Slot list header -->
		<div class="flex items-center justify-between">
			<p class="text-xs font-medium text-[var(--color-text-secondary)]">
				GIF Clips<span v-if="slots.length" class="ml-1 opacity-60">({{ slots.length }})</span>
			</p>
			<button
				class="flex items-center gap-1 px-2 py-1 rounded-lg border border-teal-500/40 bg-teal-500/10 text-teal-400 text-xs font-medium hover:bg-teal-500/20 transition-colors cursor-pointer"
				@click="emit('add-from-playhead')"
			>
				+ Add from playhead
			</button>
		</div>

		<!-- Empty state -->
		<p v-if="slots.length === 0" class="text-xs text-[var(--color-text-muted)] text-center py-4">
			Seek to a position and click <strong>+ Add from playhead</strong> to create a GIF clip (max {{ MAX_GIF_DURATION }}s)
		</p>

		<!-- Slot cards -->
		<div
			v-for="(slot, index) in slots"
			:key="slot.id"
			class="flex flex-col gap-2 p-3 rounded-lg border border-[var(--color-border)] bg-[var(--color-surface)]"
		>
			<!-- Card header -->
			<div class="flex items-center gap-2">
				<span class="text-xs font-medium text-[var(--color-text-secondary)]">Clip {{ index + 1 }}</span>
				<span
					class="text-[10px] px-1.5 py-0.5 rounded-full font-medium"
					:class="
						slotDuration(slot) >= MAX_GIF_DURATION - 0.05
							? 'bg-amber-400/10 text-amber-400'
							: 'bg-teal-400/10 text-teal-400'
					"
				>{{ slotDuration(slot).toFixed(1) }}s</span>
				<button
					class="ml-auto text-[var(--color-text-muted)] hover:text-red-400 transition-colors text-xs cursor-pointer"
					title="Remove clip"
					@click="emit('remove', slot.id)"
				>✕</button>
			</div>

			<!-- Time range inputs -->
			<div class="grid grid-cols-2 gap-2">
				<label class="flex flex-col gap-1">
					<span class="text-[10px] text-[var(--color-text-muted)] uppercase tracking-wide">Start</span>
					<input
						type="text"
						:value="formatMinSec(slot.start)"
						placeholder="MM:SS.t"
						class="w-full px-2 py-1.5 rounded-lg bg-[var(--color-surface-overlay)] border border-[var(--color-border)] text-xs text-[var(--color-text-primary)] focus:outline-none focus:border-teal-500 font-mono"
						@change="(e) => onStartChange(slot, e)"
					/>
				</label>
				<label class="flex flex-col gap-1">
					<span class="text-[10px] text-[var(--color-text-muted)] uppercase tracking-wide">End</span>
					<input
						type="text"
						:value="formatMinSec(slot.end)"
						placeholder="MM:SS.t"
						class="w-full px-2 py-1.5 rounded-lg bg-[var(--color-surface-overlay)] border border-[var(--color-border)] text-xs text-[var(--color-text-primary)] focus:outline-none focus:border-teal-500 font-mono"
						@change="(e) => onEndChange(slot, e)"
					/>
				</label>
			</div>

			<!-- GIF preview -->
			<img
				v-if="slot.gifUrl"
				:src="slot.gifUrl"
				class="rounded border border-[var(--color-border)] w-full"
				alt="GIF preview"
			/>

			<p v-if="slot.error" class="text-xs text-red-400 bg-red-400/10 rounded px-2 py-1">{{ slot.error }}</p>

			<!-- Action row -->
			<div class="flex gap-2">
				<button
					class="flex-1 flex items-center justify-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium transition-colors"
					:class="
						slot.isGenerating
							? 'bg-[var(--color-surface-overlay)] text-[var(--color-text-muted)] cursor-not-allowed'
							: 'bg-teal-600 hover:bg-teal-500 text-white cursor-pointer'
					"
					:disabled="slot.isGenerating"
					@click="emit('generate', slot.id)"
				>
					<svg v-if="slot.isGenerating" class="w-3 h-3 animate-spin shrink-0" fill="none" viewBox="0 0 24 24">
						<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
						<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
					</svg>
					<span>{{ slot.isGenerating ? 'Generating…' : slot.gifUrl ? '↺ Regenerate' : 'Generate' }}</span>
				</button>
				<a
					v-if="slot.gifUrl"
					:href="slot.gifUrl"
					download="animation.gif"
					class="flex items-center justify-center gap-1 px-3 py-1.5 rounded-lg bg-[var(--color-surface-overlay)] hover:bg-[var(--color-surface-hover)] border border-[var(--color-border)] text-xs text-[var(--color-text-secondary)] transition-colors"
					title="Download GIF"
				>
					<svg class="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
					</svg>
				</a>
			</div>
		</div>

		<!-- Generate All button (only when multiple slots exist) -->
		<!-- Regeneration notice — shown when session was loaded from DB and GIFs aren't cached -->
		<p
			v-if="slots.length > 0 && slots.every((s) => !s.gifUrl && !s.isGenerating)"
			class="text-xs text-amber-400 bg-amber-400/10 border border-amber-400/20 rounded-lg px-3 py-2"
		>
			GIFs need to be regenerated after reopening a session.
		</p>

		<!-- Download All as ZIP (only when 2+ GIFs are ready) -->
		<button
			v-if="generatedSlots.length >= 2"
			class="w-full flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg font-medium text-sm transition-colors border"
			:class="
				isZipping
					? 'border-[var(--color-border)] bg-[var(--color-surface-overlay)] text-[var(--color-text-muted)] cursor-not-allowed'
					: 'border-teal-500/50 bg-teal-500/10 hover:bg-teal-500/20 text-teal-400 cursor-pointer'
			"
			:disabled="isZipping"
			@click="downloadAllAsZip"
		>
			<svg v-if="isZipping" class="w-4 h-4 animate-spin shrink-0" fill="none" viewBox="0 0 24 24">
				<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
				<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
			</svg>
			<svg v-else class="w-4 h-4 shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
				<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
			</svg>
			<span>{{ isZipping ? 'Zipping…' : `Download All as ZIP (${generatedSlots.length})` }}</span>
		</button>
	</div>
</template>
