<script setup lang="ts">
const { session, isUploading, uploadError, upload } = useVideoSession()
const router = useRouter()

async function handleUpload(file: File): Promise<void> {
	await upload(file)
	// Only navigate on success — upload() sets uploadError instead of throwing.
	if (session.value) {
		await router.push({ path: '/editor', query: { session: session.value.sessionId } })
	}
}
</script>

<template>
	<main class="min-h-screen flex flex-col items-center justify-center gap-8 px-4">
		<div class="text-center">
			<h1 class="text-4xl font-bold tracking-tight mb-2">Video to Photo</h1>
			<p class="text-[var(--color-text-muted)]">Upload a video, set markers, export frames as PNG</p>
		</div>

		<VideoUpload @uploaded="handleUpload" />

		<div v-if="isUploading" class="flex items-center gap-2 text-[var(--color-text-muted)] text-sm">
			<svg class="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
				<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
				<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
			</svg>
			Uploading & analysing video…
		</div>

		<p v-if="uploadError" class="text-sm text-[var(--color-danger)]">{{ uploadError }}</p>
	</main>
</template>
