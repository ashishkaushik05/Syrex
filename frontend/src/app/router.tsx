import { createBrowserRouter } from 'react-router-dom'
import { AuthGuard } from '@/components/layout/auth-guard'
import { PublicRoute } from '@/components/layout/public-route'
import LoginPage from '@/pages/auth/login-page'
import DashboardPage from '@/pages/dashboard/dashboard-page'
import DashboardLayout from '@/components/layout/dashboard-layout'

export const router = createBrowserRouter([
    {
        path: '/',
        element: (
            <AuthGuard>
                <DashboardLayout />
            </AuthGuard>
        ),
        children: [
            {
                index: true,
                element: <DashboardPage />,
            },
            // Other routes will go here
        ],
    },
    {
        path: '/login',
        element: (
            <PublicRoute>
                <LoginPage />
            </PublicRoute>
        ),
    },
])
