import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { outlets } from '@/api/sdk/outlet'
import { queryKeys } from '@/lib/query-keys'
import { CreateOutletRequest, UpdateOutletRequest, ListOutletsQuery } from '@/api/types'

export const useOutlets = (params?: ListOutletsQuery) => {
  return useQuery({
    queryKey: queryKeys.outlets.list(params || {}),
    queryFn: () => outlets.list(params),
  })
}

export const useOutlet = (id: string) => {
  return useQuery({
    queryKey: queryKeys.outlets.detail(id),
    queryFn: () => outlets.get(id),
    enabled: !!id,
  })
}

export const useCreateOutlet = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: CreateOutletRequest) => outlets.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.outlets.lists() })
    },
  })
}

export const useUpdateOutlet = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateOutletRequest }) =>
      outlets.update(id, data),
    onSuccess: (_, { id }) => {
      queryClient.invalidateQueries({ queryKey: queryKeys.outlets.detail(id) })
      queryClient.invalidateQueries({ queryKey: queryKeys.outlets.lists() })
    },
  })
}

export const useDeleteOutlet = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (id: string) => outlets.delete(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.outlets.lists() })
    },
  })
}
