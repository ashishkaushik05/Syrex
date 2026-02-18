import { PageHeader } from '@/components/layout/page-header'
import { useCreateOutlet } from '@/features/outlets/api/outlet-queries'
import { OutletForm } from '@/features/outlets/components/outlet-form'
import { useNavigate } from 'react-router-dom'
import { toast } from 'sonner'

export default function OutletCreatePage() {
  const navigate = useNavigate()
  const { mutate: createOutlet, isPending } = useCreateOutlet()

  return (
    <div className="space-y-6 max-w-2xl">
      <PageHeader title="Create Outlet" description="Add a new store or branch location." />
      <div className="rounded-lg border p-6 bg-card text-card-foreground shadow-sm">
        <OutletForm
          onSubmit={(data) => {
            createOutlet(data, {
              onSuccess: () => {
                toast.success('Outlet created successfully')
                navigate('/outlets')
              },
              onError: () => {
                toast.error('Failed to create outlet')
              },
            })
          }}
          isLoading={isPending}
        />
      </div>
    </div>
  )
}
