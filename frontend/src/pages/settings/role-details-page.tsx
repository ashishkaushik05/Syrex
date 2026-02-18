
import { useParams } from "react-router-dom";
import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import { iam } from "@/api/sdk/iam";
import { PageHeader } from "@/components/layout/page-header";
import { PermissionSelector } from "@/features/iam/components/permission-selector";
import { toast } from "sonner";
import { Loader2 } from "lucide-react";

export default function RoleDetailsPage() {
    const { id } = useParams<{ id: string }>();
    const queryClient = useQueryClient();

    // Fetch Role Details
    const { data: role, isLoading: isLoadingRole } = useQuery({
        queryKey: ["iam-role", id],
        queryFn: () => iam.roles.get(id!),
        enabled: !!id,
    });

    // Fetch Attached Permissions
    const { data: permissionsData, isLoading: isLoadingPermissions } = useQuery({
        queryKey: ["iam-role-permissions", id],
        queryFn: () => iam.roles.listPermissions(id!, { limit: 1000 }), // Fetch all
        enabled: !!id,
    });

    const attachedPermissionIds = permissionsData?.data.map((p) => p.id) || [];

    // Mutations
    const attachMutation = useMutation({
        mutationFn: (permissionId: string) => iam.roles.attachPermission(id!, permissionId),
        onSuccess: () => {
            toast.success("Permission attached");
            queryClient.invalidateQueries({ queryKey: ["iam-role-permissions", id] });
        },
        onError: () => toast.error("Failed to attach permission"),
    });

    const detachMutation = useMutation({
        mutationFn: (permissionId: string) => iam.roles.detachPermission(id!, permissionId),
        onSuccess: () => {
            toast.success("Permission detached");
            queryClient.invalidateQueries({ queryKey: ["iam-role-permissions", id] });
        },
        onError: () => toast.error("Failed to detach permission"),
    });

    const handlePermissionChange = (permissionId: string, checked: boolean) => {
        if (checked) {
            attachMutation.mutate(permissionId);
        } else {
            detachMutation.mutate(permissionId);
        }
    };

    if (isLoadingRole || isLoadingPermissions) {
        return (
            <div className="flex justify-center items-center h-full">
                <Loader2 className="h-8 w-8 animate-spin" />
            </div>
        );
    }

    if (!role) {
        return <div>Role not found</div>;
    }

    return (
        <div className="space-y-6">
            <PageHeader
                title={`Role: ${role.name}`}
                description={`Manage permissions for ${role.name}. Changes take effect immediately.`}
                showBackButton
            />

            <div className="space-y-4">
                <h3 className="text-lg font-medium">Permissions</h3>
                <PermissionSelector
                    selectedPermissions={attachedPermissionIds}
                    onPermissionChange={handlePermissionChange}
                />
            </div>
        </div>
    );
}
