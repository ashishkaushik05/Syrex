import { api } from '../../lib/api'
import type {
  Organization,
  CreateOrgRequest,
  UpdateOrgRequest,
  ListOrgsFilters,
  PaginationParams,
  PaginatedResponse,
  UUID,
  UserProfile,
  OrgHierarchyNode,
} from '../types'

export const orgs = {
  list: async (
    filters?: ListOrgsFilters,
    pagination?: PaginationParams,
  ): Promise<PaginatedResponse<Organization>> => {
    const params = { ...filters, ...pagination }
    const { data } = await api.get<PaginatedResponse<Organization>>('/orgs', { params })
    return data
  },

  create: async (data: CreateOrgRequest): Promise<Organization> => {
    const { data: res } = await api.post<Organization>('/orgs', data)
    return res
  },

  get: async (id: UUID): Promise<Organization> => {
    const { data } = await api.get<Organization>(`/orgs/${id}`)
    return data
  },

  update: async (id: UUID, data: UpdateOrgRequest): Promise<Organization> => {
    const { data: res } = await api.patch<Organization>(`/orgs/${id}`, data)
    return res
  },

  delete: async (id: UUID): Promise<Organization> => {
    const { data } = await api.delete<Organization>(`/orgs/${id}`)
    return data
  },

  restore: async (id: UUID): Promise<Organization> => {
    const { data } = await api.post<Organization>(`/orgs/${id}/restore`)
    return data
  },

  listUsers: async (id: UUID): Promise<UserProfile[]> => {
    const { data } = await api.get<UserProfile[]>(`/orgs/${id}/users`)
    return data
  },

  listForUser: async (userId: UUID): Promise<Organization[]> => {
    const { data } = await api.get<Organization[]>(`/orgs/users/${userId}`)
    return data
  },

  assignUser: async (id: UUID, userId: UUID): Promise<void> => {
    await api.post(`/orgs/${id}/users/${userId}`)
  },

  unassignUser: async (id: UUID, userId: UUID): Promise<void> => {
    await api.delete(`/orgs/${id}/users/${userId}`)
  },

  getHierarchy: async (id: UUID): Promise<OrgHierarchyNode[]> => {
    const { data } = await api.get<OrgHierarchyNode[]>(`/orgs/${id}/hierarchy`)
    return data
  },
}
