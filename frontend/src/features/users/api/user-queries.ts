import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query"
import { userService, AddUserToOrgDto } from "./user-service"
import { queryKeys } from "@/lib/query-keys"

export const useUsers = (orgId: string) => {
  return useQuery({
    queryKey: queryKeys.users.list(orgId),
    queryFn: () => userService.getUsers(orgId),
    enabled: !!orgId,
  })
}

export const useAddUserToOrg = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ orgId, data }: { orgId: string; data: AddUserToOrgDto }) =>
      userService.addUserToOrg(orgId, data),
    onSuccess: (_, { orgId }) => {
      queryClient.invalidateQueries({ queryKey: queryKeys.users.list(orgId) })
    },
  })
}

export const useRemoveUserFromOrg = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ orgId, userId }: { orgId: string; userId: string }) =>
      userService.removeUserFromOrg(orgId, userId),
    onSuccess: (_, { orgId }) => {
      queryClient.invalidateQueries({ queryKey: queryKeys.users.list(orgId) })
    },
  })
}
