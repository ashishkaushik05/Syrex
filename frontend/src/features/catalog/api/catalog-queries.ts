import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { catalog } from '@/api/sdk/catalog'
import { queryKeys } from '@/lib/query-keys'
import { ListProductsQuery, CreateProductRequest, UpdateProductRequest } from '@/api/types'

export const useProducts = (params: ListProductsQuery = {}) => {
  return useQuery({
    queryKey: queryKeys.catalog.list(params),
    queryFn: () => catalog.list(params),
  })
}

export const useProduct = (id: string) => {
  return useQuery({
    queryKey: queryKeys.catalog.detail(id),
    queryFn: () => catalog.get(id),
    enabled: !!id,
  })
}

export const useCreateProduct = () => {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (data: CreateProductRequest) => catalog.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.catalog.lists() })
    },
  })
}

export const useUpdateProduct = () => {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateProductRequest }) =>
      catalog.update(id, data),
    onSuccess: (data) => {
      queryClient.invalidateQueries({ queryKey: queryKeys.catalog.detail(data.id) })
      queryClient.invalidateQueries({ queryKey: queryKeys.catalog.lists() })
    },
  })
}

export const useDeleteProduct = () => {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => catalog.delete(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.catalog.lists() })
    },
  })
}
