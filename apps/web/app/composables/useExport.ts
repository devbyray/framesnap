import { ref } from 'vue'
import type { Ref } from 'vue'
import type { ProcessingOptions } from './useImageOptions'

export interface UseExport {
	isExporting: Ref<boolean>
	exportError: Ref<string | null>
	exportFrames: (sessionId: string, timestamps: number[], processing?: ProcessingOptions) => Promise<void>
}

export function useExport(): UseExport {
	const config = useRuntimeConfig()
	const isExporting = ref(false)
	const exportError = ref<string | null>(null)

	async function exportFrames(
		sessionId: string,
		timestamps: number[],
		processing: ProcessingOptions = {},
	): Promise<void> {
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
				body: JSON.stringify({ timestamps, processing }),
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
		} finally {
			isExporting.value = false
		}
	}

	return { isExporting, exportError, exportFrames }
}
