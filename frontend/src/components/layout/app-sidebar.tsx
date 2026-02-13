import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupContent,
    SidebarGroupLabel,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarRail,
} from "@/components/ui/sidebar"
import { LayoutDashboard, Users, Building2, Package, History } from "lucide-react"
import { useLocation, Link } from "react-router-dom"
import { UserNav } from "./user-nav"
import { OrgSwitcher } from "./org-switcher"
import { usePermissions } from "@/hooks/use-permissions"

import { PERMISSIONS } from "@/features/auth/permissions"

// ... existing imports

// Menu items.
const items = [
    {
        title: "Dashboard",
        url: "/",
        icon: LayoutDashboard,
    },
    {
        title: "Organization",
        url: "/org",
        icon: Building2,
        permission: PERMISSIONS.ORG.VIEW,
    },
    {
        title: "Users",
        url: "/users",
        icon: Users,
        // Assuming user management falls under org management or has its own (checking api_spec... api_spec lists users under orgs or auth, but generally org:view for list)
        // Actually api_spec mentions /users for admin. Let's use ORG.VIEW for now or if strict, IAM.VIEW? 
        // Spec: /orgs/{id}/users -> org:view
        // Spec: /users -> Authenticated (Admin)
        // Let's use PERMISSIONS.ORG.VIEW as a safe default for now for "Users" in context of Org
        permission: PERMISSIONS.ORG.VIEW,
    },
    {
        title: "Inventory",
        url: "/inventory",
        icon: Package,
        permission: PERMISSIONS.ASSETS.READ,
    },
    {
        title: "History",
        url: "/history",
        icon: History,
        permission: PERMISSIONS.AUDIT.VIEW,
    },
]

export function AppSidebar() {
    const location = useLocation()
    const { hasPermission } = usePermissions()

    const filteredItems = items.filter(item => {
        if (item.permission && !hasPermission(item.permission)) {
            return false
        }
        return true
    })

    return (
        <Sidebar collapsible="icon">
            <SidebarHeader>
                <OrgSwitcher />
            </SidebarHeader>
            <SidebarContent>
                <SidebarGroup>
                    <SidebarGroupLabel>Platform</SidebarGroupLabel>
                    <SidebarGroupContent>
                        <SidebarMenu>
                            {filteredItems.map((item) => (
                                <SidebarMenuItem key={item.title}>
                                    <SidebarMenuButton
                                        asChild
                                        isActive={location.pathname === item.url}
                                        tooltip={item.title}
                                    >
                                        <Link to={item.url}>
                                            <item.icon />
                                            <span>{item.title}</span>
                                        </Link>
                                    </SidebarMenuButton>
                                </SidebarMenuItem>
                            ))}
                        </SidebarMenu>
                    </SidebarGroupContent>
                </SidebarGroup>
            </SidebarContent>
            <SidebarFooter>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <UserNav />
                    </SidebarMenuItem>
                </SidebarMenu>
            </SidebarFooter>
            <SidebarRail />
        </Sidebar>
    )
}
