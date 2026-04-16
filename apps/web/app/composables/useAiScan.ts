import { ref, computed } from 'vue'
import { useRuntimeConfig } from '#imports'

export interface ScanProposal {
	id: string
	timestamp: number
	score: number
	description: string
	thumbnailUrl: string
	accepted: boolean
}

export interface ScanProgress {
	current: number
	total: number
}

export function useAiScan() {
	const config = useRuntimeConfig()
	const apiBase = (config.public.apiBase as string) || ''

	const isScanning = ref(false)
	const scanError = ref<string | null>(null)
	const proposals = ref<ScanProposal[]>([])
	const aiAvailable = ref<boolean | null>(null)
	const scanProgress = ref<ScanProgress | null>(null)
	const samplingMode = ref<'auto' | 'continuous' | 'edited'>('auto')

	async function checkAiStatus(): Promise<boolean> {
		try {
			const res = await $fetch<{ available: boolean; modelAvailable: boolean }>('/api/ai/status')
			aiAvailable.value = res.available && res.modelAvailable
		} catch {
			aiAvailable.value = false
		}
		return aiAvailable.value ?? false
	}

	/** Load previously saved proposals from the backend DB. */
	async function loadProposals(sessionId: string): Promise<void> {
		try {
			const rows = await $fetch<Array<Omit<ScanProposal, 'thumbnailUrl'>>>(
				`/api/session/${sessionId}/proposals`,
			)
			if (rows.length === 0) return
			// Reconstruct thumbnailUrl from the frame endpoint (tmp scan files may be gone).
			proposals.value = rows.map((r) => ({
				...r,
				thumbnailUrl: `${apiBase}/api/frame/${sessionId}?t=${r.timestamp}`,
			}))
		} catch {
			// Non-fatal — proposals simply stay empty
		}
	}

	/** Persist current proposals to the backend DB. */
	async function saveProposals(sessionId: string): Promise<void> {
		if (proposals.value.length === 0) return
		try {
			await $fetch(`/api/session/${sessionId}/proposals`, {
				method: 'PUT',
				body: { proposals: proposals.value },
			})
		} catch {
			// Non-fatal
		}
	}

	function startScan(sessionId: string, audienceContext?: string): void {
		if (isScanning.value) return

		isScanning.value = true
		scanError.value = null
		proposals.value = []
		scanProgress.value = null

		const params = new URLSearchParams({ sessionId })
		if (audienceContext?.trim()) params.set('audienceContext', audienceContext.trim())
		params.set('samplingMode', samplingMode.value)

		const es = new EventSource(`/api/ai/scan/stream?${params.toString()}`)

		es.addEventListener('start', (e: MessageEvent) => {
			const data = JSON.parse(e.data) as { total: number }
			scanProgress.value = { current: 0, total: data.total }
		})

		es.addEventListener('frame', (e: MessageEvent) => {
			const data = JSON.parse(e.data) as {
				index: number
				total: number
				result: Omit<ScanProposal, 'accepted'>
			}
			scanProgress.value = { current: data.index, total: data.total }
			proposals.value.push({ ...data.result, accepted: data.result.score >= 7 })
		})

		es.addEventListener('skip', (e: MessageEvent) => {
			const data = JSON.parse(e.data) as { index: number; total: number }
			scanProgress.value = { current: data.index, total: data.total }
		})

		es.addEventListener('complete', () => {
			proposals.value.sort((a, b) => b.score - a.score)
			es.close()
			isScanning.value = false
			scanProgress.value = null
			saveProposals(sessionId)
		})

		es.addEventListener('scan_error', (e: MessageEvent) => {
			const data = JSON.parse(e.data) as { error: string }
			scanError.value = data.error || 'AI scan failed'
			es.close()
			isScanning.value = false
			scanProgress.value = null
		})

		// Connection-level error (network failure, server crash, etc.)
		es.onerror = () => {
			if (!isScanning.value) return // already finished via complete/scan_error
			scanError.value = 'Connection lost during scan'
			es.close()
			isScanning.value = false
			scanProgress.value = null
		}
	}

	function acceptProposal(id: string) {
		const p = proposals.value.find((p) => p.id === id)
		if (p) p.accepted = true
	}

	function rejectProposal(id: string) {
		const p = proposals.value.find((p) => p.id === id)
		if (p) p.accepted = false
	}

	function acceptAll() {
		proposals.value.forEach((p) => (p.accepted = true))
	}

	function acceptTop(n: number) {
		const sorted = [...proposals.value].sort((a, b) => b.score - a.score)
		const topIds = new Set(sorted.slice(0, n).map((p) => p.id))
		proposals.value.forEach((p) => (p.accepted = topIds.has(p.id)))
	}

	function deselectAll() {
		proposals.value.forEach((p) => (p.accepted = false))
	}

	function clearProposals() {
		proposals.value = []
	}

	const acceptedProposals = computed(() => proposals.value.filter((p) => p.accepted))

	return {
		isScanning,
		scanError,
		proposals,
		aiAvailable,
		scanProgress,
		samplingMode,
		acceptedProposals,
		checkAiStatus,
		loadProposals,
		saveProposals,
		startScan,
		acceptProposal,
		rejectProposal,
		acceptAll,
		acceptTop,
		deselectAll,
		clearProposals,
	}
}
