<script setup lang="ts">
import { computed } from 'vue'
import type { WatermarkPosition } from '~/composables/useImageOptions'

const props = defineProps<{
	enabled: boolean
	type: 'text' | 'image'
	text: string
	color: string
	fontSize: number
	position: WatermarkPosition
	/** Object URL for the uploaded PNG watermark (image type only) */
	imageUrl?: string | null
}>()

/** Map WatermarkPosition → Tailwind position classes */
const positionClasses = computed((): string => {
	const map: Record<WatermarkPosition, string> = {
		'top-left':      'top-2.5 left-2.5',
		'top-center':    'top-2.5 left-1/2 -translate-x-1/2',
		'top-right':     'top-2.5 right-2.5',
		'middle-left':   'top-1/2 left-2.5 -translate-y-1/2',
		'center':        'top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2',
		'middle-right':  'top-1/2 right-2.5 -translate-y-1/2',
		'bottom-left':   'bottom-2.5 left-2.5',
		'bottom-center': 'bottom-2.5 left-1/2 -translate-x-1/2',
		'bottom-right':  'bottom-2.5 right-2.5',
	}
	return map[props.position] ?? 'bottom-2.5 right-2.5'
})
</script>

<template>
	<div
		v-if="enabled"
		class="absolute pointer-events-none z-20"
		:class="positionClasses"
	>
		<!-- Text watermark -->
		<span
			v-if="type === 'text'"
			class="px-1.5 py-0.5 rounded text-shadow-sm select-none"
			:style="{
				color,
				fontSize: `${fontSize}px`,
				background: 'rgba(0,0,0,0.4)',
				lineHeight: '1.3',
				fontFamily: 'sans-serif',
				fontWeight: '600',
				letterSpacing: '0.01em',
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
</template>
