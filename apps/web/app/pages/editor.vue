<script setup lang="ts">
import { shallowRef, ref, computed, watch, onMounted, onUnmounted } from 'vue'
import ImageOptionsPanel from '~/components/ImageOptionsPanel.vue'
import CropOverlay from '~/components/CropOverlay.vue'
import WatermarkOverlay from '~/components/WatermarkOverlay.vue'
import PhotoEditPanel from '~/components/PhotoEditPanel.vue'
import MarkerFrameGrid from '~/components/MarkerFrameGrid.vue'
import AiScanPanel from '~/components/AiScanPanel.vue'
import GifSlotList from '~/components/GifSlotList.vue'
import { useSettings } from '~/composables/useSettings'
import { useImageOptions } from '~/composables/useImageOptions'
import { usePhotoEdit } from '~/composables/usePhotoEdit'
import { useGifSlots } from '~/composables/useGifSlots'
import { GIF_QUALITY_PRESETS } from '~/composables/useGif'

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
	// Initialize mode from URL query (e.g. ?mode=edit from photo upload flow).
	const queryMode = route.query.mode as string | undefined
	if (queryMode === 'edit' || queryMode === 'gif' || queryMode === 'photo') {
		mode.value = queryMode
	}
	// Restore persisted GIF slots for this session.
	if (sessionId.value) loadGifSlots(sessionId.value)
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
	mode.value = m
}

// ---- Marker frame previews ----
/** Maps marker.id → blob URL of the extracted frame preview. */
const markerPreviews = ref<Record<string, string>>({})

async function fetchMarkerPreview(markerId: string, time: number): Promise<void> {
	if (!sessionId.value || markerPreviews.value[markerId]) return
	try {
		const resp = await fetch(
			`${config.public.apiBase}/api/frame/${sessionId.value}?t=${time.toFixed(6)}`
		)
		if (!resp.ok) return
		const blob = await resp.blob()
		const existing = markerPreviews.value[markerId]
		if (existing) URL.revokeObjectURL(existing)
		markerPreviews.value = { ...markerPreviews.value, [markerId]: URL.createObjectURL(blob) }
	} catch {
		// Non-fatal — grid will show spinner for this marker.
	}
}

// ---- Composables ----
const { markers, addMarker, removeMarker } = useMarkers()
const { currentTime, thumbnailStripUrl, isFetchingStrip, previewFrameUrl, isFetchingFrame, setCurrentTime, loadThumbnailStrip, loadFramePreview } = useTimeline()

const photoEdit = usePhotoEdit()
const { isExporting, exportError, exportFrames } = useExport()
const { slots: gifSlots, quality: gifQuality, anyGenerating: gifAnyGenerating, addSlot: addGifSlot, removeSlot: removeGifSlot, updateSlot: updateGifSlot, setQuality: setGifQuality, generateSlot: generateGifSlot, generateAll: generateAllGifs, loadSlots: loadGifSlots, saveSlots: saveGifSlots } = useGifSlots()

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
		onAddMarker(currentTime.value)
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
	// Find the newly added marker and fetch its preview.
	const marker = markers.value.find(m => Math.abs(m.time - t) < 0.01)
	if (marker) fetchMarkerPreview(marker.id, marker.time)
}

