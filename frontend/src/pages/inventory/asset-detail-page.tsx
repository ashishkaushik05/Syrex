import { PageHeader } from '@/components/layout/page-header'
import { useAsset } from '@/features/inventory/api/inventory-queries'
import { useParams } from 'react-router-dom'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { AssetStatusChip } from '@/features/inventory/components/asset-status-chip'
import { Separator } from '@/components/ui/separator'
import { format } from 'date-fns'
import { useProduct } from '@/features/catalog/api/catalog-queries'

// Helper to fetch product details separately since Asset might only have ID
// In a refined backend, standard practice is to include product in asset response
// or use a `expand` query param. For now we will fetch it.
const ProductDetails = ({ productId }: { productId: string }) => {
  const { data: product, isLoading } = useProduct(productId)
  if (isLoading) return <Skeleton className="h-4 w-32" />
  if (!product) return <span>Unknown Product</span>
  return (
    <div className="space-y-1">
      <div className="text-lg font-semibold text-primary">{product.name}</div>
      <div className="text-sm text-muted-foreground">
        {product.brand_name} • {product.category.replace(/_/g, ' ')}
      </div>
    </div>
  )
}

export default function AssetDetailPage() {
  const { id } = useParams<{ id: string }>()
  const { data: asset, isLoading } = useAsset(id!)

  if (isLoading) {
    return (
      <div className="space-y-6">
        <div className="h-20 w-1/3 bg-muted rounded animate-pulse" />
        <div className="grid gap-6 md:grid-cols-2">
          <Skeleton className="h-64 w-full" />
          <Skeleton className="h-64 w-full" />
        </div>
      </div>
    )
  }

  if (!asset) {
    return <div>Asset not found</div>
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title={`Asset: ${asset.serial_number}`}
        description="Detailed view of asset history and current status"
      />

      <div className="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
        <Card className="col-span-2">
          <CardHeader>
            <CardTitle>Overview</CardTitle>
          </CardHeader>
          <CardContent className="space-y-6">
            <div className="flex justify-between items-start">
              <div>
                <div className="text-sm font-medium text-muted-foreground mb-1">Product</div>
                <ProductDetails productId={asset.product_id} />
              </div>
              <AssetStatusChip status={asset.status} className="text-base px-3 py-1" />
            </div>

            <Separator />

            <div className="grid grid-cols-2 gap-4 text-sm">
              <div>
                <span className="block text-muted-foreground">Serial Number</span>
                <span className="font-mono text-base">{asset.serial_number}</span>
              </div>
              <div>
                <span className="block text-muted-foreground">Condition</span>
                <span className="capitalize">{asset.condition}</span>
              </div>
              <div>
                <span className="block text-muted-foreground">Manufactured</span>
                <span>
                  {asset.manufactured_at ? format(new Date(asset.manufactured_at), 'PPP') : 'N/A'}
                </span>
              </div>
              <div>
                <span className="block text-muted-foreground">Current Outlet ID</span>
                <span className="font-mono text-xs">
                  {asset.current_outlet_id || 'None (Warehouse/InTransit)'}
                </span>
              </div>
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Timeline</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-sm text-center text-muted-foreground py-8">
              History timeline coming in Phase 10
            </div>
          </CardContent>
        </Card>
      </div>
    </div>
  )
}
