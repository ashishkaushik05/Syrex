import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { orgs } from '@/api/sdk/org'
import { queryKeys } from '@/lib/query-keys'

export const useUsers = (orgId: string) => {
  return useQuery({
    queryKey: queryKeys.users.list(orgId),
    queryFn: () => orgs.listUsers(orgId),
    enabled: !!orgId,
  })
}

export const useAddUserToOrg = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ orgId, userId }: { orgId: string; userId: string }) =>
      orgs.assignUser(orgId, userId),
    onSuccess: (_, { orgId }) => {
      queryClient.invalidateQueries({ queryKey: queryKeys.users.list(orgId) })
    },
  })
}

export const useRemoveUserFromOrg = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ orgId, userId }: { orgId: string; userId: string }) =>
      orgs.unassignUser(orgId, userId),
    onSuccess: (_, { orgId }) => {
      queryClient.invalidateQueries({ queryKey: queryKeys.users.list(orgId) })
    },
  })
}
