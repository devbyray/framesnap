<script setup lang="ts">
import ImageOptionsPanel from '~/components/ImageOptionsPanel.vue'
import CropOverlay from '~/components/CropOverlay.vue'
import { useSettings } from '~/composables/useSettings'
import { useImageOptions } from '~/composables/useImageOptions'

const route = useRoute()
const router = useRouter()
const config = useRuntimeConfig()

const sessionId = computed(() => route.query.session as string | undefined)

onMounted(() => {
	if (!sessionId.value) router.replace('/')
	document.addEventListener('keydown', onGlobalKeyDown)
	fetchSettings().then((s) => {
		imageOptions = useImageOptions(s)
	})
})

onUnmounted(() => {
	document.removeEventListener('keydown', onGlobalKeyDown)
})

// ---- Mode toggle ----
type EditorMode = 'photo' | 'gif'
const mode = ref<EditorMode>('photo')

function switchMode(m: EditorMode): void {
	mode.value = m
}

// ---- Composables ----
const { markers, addMarker, removeMarker } = useMarkers()
const { currentTime, thumbnailStripUrl, isFetchingStrip, previewFrameUrl, isFetchingFrame, setCurrentTime, loadThumbnailStrip, loadFramePreview } = useTimeline()
const { isExporting, exportError, exportFrames } = useExport()
const { gifRange, quality, isGenerating, gifUrl, error: gifError, rangeDuration, setRange, clearRange, setQuality, generateGif } = useGif()
const { settings, fetchSettings } = useSettings()

// Image options depend on settings — initialised with null, replaced after fetch.
let imageOptions = useImageOptions(null)

// ---- Video ----
const duration = ref(0)
const videoNaturalWidth = ref(1920)
const videoNaturalHeight = ref(1080)

const videoSrc = computed(() =>
	sessionId.value ? `${config.public.apiBase}/api/stream/${sessionId.value}` : ''
)

const playerRef = ref<{ seek: (t: number) => void } | null>(null)
const videoWrapperRef = ref<HTMLElement | null>(null)

/** Arrow key scrubbing — ignored when typing in an input/textarea. */
function onGlobalKeyDown(e: KeyboardEvent): void {
	const tag = (e.target as HTMLElement).tagName.toLowerCase()
	if (tag === 'input' || tag === 'textarea') return
	if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return

	e.preventDefault()
	const step = e.shiftKey ? 1 : 5
	const delta = e.key === 'ArrowRight' ? step : -step
	const next = Math.max(0, Math.min(duration.value, currentTime.value + delta))
	onSeek(next)
}

async function onVideoLoaded(videoDuration: number): Promise<void> {
	duration.value = videoDuration
	if (sessionId.value) await loadThumbnailStrip(sessionId.value)
	// Capture natural dimensions from the video element for CropOverlay.
	const vid = videoWrapperRef.value?.querySelector('video') as HTMLVideoElement | null
	if (vid) {
		videoNaturalWidth.value = vid.videoWidth || 1920
		videoNaturalHeight.value = vid.videoHeight || 1080
	}
}

function onTimeUpdate(t: number): void {
	setCurrentTime(t)
}

async function onSeek(t: number): Promise<void> {
	playerRef.value?.seek(t)
	setCurrentTime(t)
	if (sessionId.value) await loadFramePreview(sessionId.value, t)
}

function onAddMarker(t: number): void {
	addMarker(t)
}

async function onExport(): Promise<void> {
	if (!sessionId.value) return
	await exportFrames(
		sessionId.value,
		markers.value.map((m) => m.time),
		imageOptions.toProcessingOptions(),
	)
}

// ---- GIF ----
function onGifStart(v: number): void {
	setRange(v, gifRange.value?.end ?? Math.min(duration.value, v + 5))
}

function onGifEnd(v: number): void {
	setRange(gifRange.value?.start ?? Math.max(0, v - 5), v)
}

async function onGenerateGif(): Promise<void> {
	if (!sessionId.value) return
	await generateGif(sessionId.value, imageOptions.toProcessingOptions())
}
</script>

