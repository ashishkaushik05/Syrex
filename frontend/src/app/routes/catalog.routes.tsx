import { PermissionGuard } from '@/components/auth/permission-guard'
import { PERMISSIONS } from '@/features/auth/permissions'
import { RouteObject } from 'react-router-dom'
import { Suspense, lazy } from 'react'
import { AppLoader } from '@/components/layout/app-loader'
import { queryClient } from '@/app/query-client'
import { queryKeys } from '@/lib/query-keys'
import { catalog } from '@/api/sdk/catalog'

// Lazy load pages
const ProductListPage = lazy(() => import('@/pages/catalog/product-list-page'))
const ProductCreatePage = lazy(() => import('@/pages/catalog/product-create-page'))
const ProductEditPage = lazy(() => import('@/pages/catalog/product-edit-page'))

export const catalogRoutes: RouteObject[] = [
  {
    path: 'products',
    loader: async ({ request }) => {
      const url = new URL(request.url)
      const limit = Number(url.searchParams.get('limit')) || 10
      const page = Number(url.searchParams.get('page')) || 1
      const offset = (page - 1) * limit
      const search = url.searchParams.get('q') || undefined

      const params = { limit, offset, search }

      return queryClient.ensureQueryData({
        queryKey: queryKeys.catalog.list(params),
        queryFn: () => catalog.list(params),
      })
    },
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.CATALOG.READ]}>
          <ProductListPage />
        </PermissionGuard>
      </Suspense>
    ),
  },
  {
    path: 'products/new',
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.CATALOG.WRITE]}>
          <ProductCreatePage />
        </PermissionGuard>
      </Suspense>
    ),
  },
  {
    path: 'products/:id/edit',
    loader: async ({ params }) => {
      if (!params.id) return null
      return queryClient.ensureQueryData({
        queryKey: queryKeys.catalog.detail(params.id),
        queryFn: () => catalog.get(params.id!),
      })
    },
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.CATALOG.WRITE]}>
          <ProductEditPage />
        </PermissionGuard>
      </Suspense>
    ),
  },
]
