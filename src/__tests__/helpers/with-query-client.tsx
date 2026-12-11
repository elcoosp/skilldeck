import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { act, renderHook, waitFor } from '@testing-library/react'

export function createTestQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: { retry: false, staleTime: Infinity, gcTime: Infinity },
      mutations: { retry: false }
    }
  })
}

export function wrapper(client: QueryClient) {
  // biome-ignore lint/correctness/noComponentHookFactories: testing-library wrapper() must return a component bound to the given client
  return function TestWrapper({ children }: { children: React.ReactNode }) {
    return <QueryClientProvider client={client}>{children}</QueryClientProvider>
  }
}

export { act, renderHook, waitFor }
