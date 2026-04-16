import { ref, computed } from 'vue'
import type { AppSettings } from './useSettings'

export interface CropRect {
	x: number
	y: number
	width: number
	height: number
}

export type WatermarkPosition =
	| 'top-left' | 'top-center' | 'top-right'
	| 'middle-left' | 'center' | 'middle-right'
	| 'bottom-left' | 'bottom-center' | 'bottom-right'

export interface WatermarkConfig {
	enabled: boolean
	type: 'text' | 'image'
	text?: string
	color?: string
	fontSize?: number
	margin?: number
	/** PNG watermark size as a percentage of the video width (1–100). Default 15. */
	imageSize?: number
	position: WatermarkPosition
	/** Background color for text watermark box (hex). Default #000000. */
	backgroundColor?: string
	/** Text opacity 0–100. Default 85. */
	textOpacity?: number
	/** Background box opacity 0–100. Default 40. */
	backgroundOpacity?: number
	/** Image watermark opacity 0–100. Default 100. */
	imageOpacity?: number
}

export interface ProcessingOptions {
	crop?: CropRect | null
	maxWidth?: number | null
	watermark?: WatermarkConfig | null
}

export const MAX_WIDTH_PRESETS = [
	{ label: 'Original', value: null },
	{ label: '1080p', value: 1920 },
	{ label: '720p', value: 1280 },
	{ label: '480p', value: 854 },
] as const

export type CropAspectRatio = 'free' | '1:1' | '16:9' | '9:16' | '4:3' | '3:4'

export function useImageOptions(settings: AppSettings | null) {
	// Crop
	const cropEnabled = ref(false)
	const crop = ref<CropRect>({ x: 0, y: 0, width: 1, height: 1 })
	const cropAspectRatio = ref<CropAspectRatio>('free')

	// Resolution
	const maxWidth = ref<number | null>(null)

	// Watermark — seed from server defaults if present
	const def = settings?.watermark
	const watermarkEnabled = ref(!!(def?.text || def?.type))
	const watermarkType = ref<'text' | 'image'>(
		def?.type === 'image' ? 'image' : 'text',
	)
	const watermarkText = ref(def?.text ?? 'Framesnap')
	const watermarkColor = ref(def?.color ?? '#ffffff')
	const watermarkFontSize = ref(def?.fontSize ?? 24)
	const watermarkMargin = ref<number>(def?.margin ?? 10)
	const watermarkImageSize = ref<number>(def?.imageSize ?? 15)
	const watermarkPosition = ref<WatermarkPosition>(
		(def?.position as WatermarkPosition) ?? 'bottom-right',
	)
	const watermarkPngFile = ref<File | null>(null)
	const isUploadingWatermark = ref(false)
	const watermarkUploadError = ref<string | null>(null)

	// Opacity & color controls — seeded from server defaults
	const watermarkBgColor = ref(def?.bgColor ?? '#000000')
	const watermarkTextOpacity = ref(def?.textOpacity ?? 85)
	const watermarkBgOpacity = ref(def?.bgOpacity ?? 40)
	const watermarkImageOpacity = ref(def?.imageOpacity ?? 100)

	// If the server locks the watermark, users cannot disable it.
	const watermarkLocked = computed(() => settings?.watermark?.locked ?? false)

	async function uploadWatermarkPng(sessionId: string, file: File): Promise<boolean> {
		isUploadingWatermark.value = true
		watermarkUploadError.value = null
		try {
			const form = new FormData()
			form.append('file', file)
			await $fetch(`/api/session/${sessionId}/watermark`, {
				method: 'POST',
				body: form,
			})
			watermarkPngFile.value = file
			return true
		} catch (e: unknown) {
			watermarkUploadError.value = e instanceof Error ? e.message : 'Upload failed'
			return false
		} finally {
			isUploadingWatermark.value = false
		}
	}

	function toProcessingOptions(): ProcessingOptions {
		const opts: ProcessingOptions = {}

		if (cropEnabled.value && isMeaningfulCrop(crop.value)) {
			opts.crop = { ...crop.value }
		}

		if (maxWidth.value !== null) {
			opts.maxWidth = maxWidth.value
		}

		const wmEnabled = watermarkLocked.value || watermarkEnabled.value
		if (wmEnabled) {
			opts.watermark = {
				enabled: true,
				type: watermarkType.value,
				text: watermarkText.value,
				color: watermarkColor.value,
				fontSize: watermarkFontSize.value,
				margin: watermarkMargin.value,
				imageSize: watermarkImageSize.value,
				position: watermarkPosition.value,
				backgroundColor: watermarkBgColor.value,
				textOpacity: watermarkTextOpacity.value,
				backgroundOpacity: watermarkBgOpacity.value,
				imageOpacity: watermarkImageOpacity.value,
			}
		}

		return opts
	}

	return {
		// Crop
		cropEnabled,
		crop,
		cropAspectRatio,
		// Resolution
		maxWidth,
		// Watermark
		watermarkEnabled,
		watermarkLocked,
		watermarkType,
		watermarkText,
		watermarkColor,
		watermarkFontSize,
		watermarkMargin,
		watermarkImageSize,
		watermarkPosition,
		watermarkPngFile,
		isUploadingWatermark,
		watermarkUploadError,
		uploadWatermarkPng,
		watermarkBgColor,
		watermarkTextOpacity,
		watermarkBgOpacity,
		watermarkImageOpacity,
		toProcessingOptions,
	}
}

function isMeaningfulCrop(c: CropRect): boolean {
	return (
		c.width > 0.01 &&
		c.height > 0.01 &&
		(c.x > 0.001 || c.y > 0.001 || c.width < 0.999 || c.height < 0.999)
	)
}
