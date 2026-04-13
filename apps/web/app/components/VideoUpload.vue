<script setup lang="ts">
import { ref } from 'vue'

const VIDEO_TYPES = ['video/mp4', 'video/quicktime', 'video/webm', 'video/x-msvideo', 'video/x-matroska']
const VIDEO_EXT = ['.mp4', '.mov', '.webm', '.avi', '.mkv']
const IMAGE_TYPES = ['image/jpeg', 'image/jpg', 'image/png', 'image/webp', 'image/heic']
const IMAGE_EXT = ['.jpg', '.jpeg', '.png', '.webp', '.heic']
const ALL_EXT = [...VIDEO_EXT, ...IMAGE_EXT]

const emit = defineEmits<{
	/** Single video file uploaded */
	uploaded: [file: File]
	/** One or more image files uploaded */
	uploadedImages: [files: File[]]
}>()

const isDragging = ref(false)
const validationError = ref<string | null>(null)
const fileInputRef = ref<HTMLInputElement | null>(null)

function isVideo(file: File): boolean {
	return VIDEO_TYPES.includes(file.type) || VIDEO_EXT.some(ext => file.name.toLowerCase().endsWith(ext))
}

function isImage(file: File): boolean {
	return IMAGE_TYPES.includes(file.type) || IMAGE_EXT.some(ext => file.name.toLowerCase().endsWith(ext))
}

function handleFiles(files: File[]): void {
	validationError.value = null
	const invalid = files.filter(f => !isVideo(f) && !isImage(f))
	if (invalid.length) {
		validationError.value = `Unsupported format. Accepted: ${ALL_EXT.join(', ')}`
		return
	}
	const images = files.filter(f => isImage(f))
	const videos = files.filter(f => isVideo(f))

	if (images.length > 0) {
		emit('uploadedImages', images)
	} else if (videos.length > 0) {
		// Only take the first video (multi-video not supported).
		emit('uploaded', videos[0]!)
	}
}

function openPicker(): void {
	fileInputRef.value?.click()
}

function onDrop(e: DragEvent): void {
	isDragging.value = false
	const files = Array.from(e.dataTransfer?.files ?? [])
	if (files.length) handleFiles(files)
}

function onInput(e: Event): void {
	const input = e.target as HTMLInputElement
	const files = Array.from(input.files ?? [])
	input.value = ''
	if (files.length) handleFiles(files)
}
</script>

<template>
	<div
		class="flex flex-col items-center justify-center gap-4 w-full"
		@dragover.prevent="isDragging = true"
		@dragleave.prevent="isDragging = false"
		@drop.prevent="onDrop"
	>
		<input
			ref="fileInputRef"
			type="file"
			class="sr-only"
			:accept="ALL_EXT.join(',')"
			multiple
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
			<span class="text-xs text-[var(--color-text-muted)] mt-1">Videos: {{ VIDEO_EXT.join(', ') }}</span>
			<span class="text-xs text-[var(--color-text-muted)]">Photos: {{ IMAGE_EXT.join(', ') }}</span>
		</button>

		<p v-if="validationError" class="text-sm text-[var(--color-danger)]">{{ validationError }}</p>
	</div>
</template>
