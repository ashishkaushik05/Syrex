import { Badge } from '@/components/ui/badge'
import { ComplaintStatus } from '@/api/types'
import { cn } from '@/lib/utils'

interface ComplaintStatusChipProps {
  status: ComplaintStatus
  className?: string
}

const statusConfig: Record<
  ComplaintStatus,
  {
    label: string
    variant: 'default' | 'secondary' | 'destructive' | 'outline'
    className?: string
  }
> = {
  [ComplaintStatus.Open]: {
    label: 'Open',
    variant: 'destructive', // Red for immediate attention
  },
  [ComplaintStatus.Investigating]: {
    label: 'Investigating',
    variant: 'default', // Blue/Primary
    className: 'bg-orange-500 hover:bg-orange-600', // Custom orange for in-progress
  },
  [ComplaintStatus.Assigned]: {
    label: 'Assigned',
    variant: 'secondary', // Yellow-ish usually, or custom
    className: 'bg-blue-500 hover:bg-blue-600 text-white',
  },
  [ComplaintStatus.Resolved]: {
    label: 'Resolved',
    variant: 'defaultValue', // Green usually
    className: 'bg-green-500 hover:bg-green-600',
  },
  [ComplaintStatus.Rejected]: {
    label: 'Rejected',
    variant: 'outline',
    className: 'text-gray-500 border-gray-500',
  },
  [ComplaintStatus.Closed]: {
    label: 'Closed',
    variant: 'secondary',
    className: 'bg-gray-200 text-gray-800',
  },
}

export function ComplaintStatusChip({ status, className }: ComplaintStatusChipProps) {
  const config = statusConfig[status] || { label: status, variant: 'outline' }

  return (
    <Badge
      variant={config.variant as any}
      className={cn('uppercase text-xs font-semibold', config.className, className)}
    >
      {config.label}
    </Badge>
  )
}
