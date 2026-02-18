import { PageHeader } from '@/components/layout/page-header'
import { useOutlet } from '@/features/outlets/api/outlet-queries'
import { useParams, Link } from 'react-router-dom'
import { AppLoader } from '@/components/layout/app-loader'
import { Button } from '@/components/ui/button'
import { Pencil } from 'lucide-react'
import { usePermissions } from '@/hooks/use-permissions'
import { PERMISSIONS } from '@/features/auth/permissions'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { AssetList } from '@/features/inventory/components/asset-list'

export default function OutletDetailsPage() {
  const { id } = useParams<{ id: string }>()
  const { data: outlet, isLoading } = useOutlet(id!)
  const { hasPermission } = usePermissions()

  if (isLoading) return <AppLoader />
  if (!outlet) return <div>Outlet not found</div>

  return (
    <div className="space-y-6">
      <PageHeader
        title={outlet.name}
        description="Outlet details and inventory."
        actions={
          hasPermission(PERMISSIONS.OUTLET.WRITE) ? (
            <Button variant="outline" asChild>
              <Link to={`/outlets/${outlet.id}/edit`}>
                <Pencil className="mr-2 h-4 w-4" />
                Edit Outlet
              </Link>
            </Button>
          ) : null
        }
      />

      <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
        <Card>
          <CardHeader>
            <CardTitle className="text-sm font-medium">Location</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-sm text-muted-foreground">
              {outlet.address || 'No address provided'}
            </p>
            <p className="text-sm text-muted-foreground mt-1">
              {[outlet.city, outlet.state, outlet.pincode].filter(Boolean).join(', ')}
            </p>
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle className="text-sm font-medium">Contact</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-sm space-y-1">
              <p>{outlet.email || '-'}</p>
              <p>{outlet.phone || '-'}</p>
              <p className="text-xs text-muted-foreground mt-2">
                Type: {outlet.outlet_type || '-'}
              </p>
            </div>
          </CardContent>
        </Card>
      </div>

      <Tabs defaultValue="inventory">
        <TabsList>
          <TabsTrigger value="inventory">Inventory</TabsTrigger>
          <TabsTrigger value="history">History</TabsTrigger>
        </TabsList>
        <TabsContent value="inventory" className="space-y-4">
          <Card>
            <CardHeader>
              <CardTitle>Current Stock</CardTitle>
            </CardHeader>
            <CardContent>
              {/* Reusing AssetList with outlet_id filter */}
              <AssetList outletId={id} />
            </CardContent>
          </Card>
        </TabsContent>
        <TabsContent value="history">
          <Card>
            <CardContent className="pt-6">
              <p className="text-muted-foreground">Activity history coming soon.</p>
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </div>
  )
}
