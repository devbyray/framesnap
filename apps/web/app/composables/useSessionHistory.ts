import { ref } from 'vue'
import type { Ref } from 'vue'

export interface SessionItem {
	sessionId: string
	duration: number
	width: number
	height: number
	createdAt: number
	isPhotoOnly: boolean
	thumbnailUrl: string | null
}

export interface UseSessionHistory {
	sessions: Ref<SessionItem[]>
	loading: Ref<boolean>
	error: Ref<string | null>
	loadSessions: () => Promise<void>
}

export function useSessionHistory(): UseSessionHistory {
	const config = useRuntimeConfig()
	const sessions = ref<SessionItem[]>([])
	const loading = ref(false)
	const error = ref<string | null>(null)

	async function loadSessions(): Promise<void> {
		loading.value = true
		error.value = null
		try {
			const data = await $fetch<SessionItem[]>(`${config.public.apiBase}/api/sessions`)
			sessions.value = data
		} catch (err) {
			error.value = err instanceof Error ? err.message : 'Failed to load sessions'
		} finally {
			loading.value = false
		}
	}

	return { sessions, loading, error, loadSessions }
}
