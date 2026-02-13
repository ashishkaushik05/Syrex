import { api } from "@/lib/api"

export interface Org {
  id: string
  name: string
  slug: string
  type: 'CLIENT' | 'SERVICE_PROVIDER' | 'VENDOR'
  status: 'active' | 'inactive'
  createdAt: string
  updatedAt: string
}

export interface CreateOrgDto {
  name: string
  slug: string
  type: Org['type']
}

export interface UpdateOrgDto {
  name?: string
  slug?: string
  status?: Org['status']
}

export const orgService = {
  getOrgs: async () => {
    const response = await api.get<{ data: Org[] }>('/orgs')
    return response.data.data
  },

  getOrg: async (id: string) => {
    const response = await api.get<{ data: Org }>(`/orgs/${id}`)
    return response.data.data
  },

  createOrg: async (data: CreateOrgDto) => {
    const response = await api.post<{ data: Org }>('/orgs', data)
    return response.data.data
  },

  updateOrg: async (id: string, data: UpdateOrgDto) => {
    const response = await api.patch<{ data: Org }>(`/orgs/${id}`, data)
    return response.data.data
  },

  deleteOrg: async (id: string) => {
    const response = await api.delete<{ success: boolean }>(`/orgs/${id}`)
    return response.data.success
  },
}
