import { useOutlets, useDeleteOutlet } from '@/features/outlets/api/outlet-queries'
import { DataTable } from '@/components/ui/data-table'
import { DataTableColumnHeader } from '@/components/ui/data-table-column-header'
import { Outlet } from '@/api/types'
import { ColumnDef } from '@tanstack/react-table'
import { Button } from '@/components/ui/button'
import { MoreHorizontal, Pencil, Trash, Eye, Plus } from 'lucide-react'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { Link } from 'react-router-dom'
import { usePermissions } from '@/hooks/use-permissions'
import { PERMISSIONS } from '@/features/auth/permissions'
import { toast } from 'sonner'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '@/components/ui/alert-dialog'
import { useDataTableParams } from '@/hooks/use-data-table-params'
import { PageHeader } from '@/components/layout/page-header'
import { format } from 'date-fns'

export default function OutletListPage() {
  const {
    pagination,
    sorting,
    columnFilters,
    apiParams,
    onPaginationChange,
    onSortingChange,
    onColumnFiltersChange,
  } = useDataTableParams({ searchKey: 'name' })

  const { data: responseData, isLoading } = useOutlets(apiParams)
  const { mutate: deleteOutlet } = useDeleteOutlet()
  const { hasPermission } = usePermissions()

  const canEdit = hasPermission(PERMISSIONS.OUTLET.WRITE)
  const canDelete = hasPermission(PERMISSIONS.OUTLET.DELETE)

  const handleDelete = (id: string) => {
    deleteOutlet(id, {
      onSuccess: () => toast.success('Outlet deleted successfully'),
      onError: () => toast.error('Failed to delete outlet. It may have associated assets.'),
    })
  }

  const columns: ColumnDef<Outlet>[] = [
    {
      accessorKey: 'name',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Name" />,
      cell: ({ row }) => <div className="font-medium">{row.getValue('name')}</div>,
    },
    {
      accessorKey: 'address',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Address" />,
      cell: ({ row }) => (
        <div className="max-w-[200px] truncate" title={row.getValue('address') || ''}>
          {row.getValue('address') || '-'}
        </div>
      ),
    },
    {
      accessorKey: 'created_at',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Created At" />,
      cell: ({ row }) => {
        const date = row.getValue('created_at') as string
        return <div>{date ? format(new Date(date), 'MMM d, yyyy') : '-'}</div>
      },
    },
    {
      id: 'actions',
      cell: ({ row }) => {
        const outlet = row.original

        return (
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="ghost" className="h-8 w-8 p-0">
                <span className="sr-only">Open menu</span>
                <MoreHorizontal className="h-4 w-4" />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuLabel>Actions</DropdownMenuLabel>
              <DropdownMenuItem asChild>
                <Link to={`/outlets/${outlet.id}`}>
                  <Eye className="mr-2 h-4 w-4" />
                  View Details
                </Link>
              </DropdownMenuItem>
              {canEdit && (
                <DropdownMenuItem asChild>
                  <Link to={`/outlets/${outlet.id}/edit`}>
                    <Pencil className="mr-2 h-4 w-4" />
                    Edit
                  </Link>
                </DropdownMenuItem>
              )}
              {canDelete && (
                <AlertDialog>
                  <AlertDialogTrigger asChild>
                    <DropdownMenuItem onSelect={(e) => e.preventDefault()}>
                      <Trash className="mr-2 h-4 w-4" />
                      Delete
                    </DropdownMenuItem>
                  </AlertDialogTrigger>
                  <AlertDialogContent>
                    <AlertDialogHeader>
                      <AlertDialogTitle>Are you absolutely sure?</AlertDialogTitle>
                      <AlertDialogDescription>
                        This action cannot be undone. This will permanently delete the outlet.
                      </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                      <AlertDialogCancel>Cancel</AlertDialogCancel>
                      <AlertDialogAction
                        onClick={() => handleDelete(outlet.id)}
                        className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
                      >
                        Delete
                      </AlertDialogAction>
                    </AlertDialogFooter>
                  </AlertDialogContent>
                </AlertDialog>
              )}
            </DropdownMenuContent>
          </DropdownMenu>
        )
      },
    },
  ]

  const tableData = responseData?.data || []
  const pageCount = responseData?.pagination
    ? Math.ceil(responseData.pagination.total / pagination.pageSize)
    : -1

  return (
    <div className="space-y-6">
      <PageHeader
        title="Outlets"
        description="Manage stores and branches."
        actions={
          hasPermission(PERMISSIONS.OUTLET.WRITE) ? (
            <Button asChild>
              <Link to="/outlets/new">
                <Plus className="mr-2 h-4 w-4" />
                Add Outlet
              </Link>
            </Button>
          ) : null
        }
      />
      {isLoading ? (
        <div>Loading...</div>
      ) : (
        <DataTable
          columns={columns}
          data={tableData}
          searchKey="name"
          pageCount={pageCount}
          pagination={pagination}
          onPaginationChange={onPaginationChange}
          sorting={sorting}
          onSortingChange={onSortingChange}
          columnFilters={columnFilters}
          onColumnFiltersChange={onColumnFiltersChange}
        />
      )}
    </div>
  )
}
