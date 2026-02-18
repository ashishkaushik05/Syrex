import { useProducts, useDeleteProduct } from '../api/catalog-queries'
import { DataTable } from '@/components/ui/data-table'
import { DataTableColumnHeader } from '@/components/ui/data-table-column-header'
import { Product, ProductCategory } from '@/api/types'
import { ColumnDef } from '@tanstack/react-table'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { MoreHorizontal, Pencil, Trash } from 'lucide-react'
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

export function ProductList() {
  const {
    pagination,
    sorting,
    columnFilters,
    apiParams,
    onPaginationChange,
    onSortingChange,
    onColumnFiltersChange,
  } = useDataTableParams({ searchKey: 'name' })

  const { data: responseData } = useProducts(apiParams)
  const { mutate: deleteProduct } = useDeleteProduct()
  const { hasPermission } = usePermissions()

  const canEdit = hasPermission(PERMISSIONS.CATALOG.WRITE)
  const canDelete = hasPermission(PERMISSIONS.CATALOG.DELETE)

  const handleDelete = (id: string) => {
    deleteProduct(id, {
      onSuccess: () => toast.success('Product deleted successfully'),
      onError: () => toast.error('Failed to delete product'),
    })
  }

  const columns: ColumnDef<Product>[] = [
    {
      accessorKey: 'name',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Name" />,
      cell: ({ row }) => <div className="font-medium">{row.getValue('name')}</div>,
    },
    {
      accessorKey: 'brand_name',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Brand" />,
    },
    {
      accessorKey: 'category',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Category" />,
      cell: ({ row }) => {
        const cat = row.getValue('category') as ProductCategory
        return <Badge variant="outline">{cat.replace(/_/g, ' ')}</Badge>
      },
    },
    {
      accessorKey: 'base_price',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Price" />,
      cell: ({ row }) => {
        const amount = parseFloat(row.getValue('base_price'))
        const formatted = new Intl.NumberFormat('en-IN', {
          style: 'currency',
          currency: 'INR',
        }).format(amount)
        return <div className="font-mono">{formatted}</div>
      },
    },
    {
      accessorKey: 'warranty_months',
      header: ({ column }) => <DataTableColumnHeader column={column} title="Warranty" />,
      cell: ({ row }) => <div>{row.getValue('warranty_months')}m</div>,
    },
    {
      id: 'actions',
      cell: ({ row }) => {
        const product = row.original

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
              {canEdit && (
                <DropdownMenuItem asChild>
                  <Link to={`/products/${product.id}/edit`}>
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
                        This action cannot be undone. This will permanently delete the product and
                        remove it from the catalog.
                      </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                      <AlertDialogCancel>Cancel</AlertDialogCancel>
                      <AlertDialogAction
                        onClick={() => handleDelete(product.id)}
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
  )
}
