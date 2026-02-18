import { useAssets } from '../api/inventory-queries'
import { DataTable } from '@/components/ui/data-table'
import { DataTableColumnHeader } from '@/components/ui/data-table-column-header'
import { Asset } from '@/api/types'
import { ColumnDef } from '@tanstack/react-table'
import { AssetStatusChip } from './asset-status-chip'
import { Button } from '@/components/ui/button'
import { MoreHorizontal, Eye } from 'lucide-react'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { Link } from 'react-router-dom'
import { format } from 'date-fns'
import { useDataTableParams } from '@/hooks/use-data-table-params'

interface AssetListProps {
  outletId?: string
}

export function AssetList({ outletId }: AssetListProps) {
  const {
    pagination,
    sorting,
    columnFilters,
    apiParams,
    onPaginationChange,
    onSortingChange,
    onColumnFiltersChange,
  } = useDataTableParams({ defaultPageSize: 20, searchKey: 'serial_number' })

  // Merge outletId into apiParams
  const queryParams = { ...apiParams, outlet_id: outletId }

  const { data: responseData } = useAssets(queryParams)

  const columns: ColumnDef<Asset>[] = [
    {
      accessorKey: 'serial_number',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Serial Number" />,
      cell: ({ row }) => (
        <div className="font-mono font-medium">{row.getValue('serial_number')}</div>
      ),
    },
    {
      accessorKey: 'status',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Status" />,
      cell: ({ row }) => <AssetStatusChip status={row.getValue('status')} />,
    },
    {
      accessorKey: 'condition',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Condition" />,
      cell: ({ row }) => <div className="capitalize">{row.getValue<string>('condition')}</div>,
    },
    {
      accessorKey: 'manufactured_at',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Mfg Date" />,
      cell: ({ row }) => {
        const date = row.getValue('manufactured_at') as string
        return <div>{date ? format(new Date(date), 'MMM d, yyyy') : '-'}</div>
      },
    },
    {
      id: 'actions',
      cell: ({ row }) => {
        const asset = row.original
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
                <Link to={`/inventory/${asset.id}`}>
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
    <DataTable
      columns={columns}
      data={tableData}
      searchKey="serial_number"
      pageCount={pageCount}
      pagination={pagination}
      onPaginationChange={onPaginationChange}
      sorting={sorting}
      onSortingChange={onSortingChange}
      columnFilters={columnFilters}
      onColumnFiltersChange={onColumnFiltersChange}
    />
  )
}
