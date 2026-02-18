import { memo } from 'react'
import { Handle, Position, NodeProps } from '@xyflow/react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Badge } from '@/components/ui/badge'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { OrgHierarchyNode, OrganizationType } from '@/api/types'
import { Building2, Map, Store, User, Briefcase, Warehouse } from 'lucide-react'

// Define the data structure passed to the node
export type HierarchyNodeData = OrgHierarchyNode

const getTypeIcon = (type: OrganizationType) => {
    switch (type) {
        case OrganizationType.Company:
            return <Building2 className="h-4 w-4" />
        case OrganizationType.Region:
            return <Map className="h-4 w-4" />
        case OrganizationType.Outlet:
            return <Store className="h-4 w-4" />
        case OrganizationType.ServiceHead:
            return <User className="h-4 w-4" />
        case OrganizationType.Warehouse:
            return <Warehouse className="h-4 w-4" />
        default:
            return <Briefcase className="h-4 w-4" />
    }
}

const getTypeColor = (type: OrganizationType) => {
    switch (type) {
        case OrganizationType.Company:
            return 'bg-blue-500 hover:bg-blue-600'
        case OrganizationType.Region:
            return 'bg-purple-500 hover:bg-purple-600'
        case OrganizationType.Outlet:
            return 'bg-green-500 hover:bg-green-600'
        case OrganizationType.ServiceHead:
            return 'bg-orange-500 hover:bg-orange-600'
        case OrganizationType.Warehouse:
            return 'bg-slate-500 hover:bg-slate-600'
        default:
            return 'bg-gray-500 hover:bg-gray-600'
    }
}

export const HierarchyNode = memo(({ data }: NodeProps<any>) => {
    const nodeData = data as HierarchyNodeData
    const managerName = nodeData.manager?.name || 'Unassigned'
    const managerInitials = managerName
        .split(' ')
        .map((n) => n[0])
        .join('')
        .substring(0, 2)
        .toUpperCase()

    return (
        <div className="min-w-[250px]">
            <Handle type="target" position={Position.Top} className="!bg-muted-foreground" />

            <Card className="shadow-lg border-l-4 border-l-primary/50">
                <CardHeader className="p-4 pb-2">
                    <div className="flex justify-between items-start gap-2">
                        <CardTitle className="text-sm font-bold truncate" title={nodeData.name}>
                            {nodeData.name}
                        </CardTitle>
                        <Badge className={`${getTypeColor(nodeData.type)} text-white shadow-none`}>
                            {getTypeIcon(nodeData.type)}
                        </Badge>
                    </div>
                </CardHeader>
                <CardContent className="p-4 pt-2">
                    <div className="flex items-center gap-3 text-sm text-muted-foreground bg-muted/30 p-2 rounded-md">
                        <Avatar className="h-8 w-8 border border-border">
                            <AvatarImage src={nodeData.manager?.avatar_url || ''} />
                            <AvatarFallback>{managerInitials}</AvatarFallback>
                        </Avatar>
                        <div className="flex flex-col overflow-hidden">
                            <span className="font-medium text-foreground truncate" title={managerName}>
                                {managerName}
                            </span>
                            <span className="text-xs truncate">Manager</span>
                        </div>
                    </div>
                </CardContent>
            </Card>

            <Handle type="source" position={Position.Bottom} className="!bg-muted-foreground" />
        </div>
    )
})
