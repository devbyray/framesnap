import { ref } from 'vue'
import type { Ref } from 'vue'

export interface UseExport {
	isExporting: Ref<boolean>
	exportError: Ref<string | null>
	exportFrames: (sessionId: string, timestamps: number[]) => Promise<void>
}

export function useExport(): UseExport {
	const config = useRuntimeConfig()
	const isExporting = ref(false)
	const exportError = ref<string | null>(null)

	async function exportFrames(sessionId: string, timestamps: number[]): Promise<void> {
		if (timestamps.length === 0) {
			exportError.value = 'No markers to export'
			return
		}

		isExporting.value = true
		exportError.value = null

		try {
			const resp = await fetch(`${config.public.apiBase}/api/export/${sessionId}`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ timestamps }),
			})

			if (!resp.ok) {
				const text = await resp.text()
				throw new Error(text || `Export failed with status ${resp.status}`)
			}

			const blob = await resp.blob()
			const url = URL.createObjectURL(blob)
			const a = document.createElement('a')
			a.href = url
			a.download = 'frames.zip'
			a.click()
			URL.revokeObjectURL(url)
		} catch (err) {
			exportError.value = err instanceof Error ? err.message : 'Unknown export error'
			// Do NOT re-throw — error state is communicated via exportError ref.
		} finally {
			isExporting.value = false
		}
	}

	return { isExporting, exportError, exportFrames }
}
