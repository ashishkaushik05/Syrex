import { Badge } from '@/components/ui/badge'
import { AssetStatus } from '@/api/types'
import { cn } from '@/lib/utils'

interface AssetStatusChipProps {
  status: AssetStatus
  className?: string
}

export function AssetStatusChip({ status, className }: AssetStatusChipProps) {
  const variantStyles: Record<AssetStatus, string> = {
    [AssetStatus.Manufactured]: 'bg-secondary text-secondary-foreground hover:bg-secondary/80',
    [AssetStatus.InTransit]: 'bg-blue-500/15 text-blue-700 hover:bg-blue-500/25 border-blue-200',
    [AssetStatus.InStock]: 'bg-green-500/15 text-green-700 hover:bg-green-500/25 border-green-200',
    [AssetStatus.Sold]: 'bg-slate-900 text-slate-50 hover:bg-slate-900/90',
    [AssetStatus.Installed]:
      'bg-purple-500/15 text-purple-700 hover:bg-purple-500/25 border-purple-200',
    [AssetStatus.UnderService]:
      'bg-orange-500/15 text-orange-700 hover:bg-orange-500/25 border-orange-200',
    [AssetStatus.Scrapped]:
      'bg-destructive/15 text-destructive hover:bg-destructive/25 border-destructive/50',
  }

  const label = status.replace(/_/g, ' ').replace(/\b\w/g, (l) => l.toUpperCase())

  return (
    <Badge
      variant="outline"
      className={cn('whitespace-nowrap font-medium border', variantStyles[status], className)}
    >
      {label}
    </Badge>
  )
}
