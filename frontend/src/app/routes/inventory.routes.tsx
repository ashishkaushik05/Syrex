import { PermissionGuard } from '@/components/auth/permission-guard'
import { PERMISSIONS } from '@/features/auth/permissions'
import { RouteObject } from 'react-router-dom'
import { Suspense, lazy } from 'react'
import { AppLoader } from '@/components/layout/app-loader'
import { queryClient } from '@/app/query-client'
import { queryKeys } from '@/lib/query-keys'
import { inventory } from '@/api/sdk/inventory'

// Lazy load pages
const InventoryListPage = lazy(() => import('@/pages/inventory/inventory-list-page'))
const BatchCreateAssetPage = lazy(() => import('@/pages/inventory/batch-create-asset-page'))
const AssetDetailPage = lazy(() => import('@/pages/inventory/asset-detail-page'))

export const inventoryRoutes: RouteObject[] = [
  {
    path: 'inventory',
    loader: async ({ request }) => {
      const url = new URL(request.url)
      const limit = Number(url.searchParams.get('limit')) || 20
      const page = Number(url.searchParams.get('page')) || 1
      const offset = (page - 1) * limit
      const search = url.searchParams.get('q') || undefined

      const params = { limit, offset, search }

      return queryClient.ensureQueryData({
        queryKey: queryKeys.inventory.list(params),
        queryFn: () => inventory.list(params),
      })
    },
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.ASSETS.READ]}>
          <InventoryListPage />
        </PermissionGuard>
      </Suspense>
    ),
  },
  {
    path: 'inventory/batch-create',
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.ASSETS.WRITE]}>
          <BatchCreateAssetPage />
        </PermissionGuard>
      </Suspense>
    ),
  },
  {
    path: 'inventory/:id',
    loader: async ({ params }) => {
      if (!params.id) return null
      return queryClient.ensureQueryData({
        queryKey: queryKeys.inventory.detail(params.id),
        queryFn: () => inventory.get(params.id!),
      })
    },
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.ASSETS.READ]}>
          <AssetDetailPage />
        </PermissionGuard>
      </Suspense>
    ),
  },
]
