import { api } from '@/lib/api'
import { AuthResponse, LoginPayload } from './types'

export const authApi = {
  login: async (data: LoginPayload) => {
    return api.post<AuthResponse>('/auth/login', data)
  },
  
  logout: async () => {
    return api.post('/auth/logout')
  },

  getMe: async () => {
    return api.get<AuthResponse>('/auth/me')
  }
}
