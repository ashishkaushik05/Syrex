import { PageHeader } from '@/components/layout/page-header'
import { useOutlet, useUpdateOutlet } from '@/features/outlets/api/outlet-queries'
import { OutletForm } from '@/features/outlets/components/outlet-form'
import { useNavigate, useParams } from 'react-router-dom'
import { toast } from 'sonner'
import { AppLoader } from '@/components/layout/app-loader'

export default function OutletEditPage() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const { data: outlet, isLoading } = useOutlet(id!)
  const { mutate: updateOutlet, isPending: isUpdating } = useUpdateOutlet()

  if (isLoading) return <AppLoader />
  if (!outlet) return <div>Outlet not found</div>

  return (
    <div className="space-y-6 max-w-2xl">
      <PageHeader title={`Edit ${outlet.name}`} description="Update outlet details." />
      <div className="rounded-lg border p-6 bg-card text-card-foreground shadow-sm">
        <OutletForm
          defaultValues={{
            ...outlet,
            address: outlet.address ?? undefined,
            email: outlet.email ?? undefined,
            phone: outlet.phone ?? undefined,
            city: outlet.city ?? undefined,
            state: outlet.state ?? undefined,
            pincode: outlet.pincode ?? undefined,
            pan_number: outlet.pan_number ?? undefined,
            gst_number: outlet.gst_number ?? undefined,
          }}
          submitLabel="Update Outlet"
          onSubmit={(data) => {
            updateOutlet(
              { id: id!, data },
              {
                onSuccess: () => {
                  toast.success('Outlet updated successfully')
                  navigate('/outlets')
                },
                onError: () => {
                  toast.error('Failed to update outlet')
                },
              },
            )
          }}
          isLoading={isUpdating}
        />
      </div>
    </div>
  )
}
