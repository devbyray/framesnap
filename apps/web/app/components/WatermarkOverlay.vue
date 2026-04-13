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
	/** PNG watermark size as % of the video width (1–100). Default 15. */
	imageSize?: number
	/** Object URL for the uploaded PNG watermark (image type only) */
	imageUrl?: string | null
	/** When crop is active, clip the watermark to the crop rectangle */
	clipRect?: CropRect | null
	position: WatermarkPosition
	/** Background color for text watermark (hex). Default #000000. */
	bgColor?: string
	/** Text opacity 0–100. Default 85. */
	textOpacity?: number
	/** Background opacity 0–100. Default 40. */
	bgOpacity?: number
	/** Image opacity 0–100. Default 100. */
	imageOpacity?: number
}>()

const m = computed(() => props.margin ?? 10)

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

const scaleFactor = computed(() => {
	if (!containerDisplayWidth.value || !props.videoNaturalWidth) return 1
	return containerDisplayWidth.value / props.videoNaturalWidth
})

const scaledFontSize = computed(() => Math.max(8, props.fontSize * scaleFactor.value))
const scaledMargin = computed(() => `${Math.round(m.value * scaleFactor.value)}px`)

const imagePxWidth = computed(() => {
	if (!containerDisplayWidth.value) return 80
	return Math.round(containerDisplayWidth.value * (props.imageSize ?? 15) / 100)
})

/** Compute text background color as rgba using bgColor + bgOpacity props. */
const textBgStyle = computed(() => {
	const hex = props.bgColor ?? '#000000'
	const op = (props.bgOpacity ?? 40) / 100
	const r = parseInt(hex.slice(1, 3), 16)
	const g = parseInt(hex.slice(3, 5), 16)
	const b = parseInt(hex.slice(5, 7), 16)
	return `rgba(${r},${g},${b},${op})`
})

const textColorStyle = computed(() => {
	const hex = props.color ?? '#ffffff'
	const op = (props.textOpacity ?? 85) / 100
	if (op >= 1) return hex
	// Append alpha as CSS color-mix isn't needed; use rgba conversion
	const r = parseInt(hex.slice(1, 3), 16)
	const g = parseInt(hex.slice(3, 5), 16)
	const b = parseInt(hex.slice(5, 7), 16)
	return `rgba(${r},${g},${b},${op})`
})

const imageOpacityStyle = computed(() => (props.imageOpacity ?? 100) / 100)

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
		<div
			ref="containerRef"
			:style="clipStyle ?? { position: 'absolute', inset: '0', overflow: 'hidden', pointerEvents: 'none' }"
		>
			<div class="absolute pointer-events-none z-20" :style="positionStyle">
				<span
					v-if="type === 'text'"
					class="rounded select-none"
					:style="{
						color: textColorStyle,
						fontSize: `${scaledFontSize}px`,
						background: textBgStyle,
						lineHeight: '1.3',
						fontFamily: 'sans-serif',
						fontWeight: '600',
						letterSpacing: '0.01em',
						whiteSpace: 'nowrap',
						padding: `${Math.max(1, 2 * scaleFactor)}px ${Math.max(2, 4 * scaleFactor)}px`,
					}"
				>{{ text }}</span>

				<img
					v-else-if="type === 'image' && imageUrl"
					:src="imageUrl"
					alt="watermark"
					class="select-none block"
					:style="{
						width: `${imagePxWidth}px`,
						height: 'auto',
						opacity: imageOpacityStyle,
					}"
				/>
			</div>
		</div>
	</template>
</template>
