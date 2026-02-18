import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { complaints } from '@/api/sdk/complaints'
import {
  ListComplaintsQuery,
  CreateComplaintRequest,
  UpdateComplaintRequest,
} from '@/api/types'

export const complaintKeys = {
  all: ['complaints'] as const,
  lists: () => [...complaintKeys.all, 'list'] as const,
  list: (filters: string) => [...complaintKeys.lists(), { filters }] as const,
  details: () => [...complaintKeys.all, 'detail'] as const,
  detail: (id: string) => [...complaintKeys.details(), id] as const,
}

export function useComplaints(params?: ListComplaintsQuery) {
  return useQuery({
    queryKey: complaintKeys.list(JSON.stringify(params)),
    queryFn: () => complaints.list(params),
    placeholderData: (previousData: any) => previousData,
  })
}

export function useComplaint(id: string) {
  return useQuery({
    queryKey: complaintKeys.detail(id),
    queryFn: () => complaints.get(id),
    enabled: !!id,
  })
}

export function useCreateComplaint() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (data: CreateComplaintRequest) => complaints.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: complaintKeys.lists() })
    },
  })
}

export function useUpdateComplaint() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateComplaintRequest }) =>
      complaints.update(id, data),
    onSuccess: (data: any) => {
      queryClient.invalidateQueries({ queryKey: complaintKeys.detail(data.id) })
      queryClient.invalidateQueries({ queryKey: complaintKeys.lists() })
    },
  })
}

export function useAssignEngineer() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: ({ id, engineerId, asiId }: { id: string; engineerId: string; asiId?: string }) =>
      complaints.assignEngineer(id, { assigned_engineer: engineerId, assigned_asi: asiId }),
    onSuccess: (data: any) => {
      queryClient.invalidateQueries({ queryKey: complaintKeys.detail(data.id) })
      queryClient.invalidateQueries({ queryKey: complaintKeys.lists() })
    },
  })
}

export function useResolveComplaint() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => complaints.resolve(id),
    onSuccess: (data: any) => {
      queryClient.invalidateQueries({ queryKey: complaintKeys.detail(data.id) })
      queryClient.invalidateQueries({ queryKey: complaintKeys.lists() })
    },
  })
}

export function useRejectComplaint() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => complaints.reject(id),
    onSuccess: (data: any) => {
      queryClient.invalidateQueries({ queryKey: complaintKeys.detail(data.id) })
      queryClient.invalidateQueries({ queryKey: complaintKeys.lists() })
    },
  })
}

export function useCloseComplaint() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => complaints.close(id),
    onSuccess: (data: any) => {
      queryClient.invalidateQueries({ queryKey: complaintKeys.detail(data.id) })
      queryClient.invalidateQueries({ queryKey: complaintKeys.lists() })
    },
  })
}
