<script setup lang="ts">
import { ref, computed, watch, onUnmounted } from 'vue'
import type { WatermarkPosition, CropRect } from '~/composables/useImageOptions'

const props = defineProps<{
	enabled: boolean
	type: 'text' | 'image'
	text: string
	color: string
	/** Font size in video native pixels — will be scaled to match display size */
	fontSize: number
	/** Natural video width in pixels — used to compute font scale */
	videoNaturalWidth: number
	/** Distance from the nearest edge(s) in pixels — mirrors the FFmpeg margin */
	margin?: number
	/** PNG watermark size as % of the video width (1–100). Default 15. Mirrors FFmpeg scale2ref. */
	imageSize?: number
	/** Object URL for the uploaded PNG watermark (image type only) */
	imageUrl?: string | null
	/** When crop is active, clip the watermark to the crop rectangle */
	clipRect?: CropRect | null
	position: WatermarkPosition
}>()

const m = computed(() => props.margin ?? 10)

/**
 * Tracks the display width of the overlay container (updated via ResizeObserver).
 * Initialised to 0; the watch below sets it as soon as containerRef becomes non-null.
 * Using watch instead of onMounted because containerRef lives inside v-if="enabled" —
 * it's null at component mount when the watermark is disabled, so onMounted can't observe it.
 */
const containerDisplayWidth = ref(0)
const containerRef = ref<HTMLElement | null>(null)
let ro: ResizeObserver | null = null

watch(containerRef, (el) => {
	ro?.disconnect()
	ro = null
	if (el) {
		ro = new ResizeObserver((entries) => {
			containerDisplayWidth.value = entries[0]?.contentRect.width ?? 0
		})
		ro.observe(el)
		containerDisplayWidth.value = el.clientWidth
	} else {
		containerDisplayWidth.value = 0
	}
}, { immediate: true })

onUnmounted(() => {
	ro?.disconnect()
})

/**
 * Scale factor: converts video-pixel values to display-pixel values.
 * Falls back to 1 until containerRef is observed.
 */
const scaleFactor = computed(() => {
	if (!containerDisplayWidth.value || !props.videoNaturalWidth) return 1
	return containerDisplayWidth.value / props.videoNaturalWidth
})

const scaledFontSize = computed(() => Math.max(8, props.fontSize * scaleFactor.value))

/** Scale the margin (video pixels) to display pixels too. */
const scaledMargin = computed(() => `${Math.round(m.value * scaleFactor.value)}px`)

/**
 * Explicit pixel width for the PNG watermark image.
 * Using a computed px value avoids CSS % circular-dependency issues inside
 * shrink-to-fit absolutely-positioned containers.
 */
const imagePxWidth = computed(() => {
	if (!containerDisplayWidth.value) return 80
	return Math.round(containerDisplayWidth.value * (props.imageSize ?? 15) / 100)
})

/** Position styles using scaled inline CSS. */
const positionStyle = computed((): Record<string, string> => {
	const px = scaledMargin.value
	const map: Record<WatermarkPosition, Record<string, string>> = {
		'top-left':      { top: px, left: px },
		'top-center':    { top: px, left: '50%', transform: 'translateX(-50%)' },
		'top-right':     { top: px, right: px },
		'middle-left':   { top: '50%', left: px, transform: 'translateY(-50%)' },
		'center':        { top: '50%', left: '50%', transform: 'translate(-50%,-50%)' },
		'middle-right':  { top: '50%', right: px, transform: 'translateY(-50%)' },
		'bottom-left':   { bottom: px, left: px },
		'bottom-center': { bottom: px, left: '50%', transform: 'translateX(-50%)' },
		'bottom-right':  { bottom: px, right: px },
	}
	return map[props.position] ?? { bottom: px, right: px }
})

/** When a crop rect is provided, the clip container sits at the crop bounds. */
const clipStyle = computed((): Record<string, string> | null => {
	const r = props.clipRect
	if (!r) return null
	return {
		position: 'absolute',
		left: `${r.x * 100}%`,
		top: `${r.y * 100}%`,
		width: `${r.width * 100}%`,
		height: `${r.height * 100}%`,
		overflow: 'hidden',
		pointerEvents: 'none',
	}
})
</script>

<template>
	<template v-if="enabled">
		<!-- Outer reference div: tracks display size for font scaling -->
		<div
			ref="containerRef"
			:style="clipStyle ?? { position: 'absolute', inset: '0', overflow: 'hidden', pointerEvents: 'none' }"
		>
			<!-- Watermark element, positioned within the container -->
			<div class="absolute pointer-events-none z-20" :style="positionStyle">
				<!-- Text watermark -->
				<span
					v-if="type === 'text'"
					class="rounded select-none"
					:style="{
						color,
						fontSize: `${scaledFontSize}px`,
						background: 'rgba(0,0,0,0.4)',
						lineHeight: '1.3',
						fontFamily: 'sans-serif',
						fontWeight: '600',
						letterSpacing: '0.01em',
						whiteSpace: 'nowrap',
						padding: `${Math.max(1, 2 * scaleFactor)}px ${Math.max(2, 4 * scaleFactor)}px`,
					}"
				>{{ text }}</span>

				<!-- Image watermark — explicit px width avoids CSS % ambiguity inside
				     shrink-to-fit abs containers; height: auto preserves natural aspect ratio -->
				<img
					v-else-if="type === 'image' && imageUrl"
					:src="imageUrl"
					alt="watermark"
					class="opacity-85 select-none block"
					:style="{
						width: `${imagePxWidth}px`,
						height: 'auto',
					}"
				/>
			</div>
		</div>
	</template>
</template>
