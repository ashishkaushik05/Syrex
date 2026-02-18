import { zodResolver } from '@hookform/resolvers/zod'
import { useForm } from 'react-hook-form'
import * as z from 'zod'
import { Button } from '@/components/ui/button'
import {
  Form,
  FormControl,
  FormDescription,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from '@/components/ui/form'
import { Input } from '@/components/ui/input'
import { Textarea } from '@/components/ui/textarea'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { toast } from "sonner";
import { complaints } from '@/api/sdk/complaints'
import { inventory } from '@/api/sdk/inventory'
import { ComplaintRequestType } from '@/api/types'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useNavigate } from 'react-router-dom'
import { Loader2 } from 'lucide-react'

// Schema matching CreateComplaintRequest
const formSchema = z.object({
  asset_id: z.string().uuid({ message: 'Please select an asset' }),
  customer_name: z.string().min(1, 'Customer name is required'),
  customer_phone: z.string().min(10, 'Phone number must be at least 10 digits'),
  alternate_phone: z.string().optional(),
  address: z.string().optional(),
  city: z.string().optional(),
  state: z.string().optional(),
  pincode: z.string().optional(),
  description: z.string().min(5, 'Description must be at least 5 characters'),
  request_type: z.nativeEnum(ComplaintRequestType),
})

type FormValues = z.infer<typeof formSchema>

export function ComplaintForm() {
  const navigate = useNavigate()
  const queryClient = useQueryClient()

  // Fetch assets for selection
  const { data: assetsData, isLoading: isLoadingAssets } = useQuery({
    queryKey: ['assets', 'list'],
    queryFn: () => inventory.list({ limit: 100 }), // Basic lists for now
  })

  const form = useForm<FormValues>({
    resolver: zodResolver(formSchema),
    defaultValues: {
      customer_name: '',
      customer_phone: '',
      description: '',
      request_type: ComplaintRequestType.Performance,
    },
  })

  const createMutation = useMutation({
    mutationFn: complaints.create,
    onSuccess: (data) => {
      toast.success("Complaint registered successfully", {
        description: `Complaint ID: ${data.id.slice(0, 8)}`,
      });
      queryClient.invalidateQueries({ queryKey: ['complaints'] })
      navigate('/complaints')
    },
    onError: (error: any) => {
      toast.error(error.response?.data?.message || 'Failed to create complaint');
    },
  })

  function onSubmit(values: FormValues) {
    createMutation.mutate({
      ...values,
      alternate_phone: values.alternate_phone || null,
      address: values.address || null,
      city: values.city || null,
      state: values.state || null,
      pincode: values.pincode || null,
    })
  }

  return (
    <Form {...form}>
      <form
        onSubmit={form.handleSubmit(onSubmit)}
        className="space-y-6 max-w-2xl bg-card p-6 rounded-lg border shadow-sm"
      >
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <FormField
            control={form.control}
            name="asset_id"
            render={({ field }) => (
              <FormItem className="col-span-full">
                <FormLabel>Asset / Serial Number</FormLabel>
                <Select onValueChange={field.onChange} defaultValue={field.value}>
                  <FormControl>
                    <SelectTrigger>
                      <SelectValue placeholder="Select an asset" />
                    </SelectTrigger>
                  </FormControl>
                  <SelectContent>
                    {isLoadingAssets ? (
                      <SelectItem value="loading" disabled>
                        Loading assets...
                      </SelectItem>
                    ) : (
                      assetsData?.data.map((asset) => (
                        <SelectItem key={asset.id} value={asset.id}>
                          {asset.serial_number} ({asset.status})
                        </SelectItem>
                      ))
                    )}
                  </SelectContent>
                </Select>
                <FormDescription>Select the asset related to this complaint.</FormDescription>
                <FormMessage />
              </FormItem>
            )}
          />

          <FormField
            control={form.control}
            name="request_type"
            render={({ field }) => (
              <FormItem className="col-span-full">
                <FormLabel>Complaint Type</FormLabel>
                <Select onValueChange={field.onChange} defaultValue={field.value}>
                  <FormControl>
                    <SelectTrigger>
                      <SelectValue placeholder="Select type" />
                    </SelectTrigger>
                  </FormControl>
                  <SelectContent>
                    {Object.values(ComplaintRequestType).map((type) => (
                      <SelectItem key={type} value={type}>
                        {type.replace(/_/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase())}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                <FormMessage />
              </FormItem>
            )}
          />
        </div>

        <div className="space-y-4">
          <h3 className="text-lg font-medium">Customer Details</h3>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <FormField
              control={form.control}
              name="customer_name"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Name</FormLabel>
                  <FormControl>
                    <Input placeholder="John Doe" {...field} />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />
            <FormField
              control={form.control}
              name="customer_phone"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Phone</FormLabel>
                  <FormControl>
                    <Input placeholder="9876543210" {...field} />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />
            <FormField
              control={form.control}
              name="city"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>City</FormLabel>
                  <FormControl>
                    <Input placeholder="Mumbai" {...field} />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />
            <FormField
              control={form.control}
              name="state"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>State</FormLabel>
                  <FormControl>
                    <Input placeholder="Maharashtra" {...field} />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />
          </div>
          <FormField
            control={form.control}
            name="address"
            render={({ field }) => (
              <FormItem>
                <FormLabel>Address (Optional)</FormLabel>
                <FormControl>
                  <Textarea placeholder="Full address" {...field} />
                </FormControl>
                <FormMessage />
              </FormItem>
            )}
          />
        </div>

        <div className="space-y-4">
          <h3 className="text-lg font-medium">Issue Details</h3>
          <FormField
            control={form.control}
            name="description"
            render={({ field }) => (
              <FormItem>
                <FormLabel>Description</FormLabel>
                <FormControl>
                  <Textarea
                    placeholder="Describe the issue in detail..."
                    className="min-h-[100px]"
                    {...field}
                  />
                </FormControl>
                <FormMessage />
              </FormItem>
            )}
          />
        </div>

        <Button type="submit" disabled={createMutation.isPending} className="w-full">
          {createMutation.isPending && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
          Register Complaint
        </Button>
      </form>
    </Form>
  )
}
