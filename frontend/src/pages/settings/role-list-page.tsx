import { RoleForm } from "@/features/iam/components/role-form";
import { PageHeader } from "@/components/layout/page-header";
import { DataTable } from "@/components/ui/data-table";
import { Button } from "@/components/ui/button";
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from "@/components/ui/dialog";
import { useQuery } from "@tanstack/react-query";
import { iam } from "@/api/sdk/iam";
import { ColumnDef } from "@tanstack/react-table";
import { Role } from "@/api/types";
import { DataTableColumnHeader } from "@/components/ui/data-table-column-header";
import { Link } from "react-router-dom";
import { Eye, Plus } from "lucide-react";
import { useState } from "react";

export default function RoleListPage() {
    const [isCreateOpen, setIsCreateOpen] = useState(false);

    const { data: rolesData, isLoading } = useQuery({
        queryKey: ["iam-roles"],
        queryFn: () => iam.roles.list({ limit: 100 }),
    });

    const roles = rolesData?.data || [];

    const columns: ColumnDef<Role>[] = [
        {
            accessorKey: "name",
            header: ({ column }) => <DataTableColumnHeader column={column} title="Name" />,
        },
        {
            accessorKey: "created_at",
            header: ({ column }) => <DataTableColumnHeader column={column} title="Created At" />,
            cell: ({ row }) => new Date(row.original.created_at).toLocaleDateString(),
        },
        {
            id: "actions",
            cell: ({ row }) => {
                return (
                    <Button asChild variant="ghost" size="sm">
                        <Link to={`/settings/roles/${row.original.id}`}>
                            <Eye className="mr-2 h-4 w-4" />
                            View & Permissions
                        </Link>
                    </Button>
                );
            },
        },
    ];

    return (
        <div className="space-y-6">
            <PageHeader
                title="Role Management"
                description="Define roles and their permissions."
                actions={
                    <Dialog open={isCreateOpen} onOpenChange={setIsCreateOpen}>
                        <DialogTrigger asChild>
                            <Button>
                                <Plus className="mr-2 h-4 w-4" />
                                Create Role
                            </Button>
                        </DialogTrigger>
                        <DialogContent>
                            <DialogHeader>
                                <DialogTitle>Create New Role</DialogTitle>
                                <DialogDescription>
                                    Define a new role for the system.
                                </DialogDescription>
                            </DialogHeader>
                            <RoleForm onSuccess={() => setIsCreateOpen(false)} />
                        </DialogContent>
                    </Dialog>
                }
            />
            {isLoading ? (
                <div>Loading roles...</div>
            ) : (
                <DataTable columns={columns} data={roles} searchKey="name" />
            )}
        </div>
    );
}
