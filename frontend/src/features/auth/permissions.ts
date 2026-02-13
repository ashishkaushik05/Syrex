export const PERMISSIONS = {
  ORG: {
    VIEW: 'org:view',
    MANAGE: 'org:manage',
  },
  IAM: {
    VIEW: 'iam:view',
    MANAGE: 'iam:manage',
  },
  CATALOG: {
    READ: 'catalog:read',
    WRITE: 'catalog:write',
    DELETE: 'catalog:delete',
  },
  ASSETS: {
    READ: 'assets:read',
    WRITE: 'assets:write',
    DELETE: 'assets:delete',
  },
  OUTLET: {
    READ: 'outlet:read',
    WRITE: 'outlet:write',
    DELETE: 'outlet:delete',
  },
  COMPLAINT: {
    READ: 'complaint:read',
    WRITE: 'complaint:write',
  },
  WARRANTY: {
    READ: 'warranty:read',
    WRITE: 'warranty:write',
  },
  WORKFLOW: {
    MANAGE: 'workflow:manage',
    EXECUTE: 'workflow:execute',
  },
  AUDIT: {
    VIEW: 'audit:view',
  },
  ATTACHMENT: {
    READ: 'attachment:read',
    WRITE: 'attachment:write',
    DELETE: 'attachment:delete',
  },
  REPORTS: {
    VIEW: 'reports:view',
    EXPORT: 'reports:export',
  },
} as const

export type Permission = typeof PERMISSIONS[keyof typeof PERMISSIONS][keyof typeof PERMISSIONS[keyof typeof PERMISSIONS]]
