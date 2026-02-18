
import { Button } from "@/components/ui/button";
import {
    Form,
    FormControl,
    FormDescription,
    FormField,
    FormItem,
    FormLabel,
    FormMessage,
} from "@/components/ui/form";
import { Input } from "@/components/ui/input";
import { zodResolver } from "@hookform/resolvers/zod";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Loader2 } from "lucide-react";
import { useForm } from "react-hook-form";
import { toast } from "sonner";
import * as z from "zod";
import { iam } from "@/api/sdk/iam";
import { CreateRoleRequest } from "@/api/types";

const formSchema = z.object({
    name: z.string().min(2, "Role name must be at least 2 characters"),
});

type FormValues = z.infer<typeof formSchema>;

interface RoleFormProps {
    onSuccess?: () => void;
}

export function RoleForm({ onSuccess }: RoleFormProps) {
    const queryClient = useQueryClient();

    const form = useForm<FormValues>({
        resolver: zodResolver(formSchema),
        defaultValues: {
            name: "",
        },
    });

    const createMutation = useMutation({
        mutationFn: (values: CreateRoleRequest) => iam.roles.create(values),
        onSuccess: () => {
            toast.success("Role created successfully");
            queryClient.invalidateQueries({ queryKey: ["iam-roles"] });
            form.reset();
            onSuccess?.();
        },
        onError: (error: any) => {
            toast.error(error.response?.data?.message || "Failed to create role");
        },
    });

    function onSubmit(values: FormValues) {
        createMutation.mutate(values);
    }

    return (
        <Form {...form}>
            <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
                <FormField
                    control={form.control}
                    name="name"
                    render={({ field }) => (
                        <FormItem>
                            <FormLabel>Role Name</FormLabel>
                            <FormControl>
                                <Input placeholder="e.g. Area Manager" {...field} />
                            </FormControl>
                            <FormDescription>
                                The name of the role. This will be displayed to users.
                            </FormDescription>
                            <FormMessage />
                        </FormItem>
                    )}
                />
                <Button type="submit" disabled={createMutation.isPending}>
                    {createMutation.isPending && (
                        <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                    )}
                    Create Role
                </Button>
            </form>
        </Form>
    );
}
