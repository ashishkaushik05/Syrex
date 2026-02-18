import { PERMISSIONS } from '@/features/auth/permissions'
import { routes } from '@/lib/routes'
import {
  LayoutDashboard,
  Building2,
  Package,
  History,
  BookOpen,
  Store,
  AlertCircle,
} from 'lucide-react'

import { PermissionKey } from '@/api/types'

export interface RouteConfig {
  path: string
  title?: string
  icon?: any
  permission?: PermissionKey
  hidden?: boolean
  children?: RouteConfig[]
}

export const sidebarConfig: RouteConfig[] = [
  {
    title: 'Dashboard',
    path: routes.dashboard.root,
    icon: LayoutDashboard,
  },
  {
    title: 'Organization',
    path: routes.org.list,
    icon: Building2,
    permission: PERMISSIONS.ORG.VIEW,
  },

  {
    title: 'Catalog',
    path: routes.catalog.list,
    icon: BookOpen,
    permission: PERMISSIONS.CATALOG.READ,
  },
  {
    title: 'Inventory',
    path: routes.inventory.list,
    icon: Package,
    permission: PERMISSIONS.ASSETS.READ,
  },
  {
    title: 'Outlets',
    path: routes.outlets.list,
    icon: Store,
    permission: PERMISSIONS.OUTLET.READ,
  },
  {
    title: 'History',
    path: routes.inventory.history,
    icon: History,
    permission: PERMISSIONS.AUDIT.VIEW,
  },
  {
    title: 'Complaints',
    path: routes.complaints.list,
    icon: AlertCircle,
    permission: PERMISSIONS.COMPLAINT.READ,
  },
]
