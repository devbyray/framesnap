import { vi } from 'vitest'

// Stub Nuxt composables used in the composables under test.
vi.stubGlobal('useRuntimeConfig', () => ({
	public: { apiBase: 'http://localhost:8080' },
}))
