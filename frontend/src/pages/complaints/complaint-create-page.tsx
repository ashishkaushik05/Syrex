import { PageHeader } from '@/components/layout/page-header'
import { ComplaintForm } from '@/features/complaints/components/complaint-form'

export default function ComplaintCreatePage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="New Complaint"
        description="Register a new customer complaint."
        showBackButton
      />
      {/* ComplaintForm now handles submission and navigation internally */}
      <ComplaintForm />
    </div>
  )
}