function onRemoveMarker(id: string): void {
	const url = markerPreviews.value[id]
	if (url) URL.revokeObjectURL(url)
	const { [id]: _removed, ...rest } = markerPreviews.value
	markerPreviews.value = rest
	removeMarker(id)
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
/** End handle of the last slot was dragged on the timeline. */
function onGifSlotEndDrag(id: string, value: number): void {
	const slot = gifSlots.value.find((s) => s.id === id)
	if (!slot) return
	updateGifSlot(id, slot.start, value, sessionId.value)
}

function onAddGifSlotFromPlayhead(): void {
	const start = currentTime.value
	const end = Math.min(duration.value, start + 3)
	addGifSlot(start, end)
	if (sessionId.value) saveGifSlots(sessionId.value)
}

function onAddGifSlotFromAi(payload: { start: number; end: number }): void {
	addGifSlot(payload.start, Math.min(duration.value, payload.end))
	if (sessionId.value) saveGifSlots(sessionId.value)
}

async function onGenerateGifSlot(id: string): Promise<void> {
	if (!sessionId.value) return
	await generateGifSlot(id, sessionId.value, imageOptions.value.toProcessingOptions())
}

async function onGenerateAllGifs(): Promise<void> {
	if (!sessionId.value) return
	await generateAllGifs(sessionId.value, imageOptions.value.toProcessingOptions())
}
</script>

<template>
	<main class="w-full min-h-screen flex flex-col gap-6 p-6 max-w-7xl mx-auto">
		<!-- Header -->
		<header class="flex items-center justify-between">
			<NuxtLink to="/" class="flex items-center gap-2 text-[var(--color-text-muted)] hover:text-[var(--color-text-primary)] transition-colors text-sm">
				<svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
					<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7" />
				</svg>
				Upload another video
			</NuxtLink>
			<h1 class="text-lg font-semibold">Framesnap</h1>

			<div class="flex items-center gap-3">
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

				<!-- Settings gear -->
				<NuxtLink
					to="/settings"
					title="Settings"
					class="p-2 rounded-lg text-[var(--color-text-muted)] hover:text-[var(--color-text)] hover:bg-[var(--color-surface-overlay)] transition-colors"
				>
					<svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
					</svg>
				</NuxtLink>
			</div>
		</header>

		<!-- Main editor grid — in edit mode, video/timeline are hidden and grid goes full-width -->
		<div
			v-if="mode !== 'edit'"
			class="grid grid-cols-1 lg:grid-cols-[1fr_300px] gap-6"
		>
			<!-- Left: player + timeline -->
			<div class="flex flex-col gap-4 min-w-0">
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
					:gif-slots="mode === 'gif' ? gifSlots : undefined"
					@seek="onSeek"
					@add-marker="onAddMarker"
					@update:gif-slot-end="onGifSlotEndDrag"
				/>

				<!-- Marker frame grid (photo mode) -->
				<MarkerFrameGrid
					v-if="mode === 'photo'"
					:markers="markers"
					:preview-urls="markerPreviews"
					@seek="onSeek"
					@remove="onRemoveMarker"
				/>

				<!-- AI Smart Scan — below timeline, visible in photo and gif modes -->
				<AiScanPanel
					v-if="sessionId"
					:session-id="sessionId"
					:scan-mode="mode === 'gif' ? 'gif' : 'photo'"
					@add-marker="onAddMarker"
					@seek-to="onSeek"
					@add-gif-slot="onAddGifSlotFromAi"
				/>

				<!-- GIF clip list — below AI panel in GIF mode -->
				<GifSlotList
					v-if="mode === 'gif'"
					:slots="gifSlots"
					:video-duration="duration"
					@add-from-playhead="onAddGifSlotFromPlayhead"
					@remove="(id) => removeGifSlot(id, sessionId)"
					@update="(id, start, end) => updateGifSlot(id, start, end, sessionId)"
					@generate="onGenerateGifSlot"
					@generate-all="onGenerateAllGifs"
				/>
			</div>

			<!-- Right: context-sensitive sidebar (photo + gif modes) -->
			<aside class="flex flex-col gap-6 min-w-0">
				<!-- Photo mode sidebar -->
				<template v-if="mode === 'photo'">
					<div>
						<p class="text-xs text-[var(--color-text-muted)] mb-2">
							Click the timeline or press <kbd class="px-1 py-0.5 rounded bg-white/10 font-mono text-[var(--color-text)]">M</kbd> to add a marker
						</p>
						<MarkerList
							:markers="markers"
							@seek="(t) => onSeek(t)"
							@remove="onRemoveMarker"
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

				<!-- GIF mode sidebar — quality + generate all -->
				<template v-else>
					<div>
						<p class="text-sm font-semibold text-[var(--color-text-primary)] mb-3">GIF Quality</p>
						<div class="flex flex-col gap-1.5">
							<button
								v-for="preset in GIF_QUALITY_PRESETS"
								:key="preset.id"
								class="flex items-center justify-between px-3 py-2 rounded-lg border text-sm transition-colors cursor-pointer"
								:class="
									gifQuality === preset.id
										? 'border-teal-500 bg-teal-500/10 text-teal-400'
										: 'border-[var(--color-border)] text-[var(--color-text-secondary)] hover:border-[var(--color-border-hover)]'
								"
								@click="setGifQuality(preset.id)"
							>
								<span class="font-medium">{{ preset.label }}</span>
								<span class="text-xs opacity-75">{{ preset.description }}</span>
							</button>
						</div>
					</div>

					<div v-if="gifSlots.length > 0" class="border-t border-[var(--color-border)]" />
					<div v-if="gifSlots.length > 0">
						<button
							class="w-full flex items-center justify-center gap-2 px-3 py-2 rounded-lg bg-teal-600 hover:bg-teal-500 text-white text-sm font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed cursor-pointer"
							:disabled="gifAnyGenerating"
							@click="onGenerateAllGifs"
						>
							<svg v-if="gifAnyGenerating" class="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
								<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
								<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
							</svg>
							{{ gifAnyGenerating ? 'Generating…' : `Generate All (${gifSlots.length})` }}
						</button>
					</div>
				</template>

				<!-- Image options (crop/resolution/watermark) — always visible -->
				<div class="border-t border-[var(--color-border)]" />
				<div>
					<p class="text-sm font-semibold text-[var(--color-text-primary)] mb-3">Output Options</p>
					<ImageOptionsPanel :options="imageOptions" :session-id="sessionId ?? null" />
				</div>
			</aside>
		</div>

		<!-- Edit Photos mode — full-width, no video player or timeline -->
		<div v-else class="grid grid-cols-1 lg:grid-cols-[1fr_320px] gap-6">
			<!-- Main: photo grid -->
			<div class="flex flex-col gap-4 min-w-0">
				<div>
					<p class="text-sm font-medium text-[var(--color-text-primary)] mb-1">Edit Photos</p>
					<p class="text-xs text-[var(--color-text-muted)]">Upload photos or add extracted frames, then export with crop &amp; watermark applied</p>
				</div>
				<PhotoEditPanel
					:photo-edit="photoEdit"
					:image-options="imageOptions"
					:session-id="sessionId ?? null"
					:current-time="currentTime"
					:frame-preview-url="previewFrameUrl"
				/>
			</div>

			<!-- Sidebar: output options only -->
			<aside class="flex flex-col gap-6 min-w-0">
				<div>
					<p class="text-sm font-semibold text-[var(--color-text-primary)] mb-3">Output Options</p>
					<ImageOptionsPanel :options="imageOptions" :session-id="sessionId ?? null" />
				</div>
			</aside>
		</div>
	</main>
</template>
