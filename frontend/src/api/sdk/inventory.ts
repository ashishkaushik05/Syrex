import { api } from '../../lib/api'
import type {
  Asset,
  CreateAssetRequest,
  UpdateAssetRequest,
  TransferAssetRequest,
  SellAssetRequest,
  ListAssetsQuery,
  BatchCreateAssetsRequest, // In types.ts now
  BatchTransferRequest, // In types.ts now
  BatchDeleteRequest, // In types.ts now
  PaginatedResponse,
  UUID,
} from '../types'

export const inventory = {
  list: async (query?: ListAssetsQuery): Promise<PaginatedResponse<Asset>> => {
    const { data } = await api.get<PaginatedResponse<Asset>>('/inventory/assets', { params: query })
    return data
  },

  create: async (data: CreateAssetRequest): Promise<Asset> => {
    // Note: create_asset in backend handles multipart, create_asset_json handles json.
    // The handler for POST /inventory/assets calls create_asset_json if guarded by content-type json,
    // or create_asset (multipart) otherwise.
    // We'll use JSON here assuming the backend router handles it correctly based on header.
    // TODO: If image upload is needed, we need a separate method for multipart.
    const { data: res } = await api.post<Asset>('/inventory/assets', data)
    return res
  },

  createMultipart: async (formData: FormData): Promise<Asset> => {
    const { data } = await api.post<Asset>('/inventory/assets', formData, {
      headers: { 'Content-Type': 'multipart/form-data' },
    })
    return data
  },

  batchCreate: async (data: BatchCreateAssetsRequest): Promise<Asset[]> => {
    const { data: res } = await api.post<Asset[]>('/inventory/assets/batch', data)
    return res
  },

  batchTransfer: async (data: BatchTransferRequest): Promise<{ count: number }> => {
    const { data: res } = await api.post<{ count: number }>(
      '/inventory/assets/batch/transfer',
      data,
    )
    return res
  },

  batchDelete: async (data: BatchDeleteRequest): Promise<{ count: number }> => {
    const { data: res } = await api.post<{ count: number }>('/inventory/assets/batch/delete', data)
    return res
  },

  get: async (id: UUID | string): Promise<Asset> => {
    // ID or Serial
    const { data } = await api.get<Asset>(`/inventory/assets/${id}`)
    return data
  },

  update: async (id: UUID, data: UpdateAssetRequest): Promise<Asset> => {
    const { data: res } = await api.patch<Asset>(`/inventory/assets/${id}`, data)
    return res
  },

  transfer: async (id: UUID, data: TransferAssetRequest): Promise<Asset> => {
    const { data: res } = await api.post<Asset>(`/inventory/assets/${id}/transfer`, data)
    return res
  },

  markSold: async (id: UUID, data: SellAssetRequest): Promise<Asset> => {
    const { data: res } = await api.post<Asset>(`/inventory/assets/${id}/sold`, data)
    return res
  },
}
