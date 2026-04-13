<script setup lang="ts">
import { ref } from 'vue'
import type { usePhotoEdit } from '~/composables/usePhotoEdit'
import type { useImageOptions } from '~/composables/useImageOptions'

type PhotoEdit = ReturnType<typeof usePhotoEdit>
type ImageOptions = ReturnType<typeof useImageOptions>

const props = defineProps<{
	photoEdit: PhotoEdit
	imageOptions: ImageOptions
	sessionId: string | null
	/** Current video time — used for "add current frame" button */
	currentTime: number
	/** Object URL preview of the current video frame */
	framePreviewUrl?: string | null
}>()

const fileInputRef = ref<HTMLInputElement | null>(null)
const isDragOver = ref(false)

function onPickFiles() {
	fileInputRef.value?.click()
}

async function onFilesSelected(e: Event) {
	const files = Array.from((e.target as HTMLInputElement).files ?? [])
	if (!props.sessionId || !files.length) return
	await props.photoEdit.uploadPhotos(props.sessionId, files)
	if (fileInputRef.value) fileInputRef.value.value = ''
}

function onDragOver(e: DragEvent) {
	e.preventDefault()
	isDragOver.value = true
}

function onDragLeave() {
	isDragOver.value = false
}

async function onDrop(e: DragEvent) {
	e.preventDefault()
	isDragOver.value = false
	const files = Array.from(e.dataTransfer?.files ?? []).filter(f => f.type.startsWith('image/'))
	if (!props.sessionId || !files.length) return
	await props.photoEdit.uploadPhotos(props.sessionId, files)
}

function onAddCurrentFrame() {
	if (props.framePreviewUrl) {
		props.photoEdit.addFramePhoto(props.currentTime, props.framePreviewUrl)
	}
}

async function onExport() {
	if (!props.sessionId) return
	await props.photoEdit.exportPhotos(props.sessionId, props.imageOptions.toProcessingOptions())
}

async function onRemove(photo: ReturnType<typeof usePhotoEdit>['photos']['value'][number]) {
	if (!props.sessionId) return
	await props.photoEdit.removePhoto(props.sessionId, photo)
}
</script>

<template>
	<div class="flex flex-col gap-4">
		<!-- Drop zone -->
		<div
			class="border-2 border-dashed rounded-lg p-6 text-center transition-colors cursor-pointer"
			:class="isDragOver
				? 'border-teal-400 bg-teal-900/20'
				: 'border-neutral-600 hover:border-neutral-500'"
			@click="onPickFiles"
			@dragover="onDragOver"
			@dragleave="onDragLeave"
			@drop="onDrop"
		>
			<input
				ref="fileInputRef"
				type="file"
				accept="image/*"
				multiple
				class="hidden"
				@change="onFilesSelected"
			/>
			<p class="text-sm text-neutral-400">
				<span class="text-teal-400 font-medium">Click to upload</span> or drag &amp; drop
			</p>
			<p class="text-xs text-neutral-500 mt-1">JPG, PNG, WEBP — up to 50 MB each</p>
			<p v-if="photoEdit.isUploading.value" class="text-xs text-teal-400 mt-2 animate-pulse">
				Uploading…
			</p>
			<p v-if="photoEdit.uploadError.value" class="text-xs text-red-400 mt-2">
				{{ photoEdit.uploadError.value }}
			</p>
		</div>

		<!-- Add current frame button -->
		<button
			type="button"
			class="flex items-center gap-2 px-3 py-2 rounded bg-neutral-700 hover:bg-neutral-600 text-sm text-neutral-200 transition-colors disabled:opacity-50"
			:disabled="!sessionId || !framePreviewUrl"
			@click="onAddCurrentFrame"
		>
			<span>📸</span> Add current frame
		</button>

		<!-- Photo grid -->
		<div v-if="photoEdit.photos.value.length > 0" class="flex flex-col gap-2">
			<div class="flex items-center justify-between">
				<span class="text-xs text-neutral-400">{{ photoEdit.photos.value.length }} photo(s)</span>
				<button
					v-if="sessionId"
					type="button"
					class="text-xs text-red-400 hover:text-red-300 transition-colors"
					@click="photoEdit.clearAll(sessionId!)"
				>
					Clear all
				</button>
			</div>

			<div class="grid grid-cols-3 gap-2">
				<div
					v-for="photo in photoEdit.photos.value"
					:key="photo.id"
					class="relative group rounded overflow-hidden bg-neutral-800 aspect-square"
				>
					<img
						:src="photo.previewUrl"
						:alt="photo.name"
						class="w-full h-full object-cover"
					/>
					<!-- Source badge -->
					<span
						class="absolute top-1 left-1 text-[10px] px-1 rounded"
						:class="photo.source === 'frame' ? 'bg-teal-700 text-teal-100' : 'bg-neutral-700 text-neutral-300'"
					>{{ photo.source === 'frame' ? '🎬' : '📷' }}</span>
					<!-- Remove button -->
					<button
						type="button"
						class="absolute top-1 right-1 w-5 h-5 rounded-full bg-red-600 text-white text-xs flex items-center justify-center opacity-0 group-hover:opacity-100 transition-opacity"
						@click="onRemove(photo)"
					>×</button>
					<!-- Name tooltip -->
					<div class="absolute bottom-0 left-0 right-0 bg-black/60 text-[10px] text-neutral-300 px-1 py-0.5 truncate opacity-0 group-hover:opacity-100 transition-opacity">
						{{ photo.name }}
					</div>
				</div>
			</div>
		</div>

		<!-- Empty state -->
		<p v-else class="text-xs text-neutral-500 text-center py-2">
			No photos added yet. Upload images or add frames from the video.
		</p>

		<!-- Export button -->
		<button
			type="button"
			class="w-full py-2 px-4 rounded bg-teal-600 hover:bg-teal-500 text-white text-sm font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
			:disabled="!sessionId || photoEdit.photos.value.length === 0 || photoEdit.isExporting.value"
			@click="onExport"
		>
			{{ photoEdit.isExporting.value ? 'Exporting…' : `Export ${photoEdit.photos.value.length} Photo(s) as ZIP` }}
		</button>
	</div>
</template>
