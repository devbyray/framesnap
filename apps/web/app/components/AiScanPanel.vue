<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useAiScan } from '~/composables/useAiScan'
import { useSettings } from '~/composables/useSettings'

const props = defineProps<{
	sessionId: string
	/** Controls whether accepted proposals create markers or GIF slots. */
	scanMode?: 'photo' | 'gif'
}>()

const emit = defineEmits<{
	(e: 'addMarker', timestamp: number): void
	(e: 'seekTo', timestamp: number): void
	(e: 'addGifSlot', payload: { start: number; end: number }): void
}>()

const { isScanning, scanError, proposals, aiAvailable, scanProgress, samplingMode, checkAiStatus, loadProposals, startScan, acceptProposal, rejectProposal, acceptAll, acceptTop, deselectAll, clearProposals } = useAiScan()
const { fetchSettings } = useSettings()

const audienceContext = ref('')

const PRESETS = ['Car', 'Travel', 'Sports', 'Nature', 'Food', 'Product']

onMounted(async () => {
	checkAiStatus()
	const s = await fetchSettings()
	if (s?.aiAudienceContext) audienceContext.value = s.aiAudienceContext
	loadProposals(props.sessionId)
})

async function runScan() {
	startScan(props.sessionId, audienceContext.value)
}

function applyPreset(preset: string) {
	audienceContext.value = audienceContext.value === preset ? '' : preset
}

function formatTime(secs: number): string {
	const m = Math.floor(secs / 60)
	const s = Math.floor(secs % 60)
	return `${m}:${s.toString().padStart(2, '0')}`
}

function scoreColor(score: number): string {
	if (score >= 8) return 'text-green-400 bg-green-400/10'
	if (score >= 5) return 'text-yellow-400 bg-yellow-400/10'
	return 'text-red-400 bg-red-400/10'
}

const GIF_HALF_WINDOW = 1.5

function confirmProposals() {
	const accepted = proposals.value.filter((p) => p.accepted)
	for (const p of accepted) {
		if (props.scanMode === 'gif') {
			emit('addGifSlot', {
				start: Math.max(0, p.timestamp - GIF_HALF_WINDOW),
				end: p.timestamp + GIF_HALF_WINDOW,
			})
		} else {
			emit('addMarker', p.timestamp)
		}
	}
	clearProposals()
}
</script>

