import { api } from '@/lib/api'
import { PaginatedResponse } from '@/types/api'
import {
  Complaint,
  CreateComplaintDto,
  UpdateComplaintDto,
  ComplaintListParams,
  AssignComplaintDto,
  ResolveComplaintDto,
  RejectComplaintDto,
} from '../types'

const BASE_URL = '/complaints'

export const complaintService = {
  getComplaints: async (params?: ComplaintListParams) => {
    const response = await api.get<PaginatedResponse<Complaint>>(BASE_URL, { params })
    return response.data
  },

  getComplaint: async (id: string) => {
    const response = await api.get<Complaint>(`${BASE_URL}/${id}`)
    return response.data
  },

  createComplaint: async (data: CreateComplaintDto) => {
    const response = await api.post<Complaint>(BASE_URL, data)
    return response.data
  },

  updateComplaint: async (id: string, data: UpdateComplaintDto) => {
    const response = await api.patch<Complaint>(`${BASE_URL}/${id}`, data)
    return response.data
  },

  assignComplaint: async (id: string, data: AssignComplaintDto) => {
    const response = await api.patch<Complaint>(`${BASE_URL}/${id}/assign`, data)
    return response.data
  },

  resolveComplaint: async (id: string, data: ResolveComplaintDto) => {
    const response = await api.patch<Complaint>(`${BASE_URL}/${id}/resolve`, data)
    return response.data
  },

  rejectComplaint: async (id: string, data: RejectComplaintDto) => {
    const response = await api.patch<Complaint>(`${BASE_URL}/${id}/reject`, data)
    return response.data
  },

  closeComplaint: async (id: string) => {
    const response = await api.patch<Complaint>(`${BASE_URL}/${id}/close`)
    return response.data
  },
}
