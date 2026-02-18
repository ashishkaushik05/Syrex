import { useQuery } from '@tanstack/react-query'
import { orgs } from '@/api/sdk/org'
import { HierarchyGraph } from '@/components/hierarchy/HierarchyGraph'
import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Loader2 } from 'lucide-react'
import { useAuthStore } from '@/features/auth/store'

export default function HierarchyPage() {
    const { organizations } = useAuthStore()

    // Use the first organization ID for now. 
    // Ideally, valid user should have at least one org or be root.
    // If user is super-admin (root), they might not have orgs in context in the same way, 
    // but for now let's assume we want to visualize the hierarchy of the first org they belong to.
    // Or we might want to fetch "my" hierarchy.
    // The backend endpoint `get_hierarchy(org_id)` returns hierarchy starting from that node or including it?
    // Let's assume we want to show hierarchy for the current active org or the first found.

    const targetOrgId = organizations?.[0]?.id

    const { data: hierarchyData, isLoading, error } = useQuery({
        queryKey: ['org-hierarchy', targetOrgId],
        queryFn: () => {
            if (!targetOrgId) throw new Error("No organization context found")
            return orgs.getHierarchy(targetOrgId)
        },
        enabled: !!targetOrgId
    })

    // If no orgs, maybe show a "Create your first org" message or similar?
    // For now, simple fallback.

    return (
        <div className="container mx-auto py-6 space-y-6">
            <div className="flex flex-col gap-2">
                <h1 className="text-3xl font-bold tracking-tight">Organization Hierarchy</h1>
                <p className="text-muted-foreground">Visualize your organization structure, branches, and leadership.</p>
            </div>

            {!targetOrgId ? (
                <Card>
                    <CardHeader>
                        <CardTitle>No Organization Found</CardTitle>
                        <CardDescription>You do not belong to any organization yet.</CardDescription>
                    </CardHeader>
                </Card>
            ) : isLoading ? (
                <div className="flex items-center justify-center h-[400px]">
                    <Loader2 className="h-8 w-8 animate-spin text-primary" />
                </div>
            ) : error ? (
                <Card className="border-destructive/50">
                    <CardHeader>
                        <CardTitle className="text-destructive">Error Loading Hierarchy</CardTitle>
                        <CardDescription>{(error as Error).message}</CardDescription>
                    </CardHeader>
                </Card>
            ) : (
                <HierarchyGraph data={hierarchyData || []} />
            )}
        </div>
    )
}
