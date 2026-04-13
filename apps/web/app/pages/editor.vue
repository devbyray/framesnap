<script setup lang="ts">
import { shallowRef, ref, computed, watch, onMounted, onUnmounted } from 'vue'
import ImageOptionsPanel from '~/components/ImageOptionsPanel.vue'
import CropOverlay from '~/components/CropOverlay.vue'
import WatermarkOverlay from '~/components/WatermarkOverlay.vue'
import PhotoEditPanel from '~/components/PhotoEditPanel.vue'
import { useSettings } from '~/composables/useSettings'
import { useImageOptions } from '~/composables/useImageOptions'
import { usePhotoEdit } from '~/composables/usePhotoEdit'
import { MAX_GIF_DURATION } from '~/composables/useGif'

const route = useRoute()
const router = useRouter()
const config = useRuntimeConfig()

const sessionId = computed(() => route.query.session as string | undefined)

const { fetchSettings } = useSettings()

// shallowRef so the template tracks when the whole object is replaced after settings load.
const imageOptions = shallowRef(useImageOptions(null))

onMounted(() => {
	if (!sessionId.value) router.replace('/')
	document.addEventListener('keydown', onGlobalKeyDown)
	fetchSettings().then((s) => {
		imageOptions.value = useImageOptions(s)
	})
})

onUnmounted(() => {
	document.removeEventListener('keydown', onGlobalKeyDown)
})

/** Object URL for the uploaded watermark PNG — used by WatermarkOverlay preview. */
const watermarkPreviewUrl = computed(() => {
	const file = imageOptions.value.watermarkPngFile.value
	return file ? URL.createObjectURL(file) : null
})

// ---- Mode toggle ----
type EditorMode = 'photo' | 'gif' | 'edit'
const mode = ref<EditorMode>('photo')

function switchMode(m: EditorMode): void {
	if (m === 'gif') gifWindowDuration.value = MAX_GIF_DURATION
	mode.value = m
}

// ---- Composables ----
const { markers, addMarker, removeMarker } = useMarkers()
const { currentTime, thumbnailStripUrl, isFetchingStrip, previewFrameUrl, isFetchingFrame, setCurrentTime, loadThumbnailStrip, loadFramePreview } = useTimeline()

const photoEdit = usePhotoEdit()
const { isExporting, exportError, exportFrames } = useExport()
const { gifRange, quality, isGenerating, gifUrl, error: gifError, rangeDuration, setRange, clearRange, setQuality, generateGif } = useGif()

// ---- GIF window auto-follow ----
// Tracks how wide the GIF window is; starts at max, can be shrunk by dragging end handle.
const gifWindowDuration = ref(MAX_GIF_DURATION)

/** Slide the GIF window to currentTime, keeping the stored duration. */
function updateGifFromPlayhead(): void {
	const start = currentTime.value
	const end   = Math.min(duration.value, start + gifWindowDuration.value)
	setRange(start, end)
}

watch([currentTime, mode], () => {
	if (mode.value === 'gif') updateGifFromPlayhead()
})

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

	// M key — add marker at current playback position (photo mode only)
	if (e.key.toLowerCase() === 'm' && mode.value === 'photo') {
		e.preventDefault()
		addMarker(currentTime.value)
		return
	}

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
		imageOptions.value.toProcessingOptions(),
	)
}

// ---- GIF ----
/** End handle dragged — update stored window duration, keep start at playhead. */
function onGifEnd(v: number): void {
	gifWindowDuration.value = Math.max(0.1, v - currentTime.value)
	setRange(currentTime.value, v)
}

async function onGenerateGif(): Promise<void> {
	if (!sessionId.value) return
	await generateGif(sessionId.value, imageOptions.value.toProcessingOptions())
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
				<button
					class="px-3 py-1.5 rounded text-sm font-medium transition-colors"
					:class="mode === 'edit' ? 'bg-purple-600 text-white' : 'text-[var(--color-text-muted)] hover:text-[var(--color-text-secondary)]'"
					@click="switchMode('edit')"
				>
					🖼 Edit Photos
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
						:aspect-ratio="imageOptions.cropAspectRatio.value"
					/>
					<WatermarkOverlay
						:enabled="imageOptions.watermarkLocked.value || imageOptions.watermarkEnabled.value"
						:type="imageOptions.watermarkType.value"
						:text="imageOptions.watermarkText.value"
						:color="imageOptions.watermarkColor.value"
						:font-size="imageOptions.watermarkFontSize.value"
						:video-natural-width="videoNaturalWidth"
						:position="imageOptions.watermarkPosition.value"
						:margin="imageOptions.watermarkMargin.value"
						:image-size="imageOptions.watermarkImageSize.value"
						:image-url="watermarkPreviewUrl"
						:clip-rect="imageOptions.cropEnabled.value ? imageOptions.crop.value : null"
						:bg-color="imageOptions.watermarkBgColor.value"
						:text-opacity="imageOptions.watermarkTextOpacity.value"
						:bg-opacity="imageOptions.watermarkBgOpacity.value"
						:image-opacity="imageOptions.watermarkImageOpacity.value"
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
					<div>
						<p class="text-xs text-[var(--color-text-muted)] mb-2">
							Click the timeline or press <kbd class="px-1 py-0.5 rounded bg-white/10 font-mono text-[var(--color-text)]">M</kbd> to add a marker
						</p>
						<MarkerList
							:markers="markers"
							@seek="(t) => onSeek(t)"
							@remove="removeMarker"
						/>
					</div>
					<div class="border-t border-[var(--color-border)]" />
					<ExportPanel
						:marker-count="markers.length"
						:is-exporting="isExporting"
						:export-error="exportError"
						@export="onExport"
					/>
				</template>

				<!-- GIF mode sidebar -->
				<template v-else-if="mode === 'gif'">
					<div>
						<p class="text-sm font-medium text-[var(--color-text-primary)] mb-1">Animated GIF</p>
						<p class="text-xs text-[var(--color-text-muted)]">Seek to set start · drag end handle to adjust duration (max 10s)</p>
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
						@update:start="(v) => { onSeek(v); }"
						@update:end="onGifEnd"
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

				<!-- Edit Photos mode sidebar -->
				<template v-else>
					<div>
						<p class="text-sm font-medium text-[var(--color-text-primary)] mb-1">Edit Photos</p>
						<p class="text-xs text-[var(--color-text-muted)]">Upload photos or add extracted frames, then export with crop &amp; watermark</p>
					</div>
					<div class="border-t border-[var(--color-border)]" />
					<PhotoEditPanel
						:photo-edit="photoEdit"
						:image-options="imageOptions"
						:session-id="sessionId ?? null"
						:current-time="currentTime"
						:frame-preview-url="previewFrameUrl"
					/>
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
