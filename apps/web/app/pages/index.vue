<script setup lang="ts">
const { session, isUploading, uploadError, upload } = useVideoSession()
const { isCreating, error: photoSessionError, createPhotoSession, uploadPhotosToSession } = usePhotoSession()
const { sessions, loading: sessionsLoading, loadSessions } = useSessionHistory()
const router = useRouter()

const isProcessingImages = ref(false)
const imageError = ref<string | null>(null)

onMounted(() => loadSessions())

async function handleUpload(file: File): Promise<void> {
	await upload(file)
	if (session.value) {
		await router.push({ path: '/editor', query: { session: session.value.sessionId } })
	}
}

async function handleImages(files: File[]): Promise<void> {
	isProcessingImages.value = true
	imageError.value = null
	try {
		const sessionId = await createPhotoSession()
		if (!sessionId) {
			imageError.value = photoSessionError.value ?? 'Failed to create session'
			return
		}
		const ok = await uploadPhotosToSession(sessionId, files)
		if (!ok) {
			imageError.value = photoSessionError.value ?? 'Failed to upload photos'
			return
		}
		await router.push({ path: '/editor', query: { session: sessionId, mode: 'edit' } })
	} finally {
		isProcessingImages.value = false
	}
}

function openSession(sessionId: string, isPhotoOnly: boolean): void {
	const query: Record<string, string> = { session: sessionId }
	if (isPhotoOnly) query.mode = 'edit'
	router.push({ path: '/editor', query })
}

const isBusy = computed(() => isUploading.value || isCreating.value || isProcessingImages.value)
const anyError = computed(() => uploadError.value ?? imageError.value)
</script>

<template>
	<main class="min-h-screen flex flex-col items-center justify-center gap-8 px-4 py-12">
		<div class="text-center">
			<h1 class="text-4xl font-bold tracking-tight mb-2">Framesnap</h1>
			<p class="text-[var(--color-text-muted)]">Upload a video to extract frames, or upload photos to edit them</p>
		</div>

		<VideoUpload @uploaded="handleUpload" @uploaded-images="handleImages" />

		<div v-if="isBusy" class="flex items-center gap-2 text-[var(--color-text-muted)] text-sm">
			<svg class="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
				<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
				<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
			</svg>
			{{ isUploading ? 'Uploading & analysing video…' : 'Preparing photo editor…' }}
		</div>

		<p v-if="anyError" class="text-sm text-[var(--color-danger)]">{{ anyError }}</p>

		<SessionList
			:sessions="sessions"
			:loading="sessionsLoading"
			@open="openSession"
		/>
	</main>
</template>
