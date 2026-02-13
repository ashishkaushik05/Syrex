import { Link, useNavigate } from "react-router-dom"
import { useCreateOrg } from "@/features/org/api/org-queries"
import { PageHeader } from "@/components/layout/page-header"
import { Button } from "@/components/ui/button"
import { OrgForm } from "@/features/org/components/org-form"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"

export default function OrgCreatePage() {
    const navigate = useNavigate()
    const createOrg = useCreateOrg()

    return (
        <div className="space-y-6">
            <PageHeader
                title="Create Organization"
                description="Add a new organization to the system."
                actions={
                    <Button variant="outline" asChild>
                        <Link to="/org">Cancel</Link>
                    </Button>
                }
            />

            <div className="grid gap-6 md:grid-cols-2">
                <Card>
                    <CardHeader>
                        <CardTitle>Organization Details</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <OrgForm
                            onSubmit={(data) => {
                                createOrg.mutate(data, {
                                    onSuccess: () => navigate('/org')
                                })
                            }}
                            isLoading={createOrg.isPending}
                        />
                    </CardContent>
                </Card>
            </div>
        </div>
    )
}
