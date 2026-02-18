import { PermissionGuard } from '@/components/auth/permission-guard'
import { PERMISSIONS } from '@/features/auth/permissions'
import { RouteObject } from 'react-router-dom'
import { Suspense, lazy } from 'react'
import { AppLoader } from '@/components/layout/app-loader'
import { queryClient } from '@/app/query-client'
import { queryKeys } from '@/lib/query-keys'
import { outlets } from '@/api/sdk/outlet'

// Lazy load pages
const OutletListPage = lazy(() => import('@/pages/outlets/outlet-list-page'))
const OutletCreatePage = lazy(() => import('@/pages/outlets/outlet-create-page'))
const OutletEditPage = lazy(() => import('@/pages/outlets/outlet-edit-page'))
const OutletDetailsPage = lazy(() => import('@/pages/outlets/outlet-details-page'))

export const outletRoutes: RouteObject[] = [
  {
    path: 'outlets',
    loader: async ({ request }) => {
      const url = new URL(request.url)
      const limit = Number(url.searchParams.get('limit')) || 10
      const page = Number(url.searchParams.get('page')) || 1
      const offset = (page - 1) * limit
      const search = url.searchParams.get('q') || undefined

      const params = { limit, offset, search }

      return queryClient.ensureQueryData({
        queryKey: queryKeys.outlets.list(params),
        queryFn: () => outlets.list(params),
      })
    },
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.OUTLET.READ]}>
          <OutletListPage />
        </PermissionGuard>
      </Suspense>
    ),
  },
  {
    path: 'outlets/new',
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.OUTLET.WRITE]}>
          <OutletCreatePage />
        </PermissionGuard>
      </Suspense>
    ),
  },
  {
    path: 'outlets/:id/edit',
    loader: async ({ params }) => {
      if (!params.id) return null
      return queryClient.ensureQueryData({
        queryKey: queryKeys.outlets.detail(params.id),
        queryFn: () => outlets.get(params.id!),
      })
    },
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.OUTLET.WRITE]}>
          <OutletEditPage />
        </PermissionGuard>
      </Suspense>
    ),
  },
  {
    path: 'outlets/:id',
    loader: async ({ params }) => {
      if (!params.id) return null
      return queryClient.ensureQueryData({
        queryKey: queryKeys.outlets.detail(params.id),
        queryFn: () => outlets.get(params.id!),
      })
    },
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.OUTLET.READ]}>
          <OutletDetailsPage />
        </PermissionGuard>
      </Suspense>
    ),
  },
]
