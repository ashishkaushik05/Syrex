import { useOrgs } from '@/features/org/api/org-queries'
import { DataTable } from '@/components/ui/data-table'
import { PageHeader } from '@/components/layout/page-header'
import { Button } from '@/components/ui/button'
import { Plus } from 'lucide-react'
import { ColumnDef } from '@tanstack/react-table'
import { Organization, OrganizationType } from '@/api/types'
import { DataTableColumnHeader } from '@/components/ui/data-table-column-header'
import { Badge } from '@/components/ui/badge'
import { Link } from 'react-router-dom'

export const columns: ColumnDef<Organization>[] = [
  {
    accessorKey: 'name',
    header: ({ column }) => <DataTableColumnHeader column={column} title="Name" />,
    cell: ({ row }) => {
      return (
        <div className="flex flex-col">
          <span className="font-medium">{row.getValue('name')}</span>
        </div>
      )
    },
  },
  {
    accessorKey: 'type',
    header: ({ column }) => <DataTableColumnHeader column={column} title="Type" />,
    cell: ({ row }) => {
      const type = row.getValue('type') as OrganizationType
      return <Badge variant="outline">{type}</Badge>
    },
  },
  {
    id: 'actions',
    cell: ({ row }) => {
      return (
        <Button variant="ghost" size="sm" asChild>
          <Link to={`/org/${row.original.id}`}>View</Link>
        </Button>
      )
    },
  },
]

export default function OrgListPage() {
  const { data: orgs, isLoading } = useOrgs()

  return (
    <div className="space-y-6">
      <PageHeader
        title="Organizations"
        description="Manage system organizations and tenants."
        actions={
          <Button asChild>
            <Link to="/org/new">
              <Plus className="mr-2 h-4 w-4" />
              Create Org
            </Link>
          </Button>
        }
      />

      {isLoading ? (
        <div>Loading...</div>
      ) : (
        <DataTable columns={columns} data={orgs?.data || []} searchKey="name" />
      )}
    </div>
  )
}
