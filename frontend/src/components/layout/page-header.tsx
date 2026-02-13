import { HTMLAttributes } from "react"
import { cn } from "@/lib/utils"
import { Separator } from "@/components/ui/separator"

interface PageHeaderProps extends HTMLAttributes<HTMLDivElement> {
    title: string
    description?: string
    actions?: React.ReactNode
}

export function PageHeader({
    title,
    description,
    actions,
    className,
    ...props
}: PageHeaderProps) {
    return (
        <div className={cn("space-y-4", className)} {...props}>
            <div className="flex items-center justify-between">
                <div className="space-y-1">
                    <h2 className="text-2xl font-bold tracking-tight">{title}</h2>
                    {description && (
                        <p className="text-muted-foreground">
                            {description}
                        </p>
                    )}
                </div>
                {actions && <div className="flex items-center space-x-2">{actions}</div>}
            </div>
            <Separator />
        </div>
    )
}
