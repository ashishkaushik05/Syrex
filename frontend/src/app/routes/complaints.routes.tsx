import { PermissionGuard } from '@/components/auth/permission-guard'
import { PERMISSIONS } from '@/features/auth/permissions'
import { RouteObject } from 'react-router-dom'
import { Suspense, lazy } from 'react'
import { AppLoader } from '@/components/layout/app-loader'
import { queryClient } from '@/app/query-client'
import { complaintKeys } from '@/features/complaints/api/complaint-queries'
import { complaints } from '@/api/sdk/complaints'

// Lazy load pages
const ComplaintListPage = lazy(() => import('@/pages/complaints/complaint-list-page'))
const ComplaintCreatePage = lazy(() => import('@/pages/complaints/complaint-create-page'))
const ComplaintDetailPage = lazy(() => import('@/pages/complaints/complaint-detail-page'))

export const complaintRoutes: RouteObject[] = [
  {
    path: 'complaints',
    loader: async ({ request }) => {
      const url = new URL(request.url)
      const limit = Number(url.searchParams.get('limit')) || 10
      const offset = Number(url.searchParams.get('offset')) || 0
      const search = url.searchParams.get('search') || undefined

      const params = { limit, offset, search }

      return queryClient.ensureQueryData({
        queryKey: complaintKeys.list(JSON.stringify(params)),
        queryFn: () => complaints.list(params),
      })
    },
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.COMPLAINT.READ]}>
          <ComplaintListPage />
        </PermissionGuard>
      </Suspense>
    ),
  },
  {
    path: 'complaints/new',
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.COMPLAINT.WRITE]}>
          <ComplaintCreatePage />
        </PermissionGuard>
      </Suspense>
    ),
  },
  {
    path: 'complaints/:id',
    loader: async ({ params }) => {
      if (!params.id) return null
      return queryClient.ensureQueryData({
        queryKey: complaintKeys.detail(params.id),
        queryFn: () => complaints.get(params.id!),
      })
    },
    element: (
      <Suspense fallback={<AppLoader />}>
        <PermissionGuard permissions={[PERMISSIONS.COMPLAINT.READ]}>
          <ComplaintDetailPage />
        </PermissionGuard>
      </Suspense>
    ),
  },
]