<template>
	<main class="min-h-screen flex flex-col gap-6 p-6 max-w-7xl mx-auto">
		<!-- Header -->
		<header class="flex items-center justify-between">
			<NuxtLink to="/" class="flex items-center gap-2 text-[var(--color-text-muted)] hover:text-[var(--color-text-primary)] transition-colors text-sm">
				<svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
					<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7" />
				</svg>
				Upload another video
			</NuxtLink>
			<h1 class="text-lg font-semibold">Framesnap</h1>

			<!-- Mode toggle -->
			<div class="flex items-center gap-1 bg-[var(--color-surface-overlay)] rounded-lg p-1 border border-[var(--color-border)]">
				<button
					class="px-3 py-1.5 rounded text-sm font-medium transition-colors"
					:class="mode === 'photo' ? 'bg-[var(--color-accent)] text-white' : 'text-[var(--color-text-muted)] hover:text-[var(--color-text-secondary)]'"
					@click="switchMode('photo')"
				>
					📷 Photos
				</button>
				<button
					class="px-3 py-1.5 rounded text-sm font-medium transition-colors"
					:class="mode === 'gif' ? 'bg-teal-600 text-white' : 'text-[var(--color-text-muted)] hover:text-[var(--color-text-secondary)]'"
					@click="switchMode('gif')"
				>
					🎞 GIF
				</button>
			</div>
		</header>

		<!-- Main editor grid -->
		<div class="grid grid-cols-1 lg:grid-cols-[1fr_300px] gap-6">
			<!-- Left: player + timeline -->
			<div class="flex flex-col gap-4">
				<!-- Video wrapper — position:relative so CropOverlay can sit on top -->
				<div ref="videoWrapperRef" class="relative">
					<VideoPlayer
						ref="playerRef"
						:src="videoSrc"
						@timeupdate="onTimeUpdate"
						@loaded="onVideoLoaded"
					/>
					<CropOverlay
						v-if="imageOptions.cropEnabled.value"
						v-model="imageOptions.crop.value"
						:video-width="videoNaturalWidth"
						:video-height="videoNaturalHeight"
					/>
				</div>

				<Timeline
					:duration="duration"
					:current-time="currentTime"
					:markers="markers"
					:thumbnail-strip-url="thumbnailStripUrl"
					:is-fetching-strip="isFetchingStrip"
					:gif-mode="mode === 'gif'"
					:gif-start="gifRange?.start ?? null"
					:gif-end="gifRange?.end ?? null"
					@seek="onSeek"
					@add-marker="onAddMarker"
					@update:gif-start="onGifStart"
					@update:gif-end="onGifEnd"
				/>

				<!-- Frame preview (photo mode only) -->
				<div v-if="mode === 'photo' && (previewFrameUrl || isFetchingFrame)" class="flex flex-col gap-2">
					<p class="text-xs text-[var(--color-text-muted)]">Frame preview</p>
					<div class="rounded-lg overflow-hidden border border-[var(--color-border)] bg-black max-h-48 flex items-center justify-center">
						<img v-if="previewFrameUrl && !isFetchingFrame" :src="previewFrameUrl" class="max-h-48 object-contain" alt="Frame preview" />
						<svg v-else class="w-6 h-6 animate-spin text-[var(--color-text-muted)]" fill="none" viewBox="0 0 24 24">
							<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
							<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
						</svg>
					</div>
				</div>
			</div>

			<!-- Right: context-sensitive sidebar -->
			<aside class="flex flex-col gap-6">
				<!-- Photo mode sidebar -->
				<template v-if="mode === 'photo'">
					<MarkerList
						:markers="markers"
						@seek="(t) => onSeek(t)"
						@remove="removeMarker"
					/>
					<div class="border-t border-[var(--color-border)]" />
					<ExportPanel
						:marker-count="markers.length"
						:is-exporting="isExporting"
						:export-error="exportError"
						@export="onExport"
					/>
				</template>

				<!-- GIF mode sidebar -->
				<template v-else>
					<div>
						<p class="text-sm font-medium text-[var(--color-text-primary)] mb-1">Animated GIF</p>
						<p class="text-xs text-[var(--color-text-muted)]">Select up to 10 seconds on the timeline below</p>
					</div>
					<div class="border-t border-[var(--color-border)]" />
					<GifControls
						:quality="quality"
						:is-generating="isGenerating"
						:gif-url="gifUrl"
						:error="gifError"
						:range-selected="gifRange !== null"
						:range-duration="rangeDuration"
						:start="gifRange?.start ?? 0"
						:end="gifRange?.end ?? 0"
						:video-duration="duration"
						@update:quality="setQuality"
						@update:start="(v) => setRange(v, gifRange?.end ?? 0)"
						@update:end="(v) => setRange(gifRange?.start ?? 0, v)"
						@generate="onGenerateGif"
					/>
					<button
						v-if="gifRange !== null"
						class="text-xs text-[var(--color-text-muted)] hover:text-[var(--color-text-secondary)] transition-colors text-left"
						@click="clearRange"
					>
						✕ Clear selection
					</button>
				</template>

				<!-- Image options (crop/resolution/watermark) — always visible -->
				<div class="border-t border-[var(--color-border)]" />
				<div>
					<p class="text-sm font-semibold text-[var(--color-text-primary)] mb-3">Output Options</p>
					<ImageOptionsPanel :options="imageOptions" :session-id="sessionId ?? null" />
				</div>
			</aside>
		</div>
	</main>