<template>
	<div class="flex flex-col gap-3">
		<!-- Section header — always visible -->
		<div class="flex items-center gap-2">
			<span class="text-sm">🤖</span>
			<p class="text-sm font-semibold text-[var(--color-text-primary)]">AI Smart Scan</p>
			<!-- Live status dot -->
			<span
				v-if="aiAvailable === true"
				class="ml-auto w-2 h-2 rounded-full bg-green-400 flex-shrink-0"
				title="Ollama connected"
			/>
			<span
				v-else-if="aiAvailable === false"
				class="ml-auto w-2 h-2 rounded-full bg-red-400 flex-shrink-0"
				title="Ollama not connected"
			/>
			<span
				v-else
				class="ml-auto w-2 h-2 rounded-full bg-yellow-400 animate-pulse flex-shrink-0"
				title="Checking…"
			/>
		</div>

		<!-- Unavailable state — always shown as a clear card, not hidden -->
		<div
			v-if="aiAvailable === false"
			class="flex flex-col gap-2 p-3 rounded-lg border border-[var(--color-border)] bg-[var(--color-surface)]"
		>
			<p class="text-xs text-[var(--color-text-secondary)]">
				Let AI analyse your video and suggest the best frames to capture.
			</p>
			<p class="text-xs text-[var(--color-text-muted)]">
				Requires <strong class="text-[var(--color-text-secondary)]">Ollama</strong> running locally with a vision model (e.g. <code class="font-mono">gemma4:e4b</code>).
			</p>
			<NuxtLink
				to="/settings"
				class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-purple-600/20 border border-purple-600/40 text-purple-300 text-xs font-medium hover:bg-purple-600/30 transition-colors"
			>
				⚙ Configure Ollama
			</NuxtLink>
		</div>

		<!-- Available state -->
		<template v-else-if="aiAvailable === true">
			<!-- Sampling mode selector -->
			<div class="flex flex-col gap-1.5">
				<label class="text-xs text-[var(--color-text-muted)]">Video type</label>
				<div class="flex gap-1">
					<button
						v-for="option in [
							{ value: 'auto', label: 'Auto' },
							{ value: 'continuous', label: 'Continuous / B-roll' },
							{ value: 'edited', label: 'Edited / Has cuts' },
						]"
						:key="option.value"
						class="flex-1 px-2 py-1 rounded-lg text-xs border transition-colors cursor-pointer"
						:class="samplingMode === option.value
							? 'bg-purple-600/30 border-purple-500/60 text-purple-200'
							: 'border-[var(--color-border)] text-[var(--color-text-muted)] hover:border-purple-500/40 hover:text-[var(--color-text-secondary)]'"
						@click="samplingMode = option.value as 'auto' | 'continuous' | 'edited'"
					>{{ option.label }}</button>
				</div>
			</div>

			<!-- Audience context -->
			<div class="flex flex-col gap-1.5">
				<label class="text-xs text-[var(--color-text-muted)]">Audience / content type</label>
				<div class="flex flex-wrap gap-1">
					<button
						v-for="preset in PRESETS"
						:key="preset"
						class="px-2 py-0.5 rounded-full text-xs border transition-colors cursor-pointer"
						:class="audienceContext === preset
							? 'bg-purple-600/30 border-purple-500/60 text-purple-200'
							: 'border-[var(--color-border)] text-[var(--color-text-muted)] hover:border-purple-500/40 hover:text-[var(--color-text-secondary)]'"
						@click="applyPreset(preset)"
					>{{ preset }}</button>
				</div>
				<input
					v-model="audienceContext"
					type="text"
					placeholder="Or describe your audience…"
					class="w-full px-2 py-1.5 rounded-lg bg-[var(--color-surface)] border border-[var(--color-border)] text-xs text-[var(--color-text)] placeholder-[var(--color-text-muted)] focus:outline-none focus:border-purple-500/60"
				/>
			</div>

			<!-- Scan button -->
			<button
				class="flex items-center gap-2 px-3 py-2 rounded-lg text-xs font-medium transition-colors"
				:class="isScanning
					? 'bg-[var(--color-surface-overlay)] text-[var(--color-text-muted)] cursor-not-allowed'
					: 'bg-purple-600/20 text-purple-300 hover:bg-purple-600/30 border border-purple-600/40 cursor-pointer'"
				:disabled="isScanning"
				@click="runScan"
			>
				<svg v-if="isScanning" class="w-3 h-3 animate-spin flex-shrink-0" fill="none" viewBox="0 0 24 24">
					<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
					<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
				</svg>
				<span v-else>✨</span>
				<span v-if="isScanning && scanProgress">
					Analysing frame {{ scanProgress.current }}/{{ scanProgress.total }}…
				</span>
				<span v-else-if="isScanning">Preparing scan…</span>
				<span v-else>Scan for best frames</span>
			</button>

			<p v-if="scanError" class="text-xs text-red-400">{{ scanError }}</p>
		</template>

		<!-- Loading state (null = checking) -->
		<p v-else class="text-xs text-[var(--color-text-muted)] italic">Checking Ollama…</p>

		<!-- Proposals panel -->
		<div v-if="proposals.length > 0" class="flex flex-col gap-3">
			<div class="flex items-center justify-between">
				<p class="text-xs font-medium text-[var(--color-text-secondary)]">
					{{ proposals.filter(p => p.accepted).length }} / {{ proposals.length }} selected
				</p>
				<div class="flex gap-1">
					<button class="px-2 py-1 rounded text-xs text-[var(--color-text-muted)] hover:text-[var(--color-text)] transition-colors cursor-pointer" @click="acceptAll">All</button>
					<button class="px-2 py-1 rounded text-xs text-[var(--color-text-muted)] hover:text-[var(--color-text)] transition-colors cursor-pointer" @click="acceptTop(5)">Top 5</button>
					<button class="px-2 py-1 rounded text-xs text-[var(--color-text-muted)] hover:text-[var(--color-text)] transition-colors cursor-pointer" @click="deselectAll">Clear</button>
				</div>
			</div>

			<div class="flex flex-col gap-2 max-h-80 overflow-y-auto pr-1">
				<div
					v-for="p in proposals"
					:key="p.id"
					class="flex gap-2 p-2 rounded-lg border transition-colors"
					:class="p.accepted
						? 'border-purple-500/50 bg-purple-500/10'
						: 'border-[var(--color-border)] bg-[var(--color-surface)] opacity-60'"
				>
					<img
						v-if="p.thumbnailUrl"
						:src="p.thumbnailUrl"
						:alt="`Frame at ${formatTime(p.timestamp)}`"
						class="w-16 h-10 object-cover rounded flex-shrink-0 bg-black cursor-pointer"
						@click="emit('seekTo', p.timestamp)"
					/>
					<div class="flex flex-col gap-0.5 min-w-0 flex-1">
						<div class="flex items-center gap-2">
							<span class="text-xs font-mono text-[var(--color-text-muted)]">{{ formatTime(p.timestamp) }}</span>
							<span class="text-xs font-bold px-1.5 py-0.5 rounded" :class="scoreColor(p.score)">{{ p.score }}/10</span>
						</div>
						<p class="text-xs text-[var(--color-text-secondary)] truncate">{{ p.description }}</p>
						<!-- Action buttons -->
						<div class="flex gap-1 mt-1">
							<button
								class="flex items-center gap-1 px-2 py-0.5 rounded text-[10px] font-medium transition-colors cursor-pointer"
								:class="p.accepted
									? 'bg-purple-600/30 text-purple-200 hover:bg-purple-600/20'
									: 'bg-[var(--color-surface-overlay)] text-[var(--color-text-muted)] hover:text-purple-300'"
								@click="p.accepted ? rejectProposal(p.id) : acceptProposal(p.id)"
							>
								{{ p.accepted ? '✓ Selected' : '+ Select' }}
							</button>
							<button
								class="flex items-center gap-1 px-2 py-0.5 rounded text-[10px] text-[var(--color-text-muted)] hover:text-teal-300 transition-colors bg-[var(--color-surface-overlay)] cursor-pointer"
								title="Jump to frame"
								@click="emit('seekTo', p.timestamp)"
							>
								▶ Jump
							</button>
						</div>
					</div>
				</div>
			</div>

			<button
				class="w-full py-2 rounded-lg bg-purple-600 text-white text-xs font-medium hover:bg-purple-500 transition-colors disabled:opacity-50 disabled:cursor-not-allowed cursor-pointer"
				:disabled="proposals.filter(p => p.accepted).length === 0"
				@click="confirmProposals"
			>
				{{ scanMode === 'gif'
					? `Add ${proposals.filter(p => p.accepted).length} GIF slots`
					: `Add ${proposals.filter(p => p.accepted).length} markers`
				}}
			</button>
		</div>
	</div>
</template>
