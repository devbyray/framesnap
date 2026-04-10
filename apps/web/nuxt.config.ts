import tailwindcss from '@tailwindcss/vite'

// https://nuxt.com/docs/api/configuration/nuxt-config
export default defineNuxtConfig({
	compatibilityDate: '2025-07-15',
	devtools: { enabled: true },

	app: {
		head: {
			title: 'Framesnap',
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
