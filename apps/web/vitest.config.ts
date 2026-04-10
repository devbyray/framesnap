import { defineConfig } from 'vitest/config'
import vue from '@vitejs/plugin-vue'
import { resolve } from 'path'

export default defineConfig({
	plugins: [vue()],
	test: {
		environment: 'happy-dom',
		globals: true,
		setupFiles: ['./app/__tests__/setup.ts'],
		include: ['app/__tests__/**/*.{test,spec}.ts'],
		coverage: {
			provider: 'v8',
			reporter: ['text', 'html'],
			include: ['app/composables/**', 'app/components/**'],
		},
	},
	resolve: {
		alias: {
			'~': resolve(__dirname, './app'),
			'@': resolve(__dirname, './app'),
		},
	},
})
