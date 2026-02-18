import { ListProductsQuery, ListAssetsQuery, ListOutletsQuery } from '@/api/types'

export const queryKeys = {
  auth: {
    all: ['auth'] as const,
    user: () => [...queryKeys.auth.all, 'user'] as const,
    session: () => [...queryKeys.auth.all, 'session'] as const,
  },
  orgs: {
    all: ['orgs'] as const,
    lists: () => [...queryKeys.orgs.all, 'list'] as const,
    list: (filters: string) => [...queryKeys.orgs.lists(), { filters }] as const,
    details: () => [...queryKeys.orgs.all, 'detail'] as const,
    detail: (id: string) => [...queryKeys.orgs.details(), id] as const,
  },
  users: {
    all: ['users'] as const,
    list: (orgId: string) => [...queryKeys.users.all, 'list', orgId] as const,
  },
  catalog: {
    all: ['products'] as const,
    lists: () => [...queryKeys.catalog.all, 'list'] as const,
    list: (filters: ListProductsQuery) => [...queryKeys.catalog.lists(), { filters }] as const,
    details: () => [...queryKeys.catalog.all, 'detail'] as const,
    detail: (id: string) => [...queryKeys.catalog.details(), id] as const,
  },
  inventory: {
    all: ['assets'] as const,
    lists: () => [...queryKeys.inventory.all, 'list'] as const,
    list: (filters: ListAssetsQuery) => [...queryKeys.inventory.lists(), { filters }] as const,
    details: () => [...queryKeys.inventory.all, 'detail'] as const,
    detail: (id: string) => [...queryKeys.inventory.details(), id] as const,
  },
  outlets: {
    all: ['outlets'] as const,
    lists: () => [...queryKeys.outlets.all, 'list'] as const,
    list: (params: ListOutletsQuery) => [...queryKeys.outlets.lists(), { params }] as const,
    details: () => [...queryKeys.outlets.all, 'detail'] as const,
    detail: (id: string) => [...queryKeys.outlets.details(), id] as const,
  },
  complaints: {
    all: ['complaints'] as const,
    lists: () => [...queryKeys.complaints.all, 'list'] as const,
    list: (params: any) => [...queryKeys.complaints.lists(), { params }] as const,
    details: () => [...queryKeys.complaints.all, 'detail'] as const,
    detail: (id: string) => [...queryKeys.complaints.details(), id] as const,
  },
}
