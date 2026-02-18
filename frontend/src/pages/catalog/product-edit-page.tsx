import { PageHeader } from '@/components/layout/page-header'
import { ProductForm } from '@/features/catalog/components/product-form'
import { useProduct, useUpdateProduct } from '@/features/catalog/api/catalog-queries'
import { toast } from 'sonner'
import { useNavigate, useParams } from 'react-router-dom'
import { Card, CardContent } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'

export default function ProductEditPage() {
  const { id } = useParams<{ id: string }>()
  const { data: product, isLoading: isLoadingProduct } = useProduct(id!)
  const { mutate: updateProduct, isPending: isSaving } = useUpdateProduct()
  const navigate = useNavigate()

  const handleSubmit = (data: any) => {
    if (!id) return

    // Remove id and timestamps if present in data, though form values shouldn't have them
    updateProduct(
      { id, data },
      {
        onSuccess: () => {
          toast.success('Product updated successfully')
          navigate('/products')
        },
        onError: () => {
          toast.error('Failed to update product')
        },
      },
    )
  }

  if (isLoadingProduct) {
    return (
      <div className="space-y-6">
        <div className="h-20 w-1/3 bg-muted rounded animate-pulse" />
        <Card>
          <CardContent className="pt-6 space-y-4">
            <Skeleton className="h-12 w-full" />
            <Skeleton className="h-12 w-full" />
            <Skeleton className="h-32 w-full" />
          </CardContent>
        </Card>
      </div>
    )
  }

  if (!product) {
    return <div>Product not found</div>
  }

  return (
    <div className="space-y-6">
      <PageHeader title="Edit Product" description={`Editing ${product.name}`} />
      <Card>
        <CardContent className="pt-6">
          <ProductForm
            defaultValues={{
              ...product,
              base_price: Number(product.base_price),
              tax_percentage: Number(product.tax_percentage),
              threshold: Number(product.threshold),
              warning_percentage: Number(product.warning_percentage),
              danger_percentage: Number(product.danger_percentage),
              filled_weight: product.filled_weight ? Number(product.filled_weight) : undefined,
              description: product.description ?? undefined,
              dimensions: product.dimensions ?? undefined,
            }}
            onSubmit={handleSubmit}
            isLoading={isSaving}
            submitLabel="Update Product"
          />
        </CardContent>
      </Card>
    </div>
  )
}
