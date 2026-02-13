import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { ReactQueryDevtools } from '@tanstack/react-query-devtools'
import { Toaster } from 'sonner'
import React from 'react'

// Create a client
const queryClient = new QueryClient({
    defaultOptions: {
        queries: {
            retry: 1,
            refetchOnWindowFocus: false,
            staleTime: 30 * 1000, // 30 seconds
        },
    },
})

interface ProvidersProps {
    children: React.ReactNode
}

import { ThemeProvider } from '@/components/theme-provider'

export function Providers({ children }: ProvidersProps) {
    return (
        <QueryClientProvider client={queryClient}>
            <ThemeProvider defaultTheme="dark" storageKey="vite-ui-theme">
                {children}
                {import.meta.env.DEV && <ReactQueryDevtools initialIsOpen={false} />}
                <Toaster richColors position="top-center" closeButton />
            </ThemeProvider>
        </QueryClientProvider>
    )
}
