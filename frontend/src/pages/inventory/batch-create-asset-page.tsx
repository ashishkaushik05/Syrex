import { PageHeader } from '@/components/layout/page-header'
import { useBatchCreateAssets } from '@/features/inventory/api/inventory-queries'
import { useProducts } from '@/features/catalog/api/catalog-queries'
import { useOutlets } from '@/features/outlets/api/outlet-queries'
import { toast } from 'sonner'
import { useNavigate } from 'react-router-dom'
import { Card, CardContent } from '@/components/ui/card'
import { useForm, useFieldArray } from 'react-hook-form'
import { zodResolver } from '@hookform/resolvers/zod'
import * as z from 'zod'
import { Button } from '@/components/ui/button'
import {
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from '@/components/ui/form'
import { Input } from '@/components/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { Product, Outlet } from '@/api/types'
import { Trash2, Plus } from 'lucide-react'

const batchSchema = z.object({
  outlet_id: z.string().min(1, 'Outlet is required'),
  assets: z
    .array(
      z.object({
        product_id: z.string().min(1, 'Product is required'),
        serial_number: z.string().min(1, 'Serial Number is required'),
        status: z.string().optional(), // Default to Manufactured in backend if omitted? No, using generic string for now to match interface
      }),
    )
    .min(1, 'At least one asset is required'),
})

type BatchFormValues = z.infer<typeof batchSchema>

export default function BatchCreateAssetPage() {
  const { mutate: batchCreate, isPending } = useBatchCreateAssets()
  const { data: productsData } = useProducts({ limit: 100 }) // Get products for dropdown
  const { data: outletsData } = useOutlets({ limit: 100 }) // Get outlets for dropdown
  const navigate = useNavigate()

  const form = useForm<BatchFormValues>({
    resolver: zodResolver(batchSchema),
    defaultValues: {
      outlet_id: '',
      assets: [{ product_id: '', serial_number: '' }],
    },
  })

  const { fields, append, remove } = useFieldArray({
    control: form.control,
    name: 'assets',
  })

  const products = productsData?.data || []
  const outlets = outletsData?.data || []

  const handleSubmit = (data: BatchFormValues) => {
    batchCreate(data, {
      onSuccess: () => {
        toast.success(`Successfully queued ${data.assets.length} assets for creation`)
        navigate('/inventory')
      },
      onError: () => {
        toast.error('Failed to batch create assets')
      },
    })
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="Batch Create Assets"
        description="Add multiple assets to inventory at once."
      />
      <Card>
        <CardContent className="pt-6">
          <Form {...form}>
            <form onSubmit={form.handleSubmit(handleSubmit)} className="space-y-6">
              <FormField
                control={form.control}
                name="outlet_id"
                render={({ field }) => (
                  <FormItem>
                    <FormLabel>Outlet</FormLabel>
                    <Select onValueChange={field.onChange} defaultValue={field.value}>
                      <FormControl>
                        <SelectTrigger>
                          <SelectValue placeholder="Select Outlet" />
                        </SelectTrigger>
                      </FormControl>
                      <SelectContent>
                        {outlets.map((outlet: Outlet) => (
                          <SelectItem key={outlet.id} value={outlet.id}>
                            {outlet.name}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                    <FormMessage />
                  </FormItem>
                )}
              />

              <div className="space-y-4">
                {fields.map((field, index) => (
                  <div
                    key={field.id}
                    className="flex gap-4 items-start border-b pb-4 last:border-0"
                  >
                    <FormField
                      control={form.control}
                      name={`assets.${index}.product_id`}
                      render={({ field }) => (
                        <FormItem className="flex-1">
                          <FormLabel>Product</FormLabel>
                          <Select onValueChange={field.onChange} defaultValue={field.value}>
                            <FormControl>
                              <SelectTrigger>
                                <SelectValue placeholder="Select Product" />
                              </SelectTrigger>
                            </FormControl>
                            <SelectContent>
                              {products.map((p: Product) => (
                                <SelectItem key={p.id} value={p.id}>
                                  {p.name} ({p.brand_name})
                                </SelectItem>
                              ))}
                            </SelectContent>
                          </Select>
                          <FormMessage />
                        </FormItem>
                      )}
                    />
                    <FormField
                      control={form.control}
                      name={`assets.${index}.serial_number`}
                      render={({ field }) => (
                        <FormItem className="flex-1">
                          <FormLabel>Serial Number</FormLabel>
                          <FormControl>
                            <Input placeholder="SN-12345" {...field} />
                          </FormControl>
                          <FormMessage />
                        </FormItem>
                      )}
                    />
                    <Button
                      type="button"
                      variant="ghost"
                      size="icon"
                      className="mt-8 text-destructive"
                      onClick={() => remove(index)}
                      disabled={fields.length === 1}
                    >
                      <Trash2 className="h-4 w-4" />
                    </Button>
                  </div>
                ))}
              </div>

              <Button
                type="button"
                variant="outline"
                onClick={() => append({ product_id: '', serial_number: '' })}
                className="w-full border-dashed"
              >
                <Plus className="mr-2 h-4 w-4" />
                Add Another Row
              </Button>

              <div className="flex justify-end pt-4">
                <Button type="submit" disabled={isPending}>
                  {isPending ? 'Creating...' : 'Create Assets'}
                </Button>
              </div>
            </form>
          </Form>
        </CardContent>
      </Card>
    </div>
  )
}
