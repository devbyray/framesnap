<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useSettings } from '~/composables/useSettings'

const { fetchSettings, saveSettings } = useSettings()

const ollamaUrl = ref('http://localhost:11434')
const ollamaModel = ref('gemma4:e4b')
const ollamaTimeout = ref(60)
const aiAudienceContext = ref('')

const wmType = ref<'text' | 'image' | null>(null)
const wmText = ref('')
const wmColor = ref('#ffffff')
const wmBgColor = ref('#000000')
const wmFontSize = ref(24)
const wmTextOpacity = ref(85)
const wmBgOpacity = ref(40)
const wmImageOpacity = ref(100)
const wmPosition = ref('bottom-right')
const wmMargin = ref(10)
const wmImageSize = ref(15)
const wmLocked = ref(false)

const aiStatus = ref<{ available: boolean; model: string; modelAvailable: boolean } | null>(null)
const isTestingConnection = ref(false)
const isSaving = ref(false)
const saveSuccess = ref(false)

onMounted(async () => {
	const s = await fetchSettings()
	if (!s) return
	ollamaUrl.value = s.ollamaUrl
	ollamaModel.value = s.ollamaModel
	ollamaTimeout.value = s.ollamaTimeoutSecs
	aiAudienceContext.value = s.aiAudienceContext ?? ''
	const wm = s.watermark
	wmType.value = wm.type
	wmText.value = wm.text ?? ''
	wmColor.value = wm.color ?? '#ffffff'
	wmBgColor.value = wm.bgColor ?? '#000000'
	wmFontSize.value = wm.fontSize ?? 24
	wmTextOpacity.value = wm.textOpacity ?? 85
	wmBgOpacity.value = wm.bgOpacity ?? 40
	wmImageOpacity.value = wm.imageOpacity ?? 100
	wmPosition.value = wm.position ?? 'bottom-right'
	wmMargin.value = wm.margin ?? 10
	wmImageSize.value = wm.imageSize ?? 15
	wmLocked.value = wm.locked
})

async function testConnection() {
	isTestingConnection.value = true
	aiStatus.value = null
	try {
		const result = await $fetch<{ available: boolean; model: string; modelAvailable: boolean }>('/api/ai/status')
		aiStatus.value = result
	} catch {
		aiStatus.value = { available: false, model: ollamaModel.value, modelAvailable: false }
	} finally {
		isTestingConnection.value = false
	}
}

async function save() {
	isSaving.value = true
	saveSuccess.value = false
	const ok = await saveSettings({
		ollamaUrl: ollamaUrl.value,
		ollamaModel: ollamaModel.value,
		ollamaTimeoutSecs: ollamaTimeout.value,
		aiAudienceContext: aiAudienceContext.value,
		watermark: {
			type: wmType.value,
			text: wmText.value || null,
			color: wmColor.value,
			bgColor: wmBgColor.value,
			fontSize: wmFontSize.value,
			textOpacity: wmTextOpacity.value,
			bgOpacity: wmBgOpacity.value,
			imageOpacity: wmImageOpacity.value,
			position: wmPosition.value,
			margin: wmMargin.value,
			imageSize: wmImageSize.value,
			locked: wmLocked.value,
		},
	})
	isSaving.value = false
	if (ok) {
		saveSuccess.value = true
		setTimeout(() => (saveSuccess.value = false), 2500)
	}
}
</script>

