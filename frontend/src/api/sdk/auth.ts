import { api } from '../../lib/api'
import type { LoginRequest, CreateUserRequest, AuthMeResponse } from '../types'

export const auth = {
  register: async (data: CreateUserRequest): Promise<void> => {
    // Return the response data so we can get the ID of the created user
    const { data: res } = await api.post('/auth/users', data)
    return res
  },

  login: async (data: LoginRequest): Promise<{ status: string; token: string }> => {
    const { data: res } = await api.post<{ status: string; token: string }>('/auth/login', data)
    return res
  },

  logout: async (): Promise<void> => {
    await api.post('/auth/logout')
  },

  getMe: async (): Promise<AuthMeResponse> => {
    const { data } = await api.get<AuthMeResponse>('/auth/me')
    return data
  },
}