</template>

const router = useRouter()
const config = useRuntimeConfig()

const sessionId = computed(() => route.query.session as string | undefined)

onMounted(() => {
	if (!sessionId.value) router.replace('/')
	document.addEventListener('keydown', onGlobalKeyDown)
})

onUnmounted(() => {
	document.removeEventListener('keydown', onGlobalKeyDown)
})

// ---- Mode toggle ----
type EditorMode = 'photo' | 'gif'
const mode = ref<EditorMode>('photo')

function switchMode(m: EditorMode): void {
	mode.value = m
}

// ---- Composables ----
const { markers, addMarker, removeMarker } = useMarkers()
const { currentTime, thumbnailStripUrl, isFetchingStrip, previewFrameUrl, isFetchingFrame, setCurrentTime, loadThumbnailStrip, loadFramePreview } = useTimeline()
const { isExporting, exportError, exportFrames } = useExport()
const { gifRange, quality, isGenerating, gifUrl, error: gifError, rangeDuration, setRange, clearRange, setQuality, generateGif } = useGif()

// ---- Video ----
const duration = ref(0)

const videoSrc = computed(() =>
	sessionId.value ? `${config.public.apiBase}/api/stream/${sessionId.value}` : ''
)

const playerRef = ref<{ seek: (t: number) => void } | null>(null)

/** Arrow key scrubbing — ignored when typing in an input/textarea. */
function onGlobalKeyDown(e: KeyboardEvent): void {
	const tag = (e.target as HTMLElement).tagName.toLowerCase()
	if (tag === 'input' || tag === 'textarea') return
	if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return

	e.preventDefault()
	const step = e.shiftKey ? 1 : 5
	const delta = e.key === 'ArrowRight' ? step : -step
	const next = Math.max(0, Math.min(duration.value, currentTime.value + delta))
	onSeek(next)
}

async function onVideoLoaded(videoDuration: number): Promise<void> {
	duration.value = videoDuration
	if (sessionId.value) await loadThumbnailStrip(sessionId.value)
}

function onTimeUpdate(t: number): void {
	setCurrentTime(t)
}

async function onSeek(t: number): Promise<void> {
	playerRef.value?.seek(t)
	setCurrentTime(t)
	if (sessionId.value) await loadFramePreview(sessionId.value, t)
}

function onAddMarker(t: number): void {
	addMarker(t)
}

async function onExport(): Promise<void> {
	if (!sessionId.value) return
	await exportFrames(sessionId.value, markers.value.map((m) => m.time))
}

// ---- GIF ----
function onGifStart(v: number): void {
	setRange(v, gifRange.value?.end ?? Math.min(duration.value, v + 5))
}

function onGifEnd(v: number): void {
	setRange(gifRange.value?.start ?? Math.max(0, v - 5), v)
}

async function onGenerateGif(): Promise<void> {
	if (!sessionId.value) return
	await generateGif(sessionId.value)
}
</script>

