import { ref } from 'vue'
import type { ProcessingOptions } from './useImageOptions'

export interface PhotoItem {
	id: string
	/** Blob URL for preview (client-side only) or server URL */
	previewUrl: string
	/** Server-assigned ID after upload */
	serverId?: string
	width?: number
	height?: number
	/** 'uploaded' = user uploaded file; 'frame' = extracted from video */
	source: 'uploaded' | 'frame'
	/** Video timestamp in seconds (only for 'frame' source) */
	timestamp?: number
	/** Original filename for display */
	name: string
}

export function usePhotoEdit() {
	const photos = ref<PhotoItem[]>([])
	const isUploading = ref(false)
	const uploadError = ref<string | null>(null)
	const isExporting = ref(false)

	async function uploadPhotos(sessionId: string, files: File[]): Promise<void> {
		isUploading.value = true
		uploadError.value = null
		try {
			const form = new FormData()
			for (const file of files) {
				form.append('file', file)
			}
			const result = await $fetch<{ photos: { id: string; url: string; width: number; height: number }[] }>(
				`/api/session/${sessionId}/photos`,
				{ method: 'POST', body: form },
			)
			for (let i = 0; i < files.length; i++) {
				const serverPhoto = result.photos[i]
				if (!serverPhoto) continue
				photos.value.push({
					id: serverPhoto.id,
					previewUrl: URL.createObjectURL(files[i]!),
					serverId: serverPhoto.id,
					width: serverPhoto.width,
					height: serverPhoto.height,
					source: 'uploaded',
					name: files[i]!.name,
				})
			}
		} catch (e: unknown) {
			uploadError.value = e instanceof Error ? e.message : 'Upload failed'
		} finally {
			isUploading.value = false
		}
	}

	function addFramePhoto(timestamp: number, previewUrl: string): void {
		const id = `frame-${timestamp.toFixed(3)}`
		// Avoid duplicates.
		if (photos.value.some(p => p.id === id)) return
		photos.value.push({
			id,
			previewUrl,
			source: 'frame',
			timestamp,
			name: `Frame ${formatTime(timestamp)}`,
		})
	}

	async function removePhoto(sessionId: string, photo: PhotoItem): Promise<void> {
		if (photo.source === 'uploaded' && photo.serverId) {
			try {
				await $fetch(`/api/session/${sessionId}/photos/${photo.serverId}`, {
					method: 'DELETE',
				})
			} catch {
				// Best effort — still remove from UI.
			}
		}
		if (photo.previewUrl.startsWith('blob:')) {
			URL.revokeObjectURL(photo.previewUrl)
		}
		photos.value = photos.value.filter(p => p.id !== photo.id)
	}

	async function exportPhotos(sessionId: string, opts: ProcessingOptions): Promise<void> {
		isExporting.value = true
		try {
			const photoIds = photos.value
				.filter(p => p.source === 'uploaded' && p.serverId)
				.map(p => p.serverId!)
			const timestamps = photos.value
				.filter(p => p.source === 'frame' && p.timestamp !== undefined)
				.map(p => p.timestamp!)

			const blob = await $fetch<Blob>(`/api/session/${sessionId}/export-photos`, {
				method: 'POST',
				body: { photoIds, timestamps, processing: opts },
				responseType: 'blob',
			})

			const url = URL.createObjectURL(blob)
			const a = document.createElement('a')
			a.href = url
			a.download = 'framesnap-photos.zip'
			a.click()
			URL.revokeObjectURL(url)
		} finally {
			isExporting.value = false
		}
	}

	function clearAll(sessionId: string): void {
		for (const p of photos.value) {
			if (p.previewUrl.startsWith('blob:')) URL.revokeObjectURL(p.previewUrl)
			if (p.source === 'uploaded' && p.serverId) {
				// Fire-and-forget cleanup.
				$fetch(`/api/session/${sessionId}/photos/${p.serverId}`, { method: 'DELETE' }).catch(() => {})
			}
		}
		photos.value = []
	}

	return {
		photos,
		isUploading,
		uploadError,
		isExporting,
		uploadPhotos,
		addFramePhoto,
		removePhoto,
		exportPhotos,
		clearAll,
	}
}

function formatTime(secs: number): string {
	const m = Math.floor(secs / 60)
	const s = Math.floor(secs % 60)
	return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
}
