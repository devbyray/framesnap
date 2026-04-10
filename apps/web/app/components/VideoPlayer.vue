<script setup lang="ts">
const props = defineProps<{
	src: string
}>()

const emit = defineEmits<{
	timeupdate: [time: number]
	loaded: [duration: number]
}>()

const videoRef = ref<HTMLVideoElement | null>(null)

function seek(time: number): void {
	if (videoRef.value) videoRef.value.currentTime = time
}

function onTimeUpdate(): void {
	if (videoRef.value) emit('timeupdate', videoRef.value.currentTime)
}

function onLoaded(): void {
	if (videoRef.value) emit('loaded', videoRef.value.duration)
}

defineExpose({ seek })
</script>

<template>
	<div class="w-full rounded-xl overflow-hidden bg-black aspect-video">
		<video
			ref="videoRef"
			class="w-full h-full object-contain"
			:src="props.src"
			controls
			preload="auto"
			@timeupdate="onTimeUpdate"
			@loadedmetadata="onLoaded"
		/>
	</div>
</template>
