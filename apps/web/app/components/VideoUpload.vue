<script setup lang="ts">
import { ref } from 'vue'

const ACCEPTED_TYPES = ['video/mp4', 'video/quicktime', 'video/webm', 'video/x-msvideo', 'video/x-matroska']
const ACCEPTED_EXT = ['.mp4', '.mov', '.webm', '.avi', '.mkv']

const emit = defineEmits<{
	uploaded: [file: File]
}>()

const isDragging = ref(false)
const validationError = ref<string | null>(null)
const fileInputRef = ref<HTMLInputElement | null>(null)

function validate(file: File): boolean {
	validationError.value = null
	if (!ACCEPTED_TYPES.includes(file.type) && !ACCEPTED_EXT.some((ext) => file.name.toLowerCase().endsWith(ext))) {
		validationError.value = `Unsupported format. Accepted: ${ACCEPTED_EXT.join(', ')}`
		return false
	}
	return true
}

function handleFile(file: File): void {
	if (validate(file)) emit('uploaded', file)
}

function openPicker(): void {
	fileInputRef.value?.click()
}

function onDrop(e: DragEvent): void {
	isDragging.value = false
	const file = e.dataTransfer?.files[0]
	if (file) handleFile(file)
}

function onInput(e: Event): void {
	const input = e.target as HTMLInputElement
	const file = input.files?.[0]
	// Reset so the same file can be selected again without needing to pick a different one first
	input.value = ''
	if (file) handleFile(file)
}
</script>

<template>
	<div
		class="flex flex-col items-center justify-center gap-4 w-full"
		@dragover.prevent="isDragging = true"
		@dragleave.prevent="isDragging = false"
		@drop.prevent="onDrop"
	>
		<!-- Hidden file input — triggered programmatically to avoid first-click issues
		     with the implicit label→input association pattern -->
		<input
			ref="fileInputRef"
			type="file"
			class="sr-only"
			:accept="ACCEPTED_EXT.join(',')"
			@change="onInput"
		/>

		<button
			type="button"
			:class="[
				'flex flex-col items-center justify-center w-full max-w-xl h-48 rounded-xl border-2 border-dashed cursor-pointer transition-colors',
				isDragging
					? 'border-[var(--color-accent)] bg-[var(--color-surface-overlay)]'
					: 'border-[var(--color-border)] bg-[var(--color-surface-raised)] hover:border-[var(--color-accent-hover)]',
			]"
			@click="openPicker"
		>
			<svg class="w-10 h-10 mb-2 text-[var(--color-text-muted)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
				<path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M15 10l4.553-2.276A1 1 0 0121 8.72v6.56a1 1 0 01-1.447.894L15 14M3 8a2 2 0 012-2h10a2 2 0 012 2v8a2 2 0 01-2 2H5a2 2 0 01-2-2V8z" />
			</svg>
			<span class="text-sm text-[var(--color-text-muted)]">
				<span class="text-[var(--color-accent)] font-medium">Click to upload</span> or drag & drop
			</span>
			<span class="text-xs text-[var(--color-text-muted)] mt-1">{{ ACCEPTED_EXT.join(', ') }}</span>
		</button>

		<p v-if="validationError" class="text-sm text-[var(--color-danger)]">{{ validationError }}</p>
	</div>
</template>
