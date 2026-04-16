import { ref } from 'vue'

export interface WatermarkDefaults {
	type: 'text' | 'image' | null
	text: string | null
	color: string | null
	bgColor: string | null
	fontSize: number | null
	textOpacity: number | null
	bgOpacity: number | null
	imageOpacity: number | null
	position: string | null
	margin: number | null
	imageSize: number | null
	locked: boolean
}

export interface AppSettings {
	ollamaUrl: string
	ollamaModel: string
	ollamaTimeoutSecs: number
	aiAudienceContext: string
	watermark: WatermarkDefaults
}

const DEFAULT_SETTINGS: AppSettings = {
	ollamaUrl: 'http://localhost:11434',
	ollamaModel: 'gemma4:e4b',
	ollamaTimeoutSecs: 60,
	aiAudienceContext: '',
	watermark: {
		type: null,
		text: null,
		color: null,
		bgColor: null,
		fontSize: null,
		textOpacity: null,
		bgOpacity: null,
		imageOpacity: null,
		position: null,
		margin: null,
		imageSize: null,
		locked: false,
	},
}

export function useSettings() {
	const settings = ref<AppSettings | null>(null)
	const isLoading = ref(false)
	const error = ref<string | null>(null)

	async function fetchSettings(): Promise<AppSettings | null> {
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

	async function saveSettings(updates: Partial<AppSettings>): Promise<boolean> {
		try {
			await $fetch('/api/settings', { method: 'PUT', body: updates })
			// Merge into local cache
			if (settings.value) {
				settings.value = { ...settings.value, ...updates }
			}
			return true
		} catch (e: unknown) {
			error.value = e instanceof Error ? e.message : 'Failed to save settings'
			return false
		}
	}

	return { settings, isLoading, error, fetchSettings, saveSettings, DEFAULT_SETTINGS }
}

