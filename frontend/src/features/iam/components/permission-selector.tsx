
import { Checkbox } from "@/components/ui/checkbox";
import { Label } from "@/components/ui/label";
import { Permission } from "@/api/types";
import { iam } from "@/api/sdk/iam";
import { useQuery } from "@tanstack/react-query";
import { Search } from "lucide-react";
import { Input } from "@/components/ui/input";
import { useState } from "react";

interface PermissionSelectorProps {
    selectedPermissions: string[]; // Permission IDs
    onPermissionChange: (permissionKey: string, checked: boolean) => void;
}

// Group permissions by resource for better UX
const GROUP_MAPPING: Record<string, string[]> = {
    "Organization": ["org:manage", "org:view"],
    "IAM": ["iam:manage", "iam:view"],
    "Assets": ["assets:read", "assets:write", "assets:delete"],
    "Catalog": ["catalog:read", "catalog:write", "catalog:delete"],
    "Outlets": ["outlet:read", "outlet:write", "outlet:delete"],
    "Complaints": ["complaint:read", "complaint:write", "complaint:delete"],
    "Warranty": ["warranty:read", "warranty:write"],
    "Attachments": ["attachment:read", "attachment:write", "attachment:delete"],
    "Audit": ["audit:view"],
    "Users": ["users:read", "users:write", "users:delete"],
    "Reports": ["reports:view", "reports:export"],
    "Workflow": ["workflow:view", "workflow:manage", "workflow:execute"],
};

export function PermissionSelector({
    selectedPermissions,
    onPermissionChange,
}: PermissionSelectorProps) {
    const [search, setSearch] = useState("");

    // We could fetch dynamic permissions if they are stored in DB,
    // but for now we have a static enum mapping.
    // If we need ID-based attachment, we should fetch from 'iam.permissions.list'.
    // Let's assume we work with KEYS for display, but need IDs for API?
    // The 'Identity' struct uses KEYS.
    // The 'Role' struct? 'iam.roles.attachPermission' takes 'permissionId'.
    // So we definitely need to fetch permissions to get their IDs.

    const { data: permissionsData, isLoading } = useQuery({
        queryKey: ["iam-permissions"],
        queryFn: () => iam.permissions.list({ limit: 100 }),
    });

    const permissions = permissionsData?.data || [];

    const filteredGroups = Object.entries(GROUP_MAPPING).reduce((acc, [group, keys]) => {
        const groupPerms = permissions.filter(p => keys.includes(p.key) && p.key.includes(search.toLowerCase()));
        if (groupPerms.length > 0) {
            acc[group] = groupPerms;
        }
        return acc;
    }, {} as Record<string, Permission[]>);

    if (isLoading) return <div>Loading permissions...</div>;

    return (
        <div className="space-y-4 border rounded-md p-4">
            <div className="flex items-center space-x-2">
                <Search className="h-4 w-4 text-muted-foreground" />
                <Input
                    placeholder="Search permissions..."
                    value={search}
                    onChange={(e) => setSearch(e.target.value)}
                    className="h-8"
                />
            </div>
            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6 max-h-[400px] overflow-y-auto">
                {Object.entries(filteredGroups).map(([group, perms]) => (
                    <div key={group} className="space-y-2">
                        <h4 className="font-semibold text-sm text-muted-foreground">{group}</h4>
                        {perms.map((perm) => (
                            <div key={perm.id} className="flex items-start space-x-2">
                                <Checkbox
                                    id={perm.id}
                                    checked={selectedPermissions.includes(perm.id)} // Using ID for selection
                                    onCheckedChange={(checked: boolean | string) =>
                                        onPermissionChange(perm.id, checked === true)
                                    }
                                />
                                <div className="grid gap-1.5 leading-none">
                                    <Label
                                        htmlFor={perm.id}
                                        className="text-sm font-medium leading-none peer-disabled:cursor-not-allowed peer-disabled:opacity-70"
                                    >
                                        {perm.key}
                                    </Label>
                                    <p className="text-xs text-muted-foreground">
                                        {perm.description || "No description"}
                                    </p>
                                </div>
                            </div>
                        ))}
                    </div>
                ))}
            </div>
        </div>
    );
}
