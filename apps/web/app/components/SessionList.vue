<script setup lang="ts">
import { computed } from 'vue'
import type { SessionItem } from '~/composables/useSessionHistory'

const props = defineProps<{
	sessions: SessionItem[]
	loading: boolean
}>()

const config = useRuntimeConfig()

const emit = defineEmits<{
	open: [sessionId: string, isPhotoOnly: boolean]
}>()

function formatDuration(secs: number): string {
	const m = Math.floor(secs / 60)
	const s = Math.floor(secs % 60)
	return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
}

function formatRelativeDate(unixSeconds: number): string {
	const diff = Date.now() / 1000 - unixSeconds
	if (diff < 60) return 'Just now'
	if (diff < 3600) return `${Math.floor(diff / 60)}m ago`
	if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`
	if (diff < 86400 * 7) return `${Math.floor(diff / 86400)}d ago`
	return new Date(unixSeconds * 1000).toLocaleDateString()
}

function thumbnailSrc(item: SessionItem): string | null {
	if (!item.thumbnailUrl) return null
	return `${config.public.apiBase}${item.thumbnailUrl}`
}

const hasContent = computed(() => props.loading || props.sessions.length > 0)
</script>

<template>
	<section v-if="hasContent" class="w-full max-w-3xl">
		<h2 class="text-lg font-semibold mb-3 text-[var(--color-text)]">Recent Sessions</h2>

		<!-- Loading skeletons -->
		<ul v-if="loading" class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-3">
			<li
				v-for="n in 3"
				:key="n"
				class="rounded-lg overflow-hidden bg-[var(--color-surface)] border border-[var(--color-border)] animate-pulse"
			>
				<div class="w-full aspect-video bg-[var(--color-border)]" />
				<div class="p-3 space-y-2">
					<div class="h-3 bg-[var(--color-border)] rounded w-2/3" />
					<div class="h-3 bg-[var(--color-border)] rounded w-1/2" />
				</div>
			</li>
		</ul>

		<!-- Session cards -->
		<ul v-else class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-3">
			<li
				v-for="item in sessions"
				:key="item.sessionId"
				class="rounded-lg overflow-hidden bg-[var(--color-surface)] border border-[var(--color-border)] flex flex-col"
			>
				<!-- Thumbnail -->
				<div class="w-full aspect-video bg-[var(--color-border)] relative overflow-hidden">
					<img
						v-if="thumbnailSrc(item)"
						:src="thumbnailSrc(item)!"
						alt="Session thumbnail"
						class="w-full h-full object-cover"
					/>
					<div
						v-else
						class="absolute inset-0 flex items-center justify-center text-[var(--color-text-muted)]"
					>
						<svg class="w-10 h-10" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
							<path stroke-linecap="round" stroke-linejoin="round" d="m2.25 15.75 5.159-5.159a2.25 2.25 0 0 1 3.182 0l5.159 5.159m-1.5-1.5 1.409-1.409a2.25 2.25 0 0 1 3.182 0l2.909 2.909M3 3h18M3 21h18" />
						</svg>
					</div>

					<!-- Photo-only badge -->
					<span
						v-if="item.isPhotoOnly"
						class="absolute top-1.5 left-1.5 text-xs font-medium px-1.5 py-0.5 rounded bg-[var(--color-accent)] text-white"
					>
						Photos
					</span>
				</div>

				<!-- Card body -->
				<div class="p-3 flex flex-col gap-1 flex-1">
					<div class="flex items-center justify-between text-xs text-[var(--color-text-muted)]">
						<span v-if="!item.isPhotoOnly">{{ formatDuration(item.duration) }}</span>
						<span v-else>—</span>
						<span v-if="item.width && item.height">{{ item.width }}×{{ item.height }}</span>
					</div>
					<div class="text-xs text-[var(--color-text-muted)]">
						{{ formatRelativeDate(item.createdAt) }}
					</div>
					<button
						class="mt-auto w-full text-sm font-medium py-1.5 rounded bg-[var(--color-accent)] text-white hover:opacity-90 transition-opacity cursor-pointer"
						@click="emit('open', item.sessionId, item.isPhotoOnly)"
					>
						Open
					</button>
				</div>
			</li>
		</ul>
	</section>
</template>
