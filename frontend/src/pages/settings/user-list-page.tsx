import { UserCreateDialog } from "@/features/users/components/user-create-dialog";
import { UserList } from "@/features/users/components/user-list";
import { useAuth } from "@/hooks/use-auth";
import { PageHeader } from "@/components/layout/page-header";

export default function UserListPage() {
    const { organizations } = useAuth();
    const currentOrgId = organizations?.[0]?.id; // Simplistic org selection for now

    if (!currentOrgId) {
        return <div>Please select an organization to view users.</div>;
    }

    return (
        <div className="space-y-6">
            <PageHeader
                title="User Management"
                description="Manage users and their access within the organization."
                actions={<UserCreateDialog orgId={currentOrgId} />}
            />
            <UserList orgId={currentOrgId} />
        </div>
    );
}
