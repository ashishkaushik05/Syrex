import { PageHeader } from '@/components/layout/page-header'
import { AssetList } from '@/features/inventory/components/asset-list'
import { Button } from '@/components/ui/button'
import { Plus } from 'lucide-react'
import { Link } from 'react-router-dom'
import { PERMISSIONS } from '@/features/auth/permissions'
import { Can } from '@/components/layout/can'

export default function InventoryListPage() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <PageHeader
          title="Inventory"
          description="Track assets, check stock levels, and manage lifecycle."
        />
        <Can I={PERMISSIONS.ASSETS.WRITE}>
          <Button asChild>
            <Link to="/inventory/batch-create">
              <Plus className="mr-2 h-4 w-4" />
              Batch Add Assets
            </Link>
          </Button>
        </Can>
      </div>
      <AssetList />
    </div>
  )
}
