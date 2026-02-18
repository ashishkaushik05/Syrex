import { PageHeader } from '@/components/layout/page-header'
import { ProductList } from '@/features/catalog/components/product-list'
import { Button } from '@/components/ui/button'
import { Plus } from 'lucide-react'
import { Link } from 'react-router-dom'
import { PERMISSIONS } from '@/features/auth/permissions'
import { Can } from '@/components/layout/can'

export default function ProductListPage() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <PageHeader
          title="Product Catalog"
          description="Manage your product definitions and inventory settings."
        />
        <Can I={PERMISSIONS.CATALOG.WRITE}>
          <Button asChild>
            <Link to="/products/new">
              <Plus className="mr-2 h-4 w-4" />
              Add Product
            </Link>
          </Button>
        </Can>
      </div>
      <ProductList />
    </div>
  )
}
