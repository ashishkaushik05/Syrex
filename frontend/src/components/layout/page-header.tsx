import { HTMLAttributes } from 'react'
import { cn } from '@/lib/utils'
import { Separator } from '@/components/ui/separator'
import { Button } from '@/components/ui/button'
import { ChevronLeft } from 'lucide-react'
import { useNavigate } from 'react-router-dom'

interface PageHeaderProps extends HTMLAttributes<HTMLDivElement> {
  title: string
  description?: string
  actions?: React.ReactNode
  showBackButton?: boolean
}

export function PageHeader({
  title,
  description,
  actions,
  showBackButton,
  className,
  ...props
}: PageHeaderProps) {
  const navigate = useNavigate()

  return (
    <div className={cn('space-y-4', className)} {...props}>
      <div className="flex items-center justify-between">
        <div className="space-y-1">
          {showBackButton && (
            <Button
              variant="ghost"
              className="pl-0 hover:bg-transparent mb-2"
              onClick={() => navigate(-1)}
            >
              <ChevronLeft className="mr-2 h-4 w-4" />
              Back
            </Button>
          )}
          <h2 className="text-2xl font-bold tracking-tight">{title}</h2>
          {description && <p className="text-muted-foreground">{description}</p>}
        </div>
        {actions && <div className="flex items-center space-x-2">{actions}</div>}
      </div>
      <Separator />
    </div>
  )
}
