import { zodResolver } from "@hookform/resolvers/zod"
import { useForm } from "react-hook-form"
import * as z from "zod"
import { Button } from "@/components/ui/button"
import {
    Form,
    FormControl,
    FormDescription,
    FormField,
    FormItem,
    FormLabel,
    FormMessage,
} from "@/components/ui/form"
import { Input } from "@/components/ui/input"
import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from "@/components/ui/select"
import { useEffect } from "react"

const orgSchema = z.object({
    name: z.string().min(2, {
        message: "Name must be at least 2 characters.",
    }),
    slug: z.string().min(2, {
        message: "Slug must be at least 2 characters.",
    }).regex(/^[a-z0-9-]+$/, {
        message: "Slug must contain only lowercase letters, numbers, and hyphens."
    }),
    type: z.enum(['CLIENT', 'SERVICE_PROVIDER', 'VENDOR']),
})

type OrgFormValues = z.infer<typeof orgSchema>

interface OrgFormProps {
    defaultValues?: Partial<OrgFormValues>
    onSubmit: (data: OrgFormValues) => void
    isLoading?: boolean
    submitLabel?: string
}

export function OrgForm({
    defaultValues,
    onSubmit,
    isLoading,
    submitLabel = "Create Organization"
}: OrgFormProps) {
    const form = useForm<OrgFormValues>({
        resolver: zodResolver(orgSchema),
        defaultValues: defaultValues || {
            name: "",
            slug: "",
            type: "CLIENT",
        },
    })

    // Reset form if defaultValues change (e.g. data loaded)
    useEffect(() => {
        if (defaultValues) {
            form.reset(defaultValues)
        }
    }, [defaultValues, form])

    return (
        <Form {...form}>
            <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-6">
                <FormField
                    control={form.control}
                    name="name"
                    render={({ field }) => (
                        <FormItem>
                            <FormLabel>Name</FormLabel>
                            <FormControl>
                                <Input placeholder="Acme Corp" {...field} />
                            </FormControl>
                            <FormMessage />
                        </FormItem>
                    )}
                />

                <FormField
                    control={form.control}
                    name="slug"
                    render={({ field }) => (
                        <FormItem>
                            <FormLabel>Slug</FormLabel>
                            <FormControl>
                                <Input placeholder="acme-corp" {...field} />
                            </FormControl>
                            <FormDescription>
                                Unique identifier for the organization URL used in subdomains or paths.
                            </FormDescription>
                            <FormMessage />
                        </FormItem>
                    )}
                />

                <FormField
                    control={form.control}
                    name="type"
                    render={({ field }) => (
                        <FormItem>
                            <FormLabel>Type</FormLabel>
                            <Select onValueChange={field.onChange} defaultValue={field.value} value={field.value}>
                                <FormControl>
                                    <SelectTrigger>
                                        <SelectValue placeholder="Select type" />
                                    </SelectTrigger>
                                </FormControl>
                                <SelectContent>
                                    <SelectItem value="CLIENT">Client</SelectItem>
                                    <SelectItem value="SERVICE_PROVIDER">Service Provider</SelectItem>
                                    <SelectItem value="VENDOR">Vendor</SelectItem>
                                </SelectContent>
                            </Select>
                            <FormMessage />
                        </FormItem>
                    )}
                />

                <Button type="submit" disabled={isLoading}>
                    {isLoading ? "Saving..." : submitLabel}
                </Button>
            </form>
        </Form>
    )
}
