import { ref } from 'vue'

export function usePhotoSession() {
	const config = useRuntimeConfig()
	const isCreating = ref(false)
	const error = ref<string | null>(null)

	async function createPhotoSession(): Promise<string | null> {
		isCreating.value = true
		error.value = null
		try {
			const result = await $fetch<{ session_id: string }>(
				`${config.public.apiBase}/api/photo-session`,
				{ method: 'POST' },
			)
			return result.session_id
		} catch (e: unknown) {
			error.value = e instanceof Error ? e.message : 'Failed to create session'
			return null
		} finally {
			isCreating.value = false
		}
	}

	async function uploadPhotosToSession(sessionId: string, files: File[]): Promise<boolean> {
		try {
			const form = new FormData()
			for (const file of files) {
				form.append('file', file)
			}
			await $fetch(`${config.public.apiBase}/api/session/${sessionId}/photos`, {
				method: 'POST',
				body: form,
			})
			return true
		} catch (e: unknown) {
			error.value = e instanceof Error ? e.message : 'Failed to upload photos'
			return false
		}
	}

	return { isCreating, error, createPhotoSession, uploadPhotosToSession }
}
