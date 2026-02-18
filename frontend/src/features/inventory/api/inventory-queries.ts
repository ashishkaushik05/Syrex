import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { inventory } from '@/api/sdk/inventory'
import { queryKeys } from '@/lib/query-keys'
import {
  ListAssetsQuery,
  CreateAssetRequest,
  UpdateAssetRequest,
  BatchCreateAssetsRequest,
  TransferAssetRequest,
  BatchTransferRequest,
} from '@/api/types'

export const useAssets = (params: ListAssetsQuery = {}) => {
  return useQuery({
    queryKey: queryKeys.inventory.list(params),
    queryFn: () => inventory.list(params),
  })
}

export const useAsset = (id: string) => {
  return useQuery({
    queryKey: queryKeys.inventory.detail(id),
    queryFn: () => inventory.get(id),
    enabled: !!id,
  })
}

export const useCreateAsset = () => {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (data: CreateAssetRequest) => inventory.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.inventory.lists() })
    },
  })
}

export const useUpdateAsset = () => {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateAssetRequest }) =>
      inventory.update(id, data),
    onSuccess: (data) => {
      queryClient.invalidateQueries({ queryKey: queryKeys.inventory.detail(data.id) })
      queryClient.invalidateQueries({ queryKey: queryKeys.inventory.lists() })
    },
  })
}

export const useBatchCreateAssets = () => {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (data: BatchCreateAssetsRequest) => inventory.batchCreate(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.inventory.lists() })
    },
  })
}

export const useTransferAsset = () => {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: TransferAssetRequest }) =>
      inventory.transfer(id, data),
    onSuccess: (_, variables) => {
      queryClient.invalidateQueries({ queryKey: queryKeys.inventory.detail(variables.id) })
      queryClient.invalidateQueries({ queryKey: queryKeys.inventory.lists() })
    },
  })
}

export const useBatchTransferAssets = () => {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (data: BatchTransferRequest) => inventory.batchTransfer(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.inventory.lists() })
    },
  })
}
