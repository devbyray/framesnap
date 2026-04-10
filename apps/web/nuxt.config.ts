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
			apiBase: process.env.NUXT_PUBLIC_API_BASE ?? 'http://localhost:8080',
		},
	},
})
