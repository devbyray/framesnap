<script setup lang="ts">
const route = useRoute()
const router = useRouter()
const config = useRuntimeConfig()

const sessionId = computed(() => route.query.session as string | undefined)

// Redirect back if no session param
onMounted(() => {
	if (!sessionId.value) router.replace('/')
	document.addEventListener('keydown', onGlobalKeyDown)
})

onUnmounted(() => {
	document.removeEventListener('keydown', onGlobalKeyDown)
})

const { markers, addMarker, removeMarker } = useMarkers()
const { currentTime, thumbnailStripUrl, isFetchingStrip, previewFrameUrl, isFetchingFrame, setCurrentTime, loadThumbnailStrip, loadFramePreview } = useTimeline()
const { isExporting, exportError, exportFrames } = useExport()

// Video meta from query (populated by upload page via session store)
const duration = ref(0)

// Object URL for the video — fetched straight from the API temp file via the streaming approach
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
			<div class="w-32" /><!-- spacer -->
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
					@seek="onSeek"
					@add-marker="onAddMarker"
				/>

				<!-- Frame preview -->
				<div v-if="previewFrameUrl || isFetchingFrame" class="flex flex-col gap-2">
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

			<!-- Right: markers + export -->
			<aside class="flex flex-col gap-6">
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
			</aside>
		</div>
	</main>
</template>
