<script setup lang="ts">
import { computed } from 'vue'
import type { WatermarkPosition, CropRect } from '~/composables/useImageOptions'

const props = defineProps<{
	enabled: boolean
	type: 'text' | 'image'
	text: string
	color: string
	fontSize: number
	position: WatermarkPosition
	/** Distance from the nearest edge(s) in pixels — mirrors the FFmpeg margin */
	margin?: number
	/** Object URL for the uploaded PNG watermark (image type only) */
	imageUrl?: string | null
	/** When crop is active, clip the watermark to the crop rectangle */
	clipRect?: CropRect | null
}>()

const m = computed(() => props.margin ?? 10)

/** Position styles using inline CSS so the margin is pixel-accurate. */
const positionStyle = computed((): Record<string, string> => {
	const px = `${m.value}px`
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
		<!-- Clip container (matches the crop rect when crop is active) -->
		<div :style="clipStyle ?? { position: 'absolute', inset: '0', overflow: 'hidden', pointerEvents: 'none' }">
			<!-- Watermark element, positioned within the container -->
			<div class="absolute pointer-events-none z-20" :style="positionStyle">
				<!-- Text watermark -->
				<span
					v-if="type === 'text'"
					class="px-1.5 py-0.5 rounded select-none"
					:style="{
						color,
						fontSize: `${fontSize}px`,
						background: 'rgba(0,0,0,0.4)',
						lineHeight: '1.3',
						fontFamily: 'sans-serif',
						fontWeight: '600',
						letterSpacing: '0.01em',
						whiteSpace: 'nowrap',
					}"
				>{{ text }}</span>

				<!-- Image watermark -->
				<img
					v-else-if="type === 'image' && imageUrl"
					:src="imageUrl"
					alt="watermark"
					class="max-h-16 max-w-[160px] object-contain opacity-85 select-none"
				/>
			</div>
		</div>
	</template>
</template>
