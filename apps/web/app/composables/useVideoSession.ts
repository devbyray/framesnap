import { ref } from 'vue'
import type { Ref } from 'vue'

export interface VideoMeta {
	sessionId: string
	duration: number
	width: number
	height: number
}

export interface UseVideoSession {
	session: Ref<VideoMeta | null>
	isUploading: Ref<boolean>
	uploadError: Ref<string | null>
	upload: (file: File) => Promise<void>
	reset: () => void
}

export function useVideoSession(): UseVideoSession {
	const config = useRuntimeConfig()
	const session = ref<VideoMeta | null>(null)
	const isUploading = ref(false)
	const uploadError = ref<string | null>(null)

	async function upload(file: File): Promise<void> {
		isUploading.value = true
		uploadError.value = null

		const formData = new FormData()
		formData.append('file', file)

		try {
			const response = await fetch(`${config.public.apiBase}/api/upload`, {
				method: 'POST',
				body: formData,
			})

			if (!response.ok) {
				const text = await response.text()
				throw new Error(text || `Upload failed with status ${response.status}`)
			}

			const data = await response.json() as VideoMeta
			session.value = data
		} catch (err) {
			uploadError.value = err instanceof Error ? err.message : 'Unknown upload error'
			// Do NOT re-throw — error state is communicated via uploadError ref.
		} finally {
			isUploading.value = false
		}
	}

	async function reset(): Promise<void> {
		if (session.value) {
			const sid = session.value.sessionId
			// Fire-and-forget cleanup
			fetch(`${config.public.apiBase}/api/session/${sid}`, { method: 'DELETE' }).catch(() => {})
		}
		session.value = null
		uploadError.value = null
	}

	return { session, isUploading, uploadError, upload, reset }
}
