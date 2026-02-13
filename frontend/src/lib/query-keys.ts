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
}

export const orgKeys = queryKeys.orgs