<template>
	<main class="min-h-screen flex flex-col gap-6 p-6 max-w-7xl mx-auto">
		<!-- Header -->
		<header class="flex items-center justify-between">
			<NuxtLink to="/" class="flex items-center gap-2 text-[var(--color-text-muted)] hover:text-[var(--color-text-primary)] transition-colors text-sm">
				<svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
					<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7" />
				</svg>
				Upload another video
			</NuxtLink>
			<h1 class="text-lg font-semibold">Framesnap</h1>

			<!-- Mode toggle -->
			<div class="flex items-center gap-1 bg-[var(--color-surface-overlay)] rounded-lg p-1 border border-[var(--color-border)]">
				<button
					class="px-3 py-1.5 rounded text-sm font-medium transition-colors"
					:class="mode === 'photo' ? 'bg-[var(--color-accent)] text-white' : 'text-[var(--color-text-muted)] hover:text-[var(--color-text-secondary)]'"
					@click="switchMode('photo')"
				>
					📷 Photos
				</button>
				<button
					class="px-3 py-1.5 rounded text-sm font-medium transition-colors"
					:class="mode === 'gif' ? 'bg-teal-600 text-white' : 'text-[var(--color-text-muted)] hover:text-[var(--color-text-secondary)]'"
					@click="switchMode('gif')"
				>
					🎞 GIF
				</button>
			</div>
		</header>

		<!-- Main editor grid -->
		<div class="grid grid-cols-1 lg:grid-cols-[1fr_280px] gap-6">
			<!-- Left: player + timeline -->
			<div class="flex flex-col gap-4">
				<VideoPlayer
					ref="playerRef"
					:src="videoSrc"
					@timeupdate="onTimeUpdate"
					@loaded="onVideoLoaded"
				/>

				<Timeline
					:duration="duration"
					:current-time="currentTime"
					:markers="markers"
					:thumbnail-strip-url="thumbnailStripUrl"
					:is-fetching-strip="isFetchingStrip"
					:gif-mode="mode === 'gif'"
					:gif-start="gifRange?.start ?? null"
					:gif-end="gifRange?.end ?? null"
					@seek="onSeek"
					@add-marker="onAddMarker"
					@update:gif-start="onGifStart"
					@update:gif-end="onGifEnd"
				/>

				<!-- Frame preview (photo mode only) -->
				<div v-if="mode === 'photo' && (previewFrameUrl || isFetchingFrame)" class="flex flex-col gap-2">
					<p class="text-xs text-[var(--color-text-muted)]">Frame preview</p>
					<div class="rounded-lg overflow-hidden border border-[var(--color-border)] bg-black max-h-48 flex items-center justify-center">
						<img v-if="previewFrameUrl && !isFetchingFrame" :src="previewFrameUrl" class="max-h-48 object-contain" alt="Frame preview" />
						<svg v-else class="w-6 h-6 animate-spin text-[var(--color-text-muted)]" fill="none" viewBox="0 0 24 24">
							<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
							<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
						</svg>
					</div>
				</div>
			</div>

			<!-- Right: context-sensitive sidebar -->
			<aside class="flex flex-col gap-6">
				<!-- Photo mode sidebar -->
				<template v-if="mode === 'photo'">
					<MarkerList
						:markers="markers"
						@seek="(t) => onSeek(t)"
						@remove="removeMarker"
					/>
					<div class="border-t border-[var(--color-border)]" />
					<ExportPanel
						:marker-count="markers.length"
						:is-exporting="isExporting"
						:export-error="exportError"
						@export="onExport"
					/>
				</template>

				<!-- GIF mode sidebar -->
				<template v-else>
					<div>
						<p class="text-sm font-medium text-[var(--color-text-primary)] mb-1">Animated GIF</p>
						<p class="text-xs text-[var(--color-text-muted)]">Select up to 10 seconds on the timeline below</p>
					</div>
					<div class="border-t border-[var(--color-border)]" />
					<GifControls
						:quality="quality"
						:is-generating="isGenerating"
						:gif-url="gifUrl"
						:error="gifError"
						:range-selected="gifRange !== null"
						:range-duration="rangeDuration"
						:start="gifRange?.start ?? 0"
						:end="gifRange?.end ?? 0"
						:video-duration="duration"
						@update:quality="setQuality"
						@update:start="(v) => setRange(v, gifRange?.end ?? 0)"
						@update:end="(v) => setRange(gifRange?.start ?? 0, v)"
						@generate="onGenerateGif"
					/>
					<button
						v-if="gifRange !== null"
						class="text-xs text-[var(--color-text-muted)] hover:text-[var(--color-text-secondary)] transition-colors text-left"
						@click="clearRange"
					>
						✕ Clear selection
					</button>
				</template>
			</aside>
		</div>
	</main>
</template>

