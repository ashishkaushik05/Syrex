import { api } from '../../lib/api'
import type {
  Product,
  CreateProductRequest,
  UpdateProductRequest,
  ListProductsQuery,
  PaginatedResponse,
  UUID,
} from '../types'

export const catalog = {
  list: async (query?: ListProductsQuery): Promise<PaginatedResponse<Product>> => {
    const { data } = await api.get<PaginatedResponse<Product>>('/products', { params: query })
    return data
  },

  create: async (data: CreateProductRequest): Promise<Product> => {
    const { data: res } = await api.post<Product>('/products', data)
    return res
  },

  get: async (id: UUID): Promise<Product> => {
    const { data } = await api.get<Product>(`/products/${id}`)
    return data
  },

  update: async (id: UUID, data: UpdateProductRequest): Promise<Product> => {
    const { data: res } = await api.patch<Product>(`/products/${id}`, data)
    return res
  },

  delete: async (id: UUID): Promise<void> => {
    await api.delete(`/products/${id}`)
  },
}
