import { useParams, Link } from "react-router-dom"
import { useOrg, useUpdateOrg } from "@/features/org/api/org-queries"
import { PageHeader } from "@/components/layout/page-header"
import { Button } from "@/components/ui/button"
import { OrgForm } from "@/features/org/components/org-form"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { UserList } from "@/features/users/components/user-list"

export default function OrgDetailsPage() {
    const { id } = useParams<{ id: string }>()
    const { data: org, isLoading } = useOrg(id!)
    const updateOrg = useUpdateOrg()

    if (isLoading) return <div>Loading...</div>
    if (!org) return <div>Organization not found</div>

    return (
        <div className="space-y-6">
            <PageHeader
                title={org.name}
                description={org.slug}
                actions={
                    <Button variant="outline" asChild>
                        <Link to="/org">Back to List</Link>
                    </Button>
                }
            />

            <Tabs defaultValue="details" className="w-full">
                <TabsList>
                    <TabsTrigger value="details">Details</TabsTrigger>
                    <TabsTrigger value="users">Users</TabsTrigger>
                </TabsList>
                <TabsContent value="details">
                    <div className="grid gap-6 md:grid-cols-2">
                        <Card>
                            <CardHeader>
                                <CardTitle>Organization Details</CardTitle>
                            </CardHeader>
                            <CardContent>
                                <OrgForm
                                    defaultValues={org}
                                    onSubmit={(data) => {
                                        updateOrg.mutate({ id: org.id, data })
                                    }}
                                    isLoading={updateOrg.isPending}
                                    submitLabel="Update Organization"
                                />
                            </CardContent>
                        </Card>
                    </div>
                </TabsContent>
                <TabsContent value="users">
                    <UserList orgId={org.id} />
                </TabsContent>
            </Tabs>
        </div>
    )
}
