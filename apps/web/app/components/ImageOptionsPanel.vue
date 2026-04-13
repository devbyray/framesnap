<script setup lang="ts">
import { ref } from 'vue'
import WatermarkPositionPicker from './WatermarkPositionPicker.vue'
import { MAX_WIDTH_PRESETS, type CropAspectRatio } from '~/composables/useImageOptions'
import type { useImageOptions } from '~/composables/useImageOptions'

type ImageOptions = ReturnType<typeof useImageOptions>

const props = defineProps<{
	options: ImageOptions
	sessionId: string | null
}>()

const showCropSection = ref(true)
const showResolutionSection = ref(true)
const showWatermarkSection = ref(true)

async function onWatermarkPngChange(e: Event) {
	const file = (e.target as HTMLInputElement).files?.[0]
	if (!file || !props.sessionId) return
	await props.options.uploadWatermarkPng(props.sessionId, file)
}

function toggleSection(section: 'crop' | 'resolution' | 'watermark') {
	if (section === 'crop') showCropSection.value = !showCropSection.value
	else if (section === 'resolution') showResolutionSection.value = !showResolutionSection.value
	else showWatermarkSection.value = !showWatermarkSection.value
}
</script>

<template>
	<div class="flex flex-col gap-4 text-sm text-neutral-200">
		<!-- ── Crop ───────────────────────────────────────────────────────── -->
		<div class="rounded-lg bg-neutral-800 overflow-hidden">
			<button
				type="button"
				class="w-full flex items-center justify-between px-3 py-2 font-medium text-neutral-100 hover:bg-neutral-700 transition-colors"
				@click="toggleSection('crop')"
			>
				<span>✂ Crop</span>
				<span class="text-xs text-neutral-400">{{ showCropSection ? '▲' : '▼' }}</span>
			</button>
			<div v-if="showCropSection" class="px-3 pb-3 flex flex-col gap-2">
				<label class="flex items-center gap-2 cursor-pointer">
					<input
						type="checkbox"
						class="accent-teal-500"
						:checked="options.cropEnabled.value"
						@change="options.cropEnabled.value = ($event.target as HTMLInputElement).checked"
					/>
					Enable crop overlay
				</label>
				<template v-if="options.cropEnabled.value">
					<!-- Aspect ratio selector -->
					<div class="flex flex-col gap-1">
						<span class="text-xs text-neutral-400">Aspect ratio</span>
						<div class="flex flex-wrap gap-1">
							<button
								v-for="r in ([ 'free', '1:1', '16:9', '9:16', '4:3', '3:4' ] as CropAspectRatio[])"
								:key="r"
								type="button"
								class="px-2 py-0.5 rounded text-xs border transition-colors"
								:class="options.cropAspectRatio.value === r
									? 'bg-teal-600 border-teal-500 text-white'
									: 'bg-neutral-700 border-neutral-600 text-neutral-300 hover:bg-neutral-600'"
								@click="options.cropAspectRatio.value = r"
							>{{ r === 'free' ? 'Original' : r }}</button>
						</div>
					</div>
					<div class="grid grid-cols-2 gap-1.5">
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">X (0–1)</span>
							<input
								type="number" min="0" max="1" step="0.01"
								class="input-sm"
								:value="options.crop.value.x.toFixed(3)"
								@change="options.crop.value = { ...options.crop.value, x: parseFloat(($event.target as HTMLInputElement).value) }"
							/>
						</label>
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">Y (0–1)</span>
							<input
								type="number" min="0" max="1" step="0.01"
								class="input-sm"
								:value="options.crop.value.y.toFixed(3)"
								@change="options.crop.value = { ...options.crop.value, y: parseFloat(($event.target as HTMLInputElement).value) }"
							/>
						</label>
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">Width (0–1)</span>
							<input
								type="number" min="0.05" max="1" step="0.01"
								class="input-sm"
								:value="options.crop.value.width.toFixed(3)"
								@change="options.crop.value = { ...options.crop.value, width: parseFloat(($event.target as HTMLInputElement).value) }"
							/>
						</label>
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">Height (0–1)</span>
							<input
								type="number" min="0.05" max="1" step="0.01"
								class="input-sm"
								:value="options.crop.value.height.toFixed(3)"
								@change="options.crop.value = { ...options.crop.value, height: parseFloat(($event.target as HTMLInputElement).value) }"
							/>
						</label>
					</div>
				</template>
			</div>
		</div>

		<!-- ── Resolution ─────────────────────────────────────────────────── -->
		<div class="rounded-lg bg-neutral-800 overflow-hidden">
			<button
				type="button"
				class="w-full flex items-center justify-between px-3 py-2 font-medium text-neutral-100 hover:bg-neutral-700 transition-colors"
				@click="toggleSection('resolution')"
			>
				<span>⚡ Max Resolution</span>
				<span class="text-xs text-neutral-400">{{ showResolutionSection ? '▲' : '▼' }}</span>
			</button>
			<div v-if="showResolutionSection" class="px-3 pb-3 flex flex-col gap-2">
				<div class="flex flex-wrap gap-1">
					<button
						v-for="preset in MAX_WIDTH_PRESETS"
						:key="String(preset.value)"
						type="button"
						:class="[
							'px-2 py-1 rounded text-xs border transition-colors',
							options.maxWidth.value === preset.value
								? 'bg-teal-600 border-teal-500 text-white'
								: 'bg-neutral-700 border-neutral-600 text-neutral-300 hover:bg-neutral-600',
						]"
						@click="options.maxWidth.value = preset.value"
					>
						{{ preset.label }}
					</button>
				</div>
			</div>
		</div>

		<!-- ── Watermark ──────────────────────────────────────────────────── -->
		<div class="rounded-lg bg-neutral-800 overflow-hidden">
			<button
				type="button"
				class="w-full flex items-center justify-between px-3 py-2 font-medium text-neutral-100 hover:bg-neutral-700 transition-colors"
				@click="toggleSection('watermark')"
			>
				<span>🔏 Watermark</span>
				<span class="text-xs text-neutral-400">{{ showWatermarkSection ? '▲' : '▼' }}</span>
			</button>
			<div v-if="showWatermarkSection" class="px-3 pb-3 flex flex-col gap-3">
				<label class="flex items-center gap-2 cursor-pointer">
					<input
						type="checkbox"
						class="accent-teal-500"
						:disabled="options.watermarkLocked.value"
						:checked="options.watermarkLocked.value || options.watermarkEnabled.value"
						@change="options.watermarkEnabled.value = ($event.target as HTMLInputElement).checked"
					/>
					<span>
						Enable watermark
						<span v-if="options.watermarkLocked.value" class="text-xs text-amber-400 ml-1">(locked by admin)</span>
					</span>
				</label>

				<template v-if="options.watermarkEnabled.value || options.watermarkLocked.value">
					<!-- Type toggle -->
					<div class="flex gap-2">
						<button
							v-for="t in ['text', 'image'] as const"
							:key="t"
							type="button"
							:class="[
								'px-3 py-1 rounded text-xs border transition-colors capitalize',
								options.watermarkType.value === t
									? 'bg-teal-600 border-teal-500 text-white'
									: 'bg-neutral-700 border-neutral-600 text-neutral-300 hover:bg-neutral-600',
							]"
							@click="options.watermarkType.value = t"
						>{{ t }}</button>
					</div>

					<!-- Text options -->
					<template v-if="options.watermarkType.value === 'text'">
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">Text</span>
							<input
								type="text"
								class="input-sm"
								:value="options.watermarkText.value"
								@input="options.watermarkText.value = ($event.target as HTMLInputElement).value"
							/>
						</label>
						<div class="flex gap-2 items-end">
							<label class="flex flex-col gap-0.5 flex-1">
								<span class="text-xs text-neutral-400">Text color</span>
								<input
									type="color"
									class="w-full h-8 rounded cursor-pointer bg-neutral-700 border border-neutral-600"
									:value="options.watermarkColor.value"
									@input="options.watermarkColor.value = ($event.target as HTMLInputElement).value"
								/>
							</label>
							<label class="flex flex-col gap-0.5 flex-1">
								<span class="text-xs text-neutral-400">Size (px)</span>
								<input
									type="number" min="8" max="120" step="2"
									class="input-sm"
									:value="options.watermarkFontSize.value"
									@change="options.watermarkFontSize.value = parseInt(($event.target as HTMLInputElement).value)"
								/>
							</label>
						</div>
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">Text opacity</span>
							<div class="flex items-center gap-2">
								<input
									type="range" min="0" max="100" step="1"
									class="flex-1 accent-teal-500"
									:value="options.watermarkTextOpacity.value"
									@input="options.watermarkTextOpacity.value = parseInt(($event.target as HTMLInputElement).value)"
								/>
								<span class="text-xs text-neutral-300 w-8 text-right">{{ options.watermarkTextOpacity.value }}%</span>
							</div>
						</label>
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">Background color</span>
							<input
								type="color"
								class="w-full h-8 rounded cursor-pointer bg-neutral-700 border border-neutral-600"
								:value="options.watermarkBgColor.value"
								@input="options.watermarkBgColor.value = ($event.target as HTMLInputElement).value"
							/>
						</label>
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">Background opacity</span>
							<div class="flex items-center gap-2">
								<input
									type="range" min="0" max="100" step="1"
									class="flex-1 accent-teal-500"
									:value="options.watermarkBgOpacity.value"
									@input="options.watermarkBgOpacity.value = parseInt(($event.target as HTMLInputElement).value)"
								/>
								<span class="text-xs text-neutral-300 w-8 text-right">{{ options.watermarkBgOpacity.value }}%</span>
							</div>
						</label>
					</template>

					<!-- Image options -->
					<template v-else>
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">PNG file (max 5 MB)</span>
							<input
								type="file"
								accept="image/png"
								class="text-xs text-neutral-300 file:mr-2 file:rounded file:border-0 file:bg-teal-700 file:px-2 file:py-1 file:text-xs file:text-white file:cursor-pointer"
								@change="onWatermarkPngChange"
							/>
						</label>
						<p v-if="options.watermarkUploadError.value" class="text-xs text-red-400">
							{{ options.watermarkUploadError.value }}
						</p>
						<p v-else-if="options.watermarkPngFile.value" class="text-xs text-teal-400">
							✓ {{ options.watermarkPngFile.value.name }}
						</p>
						<p v-else class="text-xs text-neutral-500">
							No file selected — server default will be used if configured.
						</p>
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">Size (% of video width)</span>
							<div class="flex items-center gap-2">
								<input
									type="range"
									min="1"
									max="80"
									step="1"
									class="flex-1 accent-teal-500"
									:value="options.watermarkImageSize.value"
									@input="options.watermarkImageSize.value = parseInt(($event.target as HTMLInputElement).value)"
								/>
								<span class="text-xs text-neutral-300 w-8 text-right">
									{{ options.watermarkImageSize.value }}%
								</span>
							</div>
						</label>
						<label class="flex flex-col gap-0.5">
							<span class="text-xs text-neutral-400">Image opacity</span>
							<div class="flex items-center gap-2">
								<input
									type="range" min="0" max="100" step="1"
									class="flex-1 accent-teal-500"
									:value="options.watermarkImageOpacity.value"
									@input="options.watermarkImageOpacity.value = parseInt(($event.target as HTMLInputElement).value)"
								/>
								<span class="text-xs text-neutral-300 w-8 text-right">{{ options.watermarkImageOpacity.value }}%</span>
							</div>
						</label>
					</template>

					<!-- Position picker -->
					<div class="flex items-start gap-4">
						<div class="flex flex-col gap-1">
							<span class="text-xs text-neutral-400">Position</span>
							<WatermarkPositionPicker
								v-model="options.watermarkPosition.value"
							/>
						</div>
						<label class="flex flex-col gap-1">
							<span class="text-xs text-neutral-400">Edge offset (px)</span>
							<input
								type="number"
								min="0"
								max="200"
								step="1"
								class="input-sm w-20"
								:value="options.watermarkMargin.value"
								@change="options.watermarkMargin.value = Math.max(0, parseInt(($event.target as HTMLInputElement).value) || 0)"
							/>
						</label>
					</div>
				</template>
			</div>
		</div>
	</div>
</template>

<style scoped>
@reference "tailwindcss";

.input-sm {
	@apply bg-neutral-700 border border-neutral-600 rounded px-2 py-1 text-xs text-neutral-100 w-full focus:outline-none focus:border-teal-500;
}
</style>
