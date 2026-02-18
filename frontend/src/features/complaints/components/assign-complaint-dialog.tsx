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
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { Label } from '@/components/ui/label'
import { useState } from 'react'
import { useAssignComplaint } from '../api/complaint-queries' // Adjust path as needed
import { toast } from 'sonner'
// import { useUsers } from "@/features/users/api/user-queries" // We need a way to list potential assignees

interface AssignComplaintDialogProps {
  complaintId: string
  open: boolean
  onOpenChange: (open: boolean) => void
}

export function AssignComplaintDialog({
  complaintId,
  open,
  onOpenChange,
}: AssignComplaintDialogProps) {
  const [engineerId, setEngineerId] = useState<string>('')
  const { mutate: assignComplaint, isPending } = useAssignComplaint()

  // TODO: Fetch real users/engineers. For now, we mock or allow manual ID entry if needed.
  // Ideally: const { data: engineers } = useUsers({ role: 'ENGINEER' })

  const handleAssign = () => {
    if (!engineerId) return

    assignComplaint(
      {
        id: complaintId,
        data: { engineer_id: engineerId },
      },
      {
        onSuccess: () => {
          toast.success('Complaint assigned successfully')
          onOpenChange(false)
          setEngineerId('')
        },
        onError: () => {
          toast.error('Failed to assign complaint')
        },
      },
    )
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>Assign Complaint</DialogTitle>
          <DialogDescription>Select an engineer to assign this complaint to.</DialogDescription>
        </DialogHeader>
        <div className="grid gap-4 py-4">
          <div className="grid grid-cols-4 items-center gap-4">
            <Label htmlFor="engineer" className="text-right">
              Engineer
            </Label>
            {/* Placeholder Select until we have real user fetching */}
            <div className="col-span-3">
              <Select value={engineerId} onValueChange={setEngineerId}>
                <SelectTrigger>
                  <SelectValue placeholder="Select engineer" />
                </SelectTrigger>
                <SelectContent>
                  {/* Mock data for now */}
                  <SelectItem value="user-1">Engineer One</SelectItem>
                  <SelectItem value="user-2">Engineer Two</SelectItem>
                </SelectContent>
              </Select>
            </div>
          </div>
        </div>
        <DialogFooter>
          <Button onClick={handleAssign} disabled={isPending || !engineerId}>
            {isPending ? 'Assigning...' : 'Assign'}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
