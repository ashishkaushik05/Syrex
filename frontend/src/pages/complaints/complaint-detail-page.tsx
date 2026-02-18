import { PageHeader } from '@/components/layout/page-header'
import { useParams } from 'react-router-dom'
import {
  useComplaint,
  useResolveComplaint,
  useRejectComplaint,
  useCloseComplaint,
} from '@/features/complaints/api/complaint-queries'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { ComplaintStatusChip } from '@/features/complaints/components/complaint-status-chip'
import { Separator } from '@/components/ui/separator'
import { Button } from '@/components/ui/button'
import { format } from 'date-fns'
import { AssignEngineerDialog } from '@/features/complaints/components/assign-engineer-dialog'
import { useState } from 'react'
import { UserPlus, CheckCircle, XCircle } from 'lucide-react'
import { ComplaintStatus } from '@/api/types'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { toast } from 'sonner'

export default function ComplaintDetailPage() {
  const { id } = useParams<{ id: string }>()
  const { data: complaint, isLoading, error } = useComplaint(id!)
  const [assignDialogOpen, setAssignDialogOpen] = useState(false)
  const { mutate: resolveComplaint } = useResolveComplaint()
  const { mutate: rejectComplaint } = useRejectComplaint()
  const { mutate: closeComplaint } = useCloseComplaint()

  if (isLoading) return <div>Loading...</div>
  if (error || !complaint) return <div>Error loading complaint</div>

  const handleResolve = () => {
    resolveComplaint(id!, {
      onSuccess: () => toast.success('Complaint Resolved', { description: 'Complaint marked as resolved' }),
      onError: () => toast.error('Update Failed'),
    })
  }

  const handleReject = () => {
    rejectComplaint(id!, {
      onSuccess: () => toast.success('Complaint Rejected', { description: 'Complaint marked as rejected' }),
      onError: () => toast.error('Update Failed'),
    })
  }

  const handleClose = () => {
    closeComplaint(id!, {
      onSuccess: () => toast.success('Complaint Closed', { description: 'Complaint has been closed' }),
      onError: () => toast.error('Update Failed'),
    })
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title={`Complaint #${complaint.id.slice(0, 8)}`}
        description={`Created on ${format(new Date(complaint.created_at), 'PPP p')}`}
        showBackButton
        actions={
          <div className="flex gap-2">
            {complaint.status === ComplaintStatus.Open && (
              <Button variant="outline" onClick={() => setAssignDialogOpen(true)}>
                <UserPlus className="mr-2 h-4 w-4" />
                Assign Engineer
              </Button>
            )}

            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button>Update Status</Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                {complaint.status === ComplaintStatus.Assigned && (
                  <DropdownMenuItem onClick={handleResolve}>
                    <CheckCircle className="mr-2 h-4 w-4 text-green-500" /> Mark Resolved
                  </DropdownMenuItem>
                )}
                {(complaint.status === ComplaintStatus.Open ||
                  complaint.status === ComplaintStatus.Assigned) && (
                    <DropdownMenuItem onClick={handleReject}>
                      <XCircle className="mr-2 h-4 w-4 text-red-500" /> Mark Rejected
                    </DropdownMenuItem>
                  )}
                {complaint.status === ComplaintStatus.Resolved && (
                  <DropdownMenuItem onClick={handleClose}>
                    <CheckCircle className="mr-2 h-4 w-4 text-gray-500" /> Close Complaint
                  </DropdownMenuItem>
                )}
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
        }
      />

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        {/* Main Details */}
        <div className="md:col-span-2 space-y-6">
          <Card>
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium">Issue Description</CardTitle>
              <ComplaintStatusChip status={complaint.status} />
            </CardHeader>
            <CardContent>
              <div className="mt-4 space-y-2">
                <div className="grid grid-cols-2 gap-4 text-sm">
                  <div>
                    <span className="text-muted-foreground">Type:</span>
                    <span className="ml-2 font-medium capitalize">{complaint.request_type}</span>
                  </div>
                  <div>
                    <span className="text-muted-foreground">Assigned To:</span>
                    <span className="ml-2 font-medium">
                      {complaint.assigned_engineer ? 'Engineer Assigned' : 'Unassigned'}
                    </span>
                  </div>
                </div>
                <Separator className="my-4" />
                <p className="whitespace-pre-wrap">{complaint.description}</p>
              </div>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle className="text-base">Asset Information</CardTitle>
            </CardHeader>
            <CardContent>
              <dl className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                <div>
                  <dt className="text-sm font-medium text-muted-foreground">Asset ID</dt>
                  <dd className="text-sm">{complaint.asset_id}</dd>
                </div>
                <div>
                  <dt className="text-sm font-medium text-muted-foreground">Outlet ID</dt>
                  <dd className="text-sm">{complaint.outlet_id || 'N/A'}</dd>
                </div>
              </dl>
            </CardContent>
          </Card>
        </div>

        {/* Sidebar / Customer Info */}
        <div className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle className="text-base">Customer Details</CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              <div>
                <div className="text-sm font-medium text-muted-foreground">Name</div>
                <div className="font-medium">{complaint.customer_name}</div>
              </div>
              <div>
                <div className="text-sm font-medium text-muted-foreground">Phone</div>
                <div>{complaint.customer_phone}</div>
                {complaint.alternate_phone && (
                  <div className="text-xs text-muted-foreground">
                    Alt: {complaint.alternate_phone}
                  </div>
                )}
              </div>
              <div>
                <div className="text-sm font-medium text-muted-foreground">Address</div>
                <div className="text-sm whitespace-pre-wrap">
                  {[complaint.address, complaint.city, complaint.state, complaint.pincode]
                    .filter(Boolean)
                    .join(', ')}
                </div>
              </div>
            </CardContent>
          </Card>
        </div>
      </div>

      <AssignEngineerDialog
        complaintId={complaint.id}
        open={assignDialogOpen}
        onOpenChange={setAssignDialogOpen}
        currentAssignedEngineer={complaint.assigned_engineer}
      />
    </div>
  )
}
