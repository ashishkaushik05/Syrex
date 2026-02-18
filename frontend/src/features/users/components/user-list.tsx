import { useUsers, useRemoveUserFromOrg } from '@/features/users/api/user-queries'
import { DataTable } from '@/components/ui/data-table'
import { Button } from '@/components/ui/button'
import { Trash } from 'lucide-react'
import { ColumnDef } from '@tanstack/react-table'
import { UserProfile } from '@/api/types'
import { DataTableColumnHeader } from '@/components/ui/data-table-column-header'
import { Badge } from '@/components/ui/badge'

interface UserListProps {
  orgId: string
}

export function UserList({ orgId }: UserListProps) {
  const { data: users, isLoading } = useUsers(orgId)
  const removeUser = useRemoveUserFromOrg()

  const columns: ColumnDef<UserProfile>[] = [
    {
      accessorKey: 'email',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Email" />,
    },
    {
      accessorKey: 'name',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Name" />,
    },
    {
      accessorKey: 'status',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Status" />,
      cell: ({ row }) => (
        <Badge variant={row.original.status === 'active' ? 'default' : 'secondary'}>
          {row.original.status}
        </Badge>
      ),
    },
    {
      id: 'actions',
      cell: ({ row }) => {
        return (
          <Button
            variant="ghost"
            size="sm"
            onClick={() => {
              if (confirm('Are you sure you want to remove this user from the organization?')) {
                removeUser.mutate({ orgId, userId: row.original.id })
              }
            }}
            disabled={removeUser.isPending}
            className="text-destructive hover:text-destructive"
          >
            <Trash className="h-4 w-4" />
          </Button>
        )
      },
    },
  ]

  if (isLoading) return <div>Loading users...</div>

  return (
    <div className="space-y-4">
      <div className="flex justify-between items-center">
        <h3 className="text-lg font-medium">Users</h3>
        <Button size="sm" variant="outline" disabled>
          Add User (Coming Soon)
        </Button>
      </div>
      <DataTable columns={columns} data={users || []} searchKey="email" />
    </div>
  )
}
