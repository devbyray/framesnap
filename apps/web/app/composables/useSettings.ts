import { ref } from 'vue'

export interface DefaultWatermarkInfo {
	type: 'text' | 'image' | null
	text: string | null
	color: string | null
	fontSize: number | null
	position: string
	hasImage: boolean
}

export interface AppSettings {
	watermarkLocked: boolean
	defaultWatermark: DefaultWatermarkInfo | null
}

export function useSettings() {
	const settings = ref<AppSettings | null>(null)
	const isLoading = ref(false)
	const error = ref<string | null>(null)

	async function fetchSettings() {
		if (settings.value) return settings.value
		isLoading.value = true
		error.value = null
		try {
			const data = await $fetch<AppSettings>('/api/settings')
			settings.value = data
			return data
		} catch (e: unknown) {
			error.value = e instanceof Error ? e.message : 'Failed to load settings'
			return null
		} finally {
			isLoading.value = false
		}
	}

	return { settings, isLoading, error, fetchSettings }
}

