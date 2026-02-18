import { DataTable } from '@/components/ui/data-table'
import { DataTableColumnHeader } from '@/components/ui/data-table-column-header'
import { Complaint } from '@/api/types'
import { ColumnDef } from '@tanstack/react-table'
import { Button } from '@/components/ui/button'
import { MoreHorizontal, Eye, Plus } from 'lucide-react'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { Link } from 'react-router-dom'
import { format } from 'date-fns'
import { useComplaints } from '@/features/complaints/api/complaint-queries'
import { useDataTableParams } from '@/hooks/use-data-table-params'
import { PageHeader } from '@/components/layout/page-header'
import { ComplaintStatusChip } from '@/features/complaints/components/complaint-status-chip'

export default function ComplaintListPage() {
  const {
    pagination,
    sorting,
    columnFilters,
    apiParams,
    onPaginationChange,
    onSortingChange,
    onColumnFiltersChange,
  } = useDataTableParams({ searchKey: 'search' }) // Backend uses 'search' param

  const { data: responseData, isLoading } = useComplaints(apiParams)

  const columns: ColumnDef<Complaint>[] = [
    {
      accessorKey: 'created_at',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Date" />,
      cell: ({ row }) => format(new Date(row.getValue('created_at')), 'dd MMM yyyy'),
    },
    {
      accessorKey: 'customer_name',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Customer" />,
      cell: ({ row }) => (
        <div className="flex flex-col">
          <span className="font-medium">{row.getValue('customer_name')}</span>
          <span className="text-xs text-muted-foreground">{row.original.customer_phone}</span>
        </div>
      ),
    },
    {
      accessorKey: 'request_type',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Type" />,
      cell: ({ row }) => {
        const type = row.getValue('request_type') as string
        return <span className="capitalize">{type.replace(/_/g, ' ')}</span>
      },
    },
    {
      accessorKey: 'status',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Status" />,
      cell: ({ row }) => <ComplaintStatusChip status={row.getValue('status')} />,
    },
    {
      accessorKey: 'description',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Description" />,
      cell: ({ row }) => (
        <div className="max-w-[300px] truncate" title={row.getValue('description')}>
          {row.getValue('description')}
        </div>
      ),
    },
    {
      id: 'actions',
      cell: ({ row }) => {
        const complaint = row.original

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
                <Link to={`/complaints/${complaint.id}`}>
                  <Eye className="mr-2 h-4 w-4" />
                  View Details
                </Link>
              </DropdownMenuItem>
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
        title="Complaints"
        description="Manage customer complaints and service requests."
        actions={
          <Button asChild>
            <Link to="/complaints/new">
              <Plus className="mr-2 h-4 w-4" />
              New Complaint
            </Link>
          </Button>
        }
      />
      {isLoading ? (
        <div>Loading...</div>
      ) : (
        <DataTable
          columns={columns}
          data={tableData}
          searchKey="search"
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
