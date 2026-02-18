
import { RouteObject } from "react-router-dom";
import { lazy } from "react";
import { PermissionGuard } from "@/components/auth/permission-guard";
import { PERMISSIONS } from "@/features/auth/permissions";

const UserListPage = lazy(() => import("@/pages/settings/user-list-page"));
const RoleListPage = lazy(() => import("@/pages/settings/role-list-page"));
const RoleDetailsPage = lazy(() => import("@/pages/settings/role-details-page"));

const SettingsLayout = lazy(() => import("@/pages/settings/settings-layout"));

export const settingsRoutes: RouteObject[] = [
    {
        path: "settings",
        element: <SettingsLayout />,
        children: [
            {
                index: true,
                element: <PermissionGuard permissions={[PERMISSIONS.USERS.READ]}><UserListPage /></PermissionGuard>, // Default to users for now, or create a profile page
            },
            {
                path: "users",
                element: (
                    <PermissionGuard permissions={[PERMISSIONS.USERS.READ]}>
                        <UserListPage />
                    </PermissionGuard>
                ),
            },
            {
                path: "roles",
                element: (
                    <PermissionGuard permissions={[PERMISSIONS.IAM.VIEW]}>
                        <RoleListPage />
                    </PermissionGuard>
                ),
            },
            {
                path: "roles/:id",
                element: (
                    <PermissionGuard permissions={[PERMISSIONS.IAM.MANAGE]}>
                        <RoleDetailsPage />
                    </PermissionGuard>
                ),
            },
        ],
    },
];
