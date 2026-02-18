import { Badge } from '@/components/ui/badge'
import { ComplaintStatus } from '../types'

interface ComplaintStatusBadgeProps {
  status: ComplaintStatus
}

export function ComplaintStatusBadge({ status }: ComplaintStatusBadgeProps) {
  let variant: 'default' | 'secondary' | 'destructive' | 'outline' = 'default'

  switch (status) {
    case ComplaintStatus.OPEN:
      variant = 'destructive'
      break
    case ComplaintStatus.ASSIGNED:
    case ComplaintStatus.IN_PROGRESS:
      variant = 'secondary' // Or a custom yellow/blue if we had it
      break
    case ComplaintStatus.RESOLVED:
    case ComplaintStatus.CLOSED:
      variant = 'outline' // Or success green
      break
    case ComplaintStatus.REJECTED:
      variant = 'outline'
      break
  }

  return <Badge variant={variant}>{status}</Badge>
}
