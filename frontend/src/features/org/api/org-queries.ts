import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query"
import { orgService, CreateOrgDto, UpdateOrgDto } from "./org-service"
import { orgKeys } from "@/lib/query-keys"

export const useOrgs = () => {
  return useQuery({
    queryKey: orgKeys.all,
    queryFn: orgService.getOrgs,
  })
}

export const useOrg = (id: string) => {
  return useQuery({
    queryKey: orgKeys.detail(id),
    queryFn: () => orgService.getOrg(id),
    enabled: !!id,
  })
}

export const useCreateOrg = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: CreateOrgDto) => orgService.createOrg(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: orgKeys.lists() })
    },
  })
}

export const useUpdateOrg = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateOrgDto }) =>
      orgService.updateOrg(id, data),
    onSuccess: (data) => {
      queryClient.invalidateQueries({ queryKey: orgKeys.lists() })
      queryClient.invalidateQueries({ queryKey: orgKeys.detail(data.id) })
    },
  })
}

export const useDeleteOrg = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (id: string) => orgService.deleteOrg(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: orgKeys.lists() })
    },
  })
}
