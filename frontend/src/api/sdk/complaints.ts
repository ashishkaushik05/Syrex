import {
  AssignEngineerRequest,
  Complaint,
  CreateComplaintRequest,
  CreateWarrantyFromComplaintRequest,
  ListComplaintsQuery,
  PaginatedResponse,
  UUID,
  UpdateComplaintRequest,
} from '@/api/types'
import { api } from '@/lib/api'

const BASE_URL = '/complaints'

export const complaints = {
  /**
   * List complaints with filtering and pagination
   */
  list: async (query?: ListComplaintsQuery): Promise<PaginatedResponse<Complaint>> => {
    const { data } = await api.get(BASE_URL, { params: query })
    return data
  },

  /**
   * Get a single complaint by ID
   */
  get: async (id: UUID): Promise<Complaint> => {
    const { data } = await api.get(`${BASE_URL}/${id}`)
    return data
  },

  /**
   * Create a new complaint
   */
  create: async (request: CreateComplaintRequest): Promise<Complaint> => {
    const { data } = await api.post(BASE_URL, request)
    return data
  },

  /**
   * Update complaint details
   */
  update: async (id: UUID, request: UpdateComplaintRequest): Promise<Complaint> => {
    const { data } = await api.patch(`${BASE_URL}/${id}`, request)
    return data
  },

  /**
   * Assign an engineer to a complaint
   * Requires 'complaint:write' permission and possibly admin/service_head role
   */
  assignEngineer: async (id: UUID, request: AssignEngineerRequest): Promise<Complaint> => {
    const { data } = await api.patch(`${BASE_URL}/${id}/assign`, request)
    return data
  },

  /**
   * Resolve a complaint
   */
  resolve: async (id: UUID): Promise<Complaint> => {
    const { data } = await api.patch(`${BASE_URL}/${id}/resolve`)
    return data
  },

  /**
   * Reject a complaint
   */
  reject: async (id: UUID): Promise<Complaint> => {
    const { data } = await api.patch(`${BASE_URL}/${id}/reject`)
    return data
  },

  /**
   * Close a complaint
   */
  close: async (id: UUID): Promise<Complaint> => {
    const { data } = await api.patch(`${BASE_URL}/${id}/close`)
    return data
  },

  /**
   * Create a warranty claim/record from a complaint
   */
  createWarranty: async (id: UUID, request: CreateWarrantyFromComplaintRequest): Promise<void> => {
    await api.post(`${BASE_URL}/${id}/warranty`, request)
  },

  /**
   * Delete a complaint (Soft delete usually)
   */
  delete: async (id: UUID): Promise<void> => {
    await api.delete(`${BASE_URL}/${id}`)
  },
}
