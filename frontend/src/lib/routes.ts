export const routes = {
  dashboard: {
    root: '/',
  },
  auth: {
    login: '/login',
    forbidden: '/forbidden',
  },
  org: {
    list: '/org',
    create: '/org/new',
    details: (id: string) => `/org/${id}`,
  },
  settings: {
    root: '/settings',
    users: '/settings/users',
    roles: '/settings/roles',
    roleDetails: (id: string) => `/settings/roles/${id}`,
  },
  catalog: {
    list: '/products',
    create: '/products/new',
    edit: (id: string) => `/products/${id}/edit`,
  },
  inventory: {
    list: '/inventory',
    batchCreate: '/inventory/batch-create',
    details: (id: string) => `/inventory/${id}`,
    history: '/history',
  },
  outlets: {
    list: '/outlets',
    create: '/outlets/new',
    details: (id: string) => `/outlets/${id}`,
    edit: (id: string) => `/outlets/${id}/edit`,
  },
  complaints: {
    list: '/complaints',
    create: '/complaints/new',
    details: (id: string) => `/complaints/${id}`,
  },
}
