import { api } from '../../lib/api'
import type {
  Outlet,
  CreateOutletRequest,
  UpdateOutletRequest,
  ListOutletsQuery,
  PaginatedResponse,
  UUID,
} from '../types'

export const outlets = {
  list: async (query?: ListOutletsQuery): Promise<PaginatedResponse<Outlet>> => {
    const { data } = await api.get<PaginatedResponse<Outlet>>('/outlets', { params: query })
    return data
  },

  create: async (data: CreateOutletRequest): Promise<Outlet> => {
    const { data: res } = await api.post<Outlet>('/outlets', data)
    return res
  },

  get: async (id: UUID): Promise<Outlet> => {
    const { data } = await api.get<Outlet>(`/outlets/${id}`)
    return data
  },

  update: async (id: UUID, data: UpdateOutletRequest): Promise<Outlet> => {
    const { data: res } = await api.patch<Outlet>(`/outlets/${id}`, data)
    return res
  },

  delete: async (id: UUID): Promise<void> => {
    await api.delete(`/outlets/${id}`)
  },

  restore: async (id: UUID): Promise<void> => {
    await api.post(`/outlets/${id}/restore`)
  },

  batchUpdate: async (data: any): Promise<any> => {
    // BatchUpdateOutletRequest in models?
    const { data: res } = await api.patch('/outlets/batch/update', data)
    return res
  },
}
