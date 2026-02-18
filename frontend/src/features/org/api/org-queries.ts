import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { orgs } from '@/api/sdk/org'
import { CreateOrgRequest, UpdateOrgRequest } from '@/api/types'
import { queryKeys } from '@/lib/query-keys'

export const useOrgs = () => {
  return useQuery({
    queryKey: queryKeys.orgs.all,
    queryFn: () => orgs.list(),
  })
}

export const useOrg = (id: string) => {
  return useQuery({
    queryKey: queryKeys.orgs.detail(id),
    queryFn: () => orgs.get(id),
    enabled: !!id,
  })
}

export const useCreateOrg = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: CreateOrgRequest) => orgs.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.orgs.lists() })
    },
  })
}

export const useUpdateOrg = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateOrgRequest }) => orgs.update(id, data),
    onSuccess: (data) => {
      queryClient.invalidateQueries({ queryKey: queryKeys.orgs.lists() })
      queryClient.invalidateQueries({ queryKey: queryKeys.orgs.detail(data.id) })
    },
  })
}

export const useDeleteOrg = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (id: string) => orgs.delete(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: queryKeys.orgs.lists() })
    },
  })
}
