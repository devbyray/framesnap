<script setup lang="ts">
import type { WatermarkPosition } from '~/composables/useImageOptions'

const props = defineProps<{
	modelValue: WatermarkPosition
}>()
const emit = defineEmits<{
	'update:modelValue': [WatermarkPosition]
}>()

const positions: { value: WatermarkPosition; label: string }[][] = [
	[
		{ value: 'top-left', label: '↖' },
		{ value: 'top-center', label: '↑' },
		{ value: 'top-right', label: '↗' },
	],
	[
		{ value: 'middle-left', label: '←' },
		{ value: 'center', label: '·' },
		{ value: 'middle-right', label: '→' },
	],
	[
		{ value: 'bottom-left', label: '↙' },
		{ value: 'bottom-center', label: '↓' },
		{ value: 'bottom-right', label: '↘' },
	],
]
</script>

<template>
	<div class="grid grid-cols-3 gap-1 w-24">
		<template v-for="row in positions" :key="row[0].value">
			<button
				v-for="pos in row"
				:key="pos.value"
				type="button"
				:class="[
					'flex items-center justify-center w-7 h-7 rounded text-xs font-bold border transition-colors',
					modelValue === pos.value
						? 'bg-teal-500 border-teal-400 text-white'
						: 'bg-neutral-700 border-neutral-600 text-neutral-300 hover:bg-neutral-600',
				]"
				:title="pos.value"
				@click="emit('update:modelValue', pos.value)"
			>
				{{ pos.label }}
			</button>
		</template>
	</div>
</template>
