import { PageHeader } from '@/components/layout/page-header'
import { ProductForm } from '@/features/catalog/components/product-form'
import { useCreateProduct } from '@/features/catalog/api/catalog-queries'
import { toast } from 'sonner'
import { useNavigate } from 'react-router-dom'
import { Card, CardContent } from '@/components/ui/card'

export default function ProductCreatePage() {
  const { mutate: createProduct, isPending } = useCreateProduct()
  const navigate = useNavigate()

  const handleSubmit = (data: any) => {
    createProduct(data, {
      onSuccess: () => {
        toast.success('Product created successfully')
        navigate('/products')
      },
      onError: () => {
        toast.error('Failed to create product')
      },
    })
  }

  return (
    <div className="space-y-6">
      <PageHeader title="Create Product" description="Add a new product to the catalog." />
      <Card>
        <CardContent className="pt-6">
          <ProductForm onSubmit={handleSubmit} isLoading={isPending} />
        </CardContent>
      </Card>
    </div>
  )
}
