import { zodResolver } from '@hookform/resolvers/zod'
import { useForm } from 'react-hook-form'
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
import { useEffect } from 'react'
import { OrganizationType } from '@/api/types'

const orgSchema = z.object({
  name: z.string().min(2, {
    message: 'Name must be at least 2 characters.',
  }),
  type: z.nativeEnum(OrganizationType),
})

type OrgFormValues = z.infer<typeof orgSchema>

interface OrgFormProps {
  defaultValues?: Partial<OrgFormValues>
  onSubmit: (data: any) => void
  isLoading?: boolean
  submitLabel?: string
}

export function OrgForm({
  defaultValues,
  onSubmit,
  isLoading,
  submitLabel = 'Create Organization',
}: OrgFormProps) {
  const form = useForm<OrgFormValues>({
    resolver: zodResolver(orgSchema),
    defaultValues: defaultValues || {
      name: '',
      type: OrganizationType.Company,
    },
  })

  // Reset form if defaultValues change (e.g. data loaded)
  useEffect(() => {
    if (defaultValues) {
      form.reset(defaultValues)
    }
  }, [defaultValues, form])

  return (
    <Form {...form}>
      <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-6">
        <FormField
          control={form.control}
          name="name"
          render={({ field }) => (
            <FormItem>
              <FormLabel>Name</FormLabel>
              <FormControl>
                <Input placeholder="Acme Corp" {...field} />
              </FormControl>
              <FormMessage />
            </FormItem>
          )}
        />

        <FormField
          control={form.control}
          name="type"
          render={({ field }) => (
            <FormItem>
              <FormLabel>Type</FormLabel>
              <Select onValueChange={field.onChange} defaultValue={field.value} value={field.value}>
                <FormControl>
                  <SelectTrigger>
                    <SelectValue placeholder="Select type" />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  <SelectItem value={OrganizationType.Company}>Company</SelectItem>
                  <SelectItem value={OrganizationType.Region}>Region</SelectItem>
                  <SelectItem value={OrganizationType.Outlet}>Outlet</SelectItem>
                  <SelectItem value={OrganizationType.ServiceHead}>Service Head</SelectItem>
                  <SelectItem value={OrganizationType.Warehouse}>Warehouse</SelectItem>
                </SelectContent>
              </Select>
              <FormMessage />
            </FormItem>
          )}
        />

        <Button type="submit" disabled={isLoading}>
          {isLoading ? 'Saving...' : submitLabel}
        </Button>
      </form>
    </Form>
  )
}
