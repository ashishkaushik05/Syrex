import { api } from "@/lib/api"

export interface User {
  id: string
  email: string
  firstName?: string
  lastName?: string
  roles: string[]
}

export interface AddUserToOrgDto {
    userId: string
    roles: string[]
}

export const userService = {
  getUsers: async (orgId: string) => {
    // Assuming backend endpoint /orgs/:id/users based on generic REST or specific requirement
    const response = await api.get<{ data: User[] }>(`/orgs/${orgId}/users`)
    return response.data.data
  },

  addUserToOrg: async (orgId: string, data: AddUserToOrgDto) => {
    const response = await api.post(`/orgs/${orgId}/users`, data)
    return response.data
  },

  removeUserFromOrg: async (orgId: string, userId: string) => {
    const response = await api.delete(`/orgs/${orgId}/users/${userId}`)
    return response.data
  },
}