<template>
	<main class="min-h-screen bg-[var(--color-bg)] text-[var(--color-text)] p-6">
		<div class="max-w-2xl mx-auto flex flex-col gap-8">
			<!-- Header -->
			<div class="flex items-center gap-4">
				<NuxtLink to="/" class="text-[var(--color-text-muted)] hover:text-[var(--color-text)] transition-colors">
					← Back
				</NuxtLink>
				<h1 class="text-xl font-semibold text-[var(--color-text-primary)]">Settings</h1>
			</div>

			<!-- Ollama / AI section -->
			<section class="flex flex-col gap-4 p-5 rounded-xl bg-[var(--color-surface)] border border-[var(--color-border)]">
				<h2 class="text-sm font-semibold text-[var(--color-text-primary)]">🤖 Ollama / AI Configuration</h2>
				<p class="text-xs text-[var(--color-text-muted)]">
					Configure your Ollama server URL and the vision model used for AI Smart Scan.
					Ollama must be running locally or on your network.
				</p>

				<div class="flex flex-col gap-3">
					<label class="flex flex-col gap-1">
						<span class="text-xs font-medium text-[var(--color-text-secondary)]">Server URL</span>
						<input
							v-model="ollamaUrl"
							type="url"
							placeholder="http://localhost:11434"
							class="px-3 py-2 rounded-lg bg-[var(--color-input-bg)] border border-[var(--color-border)] text-sm text-[var(--color-text)] focus:outline-none focus:border-[var(--color-accent)]"
						/>
						<span class="text-xs text-[var(--color-text-muted)]">
							Running via Docker?
							Use <code class="font-mono text-purple-300">http://host.docker.internal:11434</code>
							to reach Ollama on your host machine.
						</span>
					</label>

					<label class="flex flex-col gap-1">
						<span class="text-xs font-medium text-[var(--color-text-secondary)]">Model name</span>
						<input
							v-model="ollamaModel"
							type="text"
							placeholder="gemma4:e4b"
							class="px-3 py-2 rounded-lg bg-[var(--color-input-bg)] border border-[var(--color-border)] text-sm text-[var(--color-text)] focus:outline-none focus:border-[var(--color-accent)]"
						/>
						<span class="text-xs text-[var(--color-text-muted)]">Must be a vision-capable model (e.g. gemma4:e4b, llava, bakllava)</span>
					</label>

					<label class="flex flex-col gap-1">
						<span class="text-xs font-medium text-[var(--color-text-secondary)]">Timeout (seconds)</span>
						<input
							v-model.number="ollamaTimeout"
							type="number"
							min="10"
							max="300"
							class="px-3 py-2 rounded-lg bg-[var(--color-input-bg)] border border-[var(--color-border)] text-sm text-[var(--color-text)] focus:outline-none focus:border-[var(--color-accent)] w-32"
						/>
					</label>

					<label class="flex flex-col gap-1">
						<span class="text-xs font-medium text-[var(--color-text-secondary)]">Default audience / content type</span>
						<textarea
							v-model="aiAudienceContext"
							rows="2"
							placeholder="e.g. car enthusiasts wanting dynamic action shots, travel blog readers, sports fans…"
							class="px-3 py-2 rounded-lg bg-[var(--color-input-bg)] border border-[var(--color-border)] text-sm text-[var(--color-text)] placeholder-[var(--color-text-muted)] focus:outline-none focus:border-[var(--color-accent)] resize-none"
						/>
						<span class="text-xs text-[var(--color-text-muted)]">
							Pre-fills the audience context in AI Smart Scan. Leave blank for a generic assessment.
						</span>
					</label>
				</div>

				<!-- Test connection -->
				<div class="flex items-center gap-3">
					<button
						class="px-4 py-2 rounded-lg bg-[var(--color-accent)] text-white text-xs font-medium hover:opacity-90 transition-opacity disabled:opacity-50"
						:disabled="isTestingConnection"
						@click="testConnection"
					>
						<span v-if="isTestingConnection">Testing…</span>
						<span v-else>Test Connection</span>
					</button>

					<div v-if="aiStatus" class="flex items-center gap-2 text-xs">
						<template v-if="aiStatus.available">
							<span class="text-green-400">✓ Ollama reachable</span>
							<span v-if="aiStatus.modelAvailable" class="text-green-400">· {{ aiStatus.model }} available</span>
							<span v-else class="text-yellow-400">· {{ aiStatus.model }} not found (run: ollama pull {{ aiStatus.model }})</span>
						</template>
						<span v-else class="text-red-400">✗ Ollama not reachable at {{ ollamaUrl }}</span>
					</div>
				</div>
			</section>

			<!-- Watermark defaults -->
			<section class="flex flex-col gap-4 p-5 rounded-xl bg-[var(--color-surface)] border border-[var(--color-border)]">
				<h2 class="text-sm font-semibold text-[var(--color-text-primary)]">🏷 Default Watermark</h2>
				<p class="text-xs text-[var(--color-text-muted)]">
					These settings are pre-loaded whenever you open the editor. Leave blank to start with no watermark.
				</p>

				<!-- Type -->
				<div class="flex gap-2">
					<button
						v-for="opt in [{ v: null, label: 'None' }, { v: 'text', label: 'Text' }, { v: 'image', label: 'Image' }]"
						:key="String(opt.v)"
						class="px-3 py-1.5 rounded-lg text-xs font-medium border transition-colors"
						:class="wmType === opt.v
							? 'bg-[var(--color-accent)] border-[var(--color-accent)] text-white'
							: 'border-[var(--color-border)] text-[var(--color-text-muted)] hover:border-[var(--color-accent)]'"
						@click="wmType = opt.v as typeof wmType"
					>
						{{ opt.label }}
					</button>
				</div>

				<template v-if="wmType === 'text'">
					<div class="grid grid-cols-2 gap-3">
						<label class="flex flex-col gap-1 col-span-2">
							<span class="text-xs font-medium text-[var(--color-text-secondary)]">Watermark text</span>
							<input v-model="wmText" type="text" placeholder="© Your Brand" class="px-3 py-2 rounded-lg bg-[var(--color-input-bg)] border border-[var(--color-border)] text-sm focus:outline-none focus:border-[var(--color-accent)]" />
						</label>
						<label class="flex flex-col gap-1">
							<span class="text-xs font-medium text-[var(--color-text-secondary)]">Text color</span>
							<input v-model="wmColor" type="color" class="h-9 w-full rounded-lg border border-[var(--color-border)] bg-transparent cursor-pointer" />
						</label>
						<label class="flex flex-col gap-1">
							<span class="text-xs font-medium text-[var(--color-text-secondary)]">Font size</span>
							<input v-model.number="wmFontSize" type="number" min="8" max="200" class="px-3 py-2 rounded-lg bg-[var(--color-input-bg)] border border-[var(--color-border)] text-sm focus:outline-none" />
						</label>
						<label class="flex flex-col gap-1">
							<span class="text-xs font-medium text-[var(--color-text-secondary)]">Text opacity %</span>
							<input v-model.number="wmTextOpacity" type="range" min="0" max="100" class="w-full" />
							<span class="text-xs text-[var(--color-text-muted)]">{{ wmTextOpacity }}%</span>
						</label>
						<label class="flex flex-col gap-1">
							<span class="text-xs font-medium text-[var(--color-text-secondary)]">Background color</span>
							<input v-model="wmBgColor" type="color" class="h-9 w-full rounded-lg border border-[var(--color-border)] bg-transparent cursor-pointer" />
						</label>
						<label class="flex flex-col gap-1">
							<span class="text-xs font-medium text-[var(--color-text-secondary)]">Background opacity %</span>
							<input v-model.number="wmBgOpacity" type="range" min="0" max="100" class="w-full" />
							<span class="text-xs text-[var(--color-text-muted)]">{{ wmBgOpacity }}%</span>
						</label>
					</div>
				</template>

				<template v-if="wmType === 'image'">
					<label class="flex flex-col gap-1">
						<span class="text-xs font-medium text-[var(--color-text-secondary)]">Image opacity %</span>
						<input v-model.number="wmImageOpacity" type="range" min="0" max="100" class="w-full" />
						<span class="text-xs text-[var(--color-text-muted)]">{{ wmImageOpacity }}%</span>
					</label>
					<label class="flex flex-col gap-1">
						<span class="text-xs font-medium text-[var(--color-text-secondary)]">Image size %</span>
						<input v-model.number="wmImageSize" type="range" min="2" max="50" class="w-full" />
						<span class="text-xs text-[var(--color-text-muted)]">{{ wmImageSize }}%</span>
					</label>
				</template>

				<template v-if="wmType !== null">
					<div class="grid grid-cols-2 gap-3">
						<label class="flex flex-col gap-1">
							<span class="text-xs font-medium text-[var(--color-text-secondary)]">Position</span>
							<select v-model="wmPosition" class="px-3 py-2 rounded-lg bg-[var(--color-input-bg)] border border-[var(--color-border)] text-sm focus:outline-none">
								<option value="top-left">Top left</option>
								<option value="top-center">Top center</option>
								<option value="top-right">Top right</option>
								<option value="center-left">Center left</option>
								<option value="center">Center</option>
								<option value="center-right">Center right</option>
								<option value="bottom-left">Bottom left</option>
								<option value="bottom-center">Bottom center</option>
								<option value="bottom-right">Bottom right</option>
							</select>
						</label>
						<label class="flex flex-col gap-1">
							<span class="text-xs font-medium text-[var(--color-text-secondary)]">Margin (px)</span>
							<input v-model.number="wmMargin" type="number" min="0" max="200" class="px-3 py-2 rounded-lg bg-[var(--color-input-bg)] border border-[var(--color-border)] text-sm focus:outline-none" />
						</label>
					</div>

					<label class="flex items-center gap-2 text-xs text-[var(--color-text-secondary)] cursor-pointer">
						<input v-model="wmLocked" type="checkbox" class="rounded" />
						Lock watermark (users cannot disable it)
					</label>
				</template>
			</section>

			<!-- Save button -->
			<div class="flex items-center gap-3">
				<button
					class="px-6 py-2.5 rounded-xl bg-[var(--color-accent)] text-white text-sm font-medium hover:opacity-90 transition-opacity disabled:opacity-50"
					:disabled="isSaving"
					@click="save"
				>
					<span v-if="isSaving">Saving…</span>
					<span v-else>Save Settings</span>
				</button>
				<span v-if="saveSuccess" class="text-xs text-green-400 animate-pulse">✓ Saved</span>
			</div>
		</div>
	</main>
</template>
