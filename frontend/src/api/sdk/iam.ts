import { api } from '../../lib/api'
import type {
  Role,
  Permission,
  CreateRoleRequest,
  CreatePermissionRequest,
  PaginatedResponse,
  UUID,
  PaginationParams,
} from '../types'

export const iam = {
  roles: {
    list: async (pagination?: PaginationParams): Promise<PaginatedResponse<Role>> => {
      const { data } = await api.get<PaginatedResponse<Role>>('/iam/roles', { params: pagination })
      return data
    },

    create: async (data: CreateRoleRequest): Promise<Role> => {
      const { data: res } = await api.post<Role>('/iam/roles', data)
      return res
    },

    get: async (id: UUID): Promise<Role> => {
      const { data } = await api.get<Role>(`/iam/roles/${id}`)
      return data
    },

    listPermissions: async (
      id: UUID,
      pagination?: PaginationParams,
    ): Promise<PaginatedResponse<Permission>> => {
      const { data } = await api.get<PaginatedResponse<Permission>>(
        `/iam/roles/${id}/permissions`,
        { params: pagination },
      )
      return data
    },

    attachPermission: async (id: UUID, permissionId: UUID): Promise<void> => {
      await api.post(`/iam/roles/${id}/permissions`, { permission_id: permissionId })
    },

    detachPermission: async (id: UUID, permissionId: UUID): Promise<void> => {
      await api.delete(`/iam/roles/${id}/permissions/${permissionId}`)
    },
  },

  permissions: {
    list: async (pagination?: PaginationParams): Promise<PaginatedResponse<Permission>> => {
      const { data } = await api.get<PaginatedResponse<Permission>>('/iam/permissions', {
        params: pagination,
      })
      return data
    },

    create: async (data: CreatePermissionRequest): Promise<Permission> => {
      const { data: res } = await api.post<Permission>('/iam/permissions', data)
      return res
    },

    get: async (id: UUID): Promise<Permission> => {
      const { data } = await api.get<Permission>(`/iam/permissions/${id}`)
      return data
    },
  },

  assignRole: async (orgId: UUID, userId: UUID, roleId: UUID): Promise<void> => {
    await api.post(`/orgs/${orgId}/users/${userId}/roles`, { role_id: roleId })
  },

  unassignRole: async (orgId: UUID, userId: UUID, roleId: UUID): Promise<void> => {
    await api.delete(`/orgs/${orgId}/users/${userId}/roles/${roleId}`)
  },
}
