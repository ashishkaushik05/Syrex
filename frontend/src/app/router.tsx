import { createBrowserRouter } from 'react-router-dom'
import { AuthGuard } from '@/components/auth/auth-guard'
import { PublicRoute } from '@/components/auth/public-route'
import LoginPage from '@/pages/auth/login-page'
import DashboardPage from '@/pages/dashboard/dashboard-page'
import DashboardLayout from '@/components/layout/dashboard-layout'

import { GlobalError } from '@/components/layout/global-error'
import { DashboardError } from '@/components/layout/dashboard-error'
import { AuthError } from '@/components/layout/auth-error'
import ForbiddenPage from '@/pages/error/forbidden'
import NotFoundPage from '@/pages/error/not-found'
import OrgListPage from '@/pages/org/org-list-page'
import OrgCreatePage from '@/pages/org/org-create-page'
import OrgDetailsPage from '@/pages/org/org-details-page'
import { PermissionGuard } from '@/components/auth/permission-guard'
import { PERMISSIONS } from '@/features/auth/permissions'

export const router = createBrowserRouter([
    {
        path: '/',
        errorElement: <GlobalError />,
        element: (
            <AuthGuard>
                <DashboardLayout />
            </AuthGuard>
        ),
        children: [
            {
                errorElement: <DashboardError />,
                children: [
                    {
                        index: true,
                        element: <DashboardPage />,
                    },
                    {
                        path: 'org',
                        element: (
                            <PermissionGuard permissions={[PERMISSIONS.ORG.VIEW]}>
                                <OrgListPage />
                            </PermissionGuard>
                        ),
                    },
                    {
                        path: 'org/new',
                        element: (
                            <PermissionGuard permissions={[PERMISSIONS.ORG.MANAGE]}>
                                <OrgCreatePage />
                            </PermissionGuard>
                        ),
                    },
                    {
                        path: 'org/:id',
                        element: (
                            <PermissionGuard permissions={[PERMISSIONS.ORG.VIEW]}>
                                <OrgDetailsPage />
                            </PermissionGuard>
                        ),
                    },
                    // Other dashboard routes will go here
                ]
            }
        ],
    },
    {
        path: '/login',
        errorElement: <AuthError />,
        element: (
            <PublicRoute>
                <LoginPage />
            </PublicRoute>
        ),
    },
    {
        path: '/forbidden',
        element: <ForbiddenPage />,
    },
    {
        path: '*',
        element: <NotFoundPage />,
    }
])
