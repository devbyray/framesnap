import tailwindcss from '@tailwindcss/vite'

// https://nuxt.com/docs/api/configuration/nuxt-config
export default defineNuxtConfig({
	compatibilityDate: '2025-07-15',
	devtools: { enabled: true },

	modules: ['@vite-pwa/nuxt'],

	app: {
		head: {
			title: 'Framesnap',
			link: [
				{ rel: 'icon', href: '/favicon.ico', sizes: '48x48' },
				{ rel: 'icon', href: '/framesnap.svg', sizes: 'any', type: 'image/svg+xml' },
				{ rel: 'apple-touch-icon', href: '/apple-touch-icon-180x180.png' },
			],
		},
	},

	pwa: {
		registerType: 'autoUpdate',
		manifest: {
			name: 'Framesnap',
			short_name: 'Framesnap',
			description: 'Extract high-quality PNG frames from videos. Upload, set markers, export.',
			theme_color: '#0f172a',
			background_color: '#0f172a',
			display: 'standalone',
			orientation: 'any',
			icons: [
				{ src: 'pwa-64x64.png', sizes: '64x64', type: 'image/png' },
				{ src: 'pwa-192x192.png', sizes: '192x192', type: 'image/png' },
				{ src: 'pwa-512x512.png', sizes: '512x512', type: 'image/png' },
				{ src: 'maskable-icon-512x512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
			],
		},
		workbox: {
			navigateFallback: null,
			runtimeCaching: [
				{
					// Nuxt build assets are content-hashed — safe to cache forever.
					urlPattern: /\/_nuxt\/.*/i,
					handler: 'CacheFirst',
					options: {
						cacheName: 'nuxt-assets',
						expiration: { maxEntries: 200, maxAgeSeconds: 60 * 60 * 24 * 365 },
					},
				},
				{
					// Thumbnail strip and single frame previews — stale-while-revalidate.
					urlPattern: /\/api\/(thumbnails|frame)\/.*/i,
					handler: 'StaleWhileRevalidate',
					options: {
						cacheName: 'api-previews',
						expiration: { maxEntries: 50, maxAgeSeconds: 60 * 60 },
					},
				},
				{
					// Upload, export and video stream — always fetch from network.
					urlPattern: /\/api\/(upload|export|stream)\/.*/i,
					handler: 'NetworkOnly',
				},
			],
		},
	},

	typescript: {
		strict: true,
	},

	css: ['~/assets/css/main.css'],

	vite: {
		plugins: [tailwindcss()],
	},

	runtimeConfig: {
		public: {
			// Default points to the local dev API.
			// In Docker this is overridden to '' via NUXT_PUBLIC_API_BASE so that
			// relative /api/* URLs are routed through the nginx proxy.
			apiBase: process.env.NUXT_PUBLIC_API_BASE ?? 'http://localhost:8080',
		},
	},
})
