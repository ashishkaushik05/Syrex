import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import {
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from '@/components/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { toast } from "sonner";
import { complaints } from '@/api/sdk/complaints'
import { orgs } from '@/api/sdk/org'
import { UserProfile } from '@/api/types'
import { zodResolver } from '@hookform/resolvers/zod'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { Loader2 } from 'lucide-react'
import { useForm } from 'react-hook-form'
import * as z from 'zod'
import { useAuth } from '@/hooks/use-auth'

const formSchema = z.object({
  assigned_engineer: z.string().uuid({ message: 'Please select an engineer' }),
  assigned_asi: z.string().uuid().optional(),
})

type FormValues = z.infer<typeof formSchema>

interface AssignEngineerDialogProps {
  complaintId: string
  open: boolean
  onOpenChange: (open: boolean) => void
  currentAssignedEngineer?: string | null
}

export function AssignEngineerDialog({
  complaintId,
  open,
  onOpenChange,
  currentAssignedEngineer,
  // We might want to pass orgId to filter users correctly
}: AssignEngineerDialogProps) {
  const queryClient = useQueryClient()
  const { organizations } = useAuth()

  // Helper to get current org ID - simplified
  const currentOrgId = organizations?.[0]?.id // Fallback to first org

  // Fetch users from the current organization to assign
  const { data: users, isLoading: isLoadingUsers } = useQuery({
    queryKey: ['org-users', currentOrgId],
    queryFn: () => (currentOrgId ? orgs.listUsers(currentOrgId) : Promise.resolve([])),
    enabled: !!currentOrgId && open,
  })

  const form = useForm<FormValues>({
    resolver: zodResolver(formSchema),
    defaultValues: {
      assigned_engineer: currentAssignedEngineer || '',
    },
  })

  const assignMutation = useMutation({
    mutationFn: (values: FormValues) =>
      complaints.assignEngineer(complaintId, {
        assigned_engineer: values.assigned_engineer,
        assigned_asi: values.assigned_asi || null,
      }),
    onSuccess: () => {
      toast.success('Engineer Assigned', {
        description: 'The complaint has been assigned successfully.',
      })
      queryClient.invalidateQueries({ queryKey: ['complaints'] })
      onOpenChange(false)
      form.reset()
    },
    onError: (error: any) => {
      toast.error('Assignment Failed', {
        description: error.response?.data?.message || 'Could not assign engineer',
      })
    },
  })

  function onSubmit(values: FormValues) {
    assignMutation.mutate(values)
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>Assign Engineer</DialogTitle>
          <DialogDescription>Select an engineer to handle this complaint.</DialogDescription>
        </DialogHeader>

        <Form {...form}>
          <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
            <FormField
              control={form.control}
              name="assigned_engineer"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Engineer</FormLabel>
                  <Select onValueChange={field.onChange} defaultValue={field.value}>
                    <FormControl>
                      <SelectTrigger>
                        <SelectValue placeholder="Select engineer" />
                      </SelectTrigger>
                    </FormControl>
                    <SelectContent>
                      {isLoadingUsers ? (
                        <SelectItem value="loading" disabled>
                          Loading users...
                        </SelectItem>
                      ) : (
                        users?.map((u: UserProfile) => (
                          <SelectItem key={u.id} value={u.id}>
                            {u.name || u.phone || u.email}
                          </SelectItem>
                        ))
                      )}
                    </SelectContent>
                  </Select>
                  <FormMessage />
                </FormItem>
              )}
            />

            <DialogFooter>
              <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
                Cancel
              </Button>
              <Button type="submit" disabled={assignMutation.isPending}>
                {assignMutation.isPending && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
                Assign
              </Button>
            </DialogFooter>
          </form>
        </Form>
      </DialogContent>
    </Dialog>
  )
}
