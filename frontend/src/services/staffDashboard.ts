import { defineAsyncComponent, type Component } from 'vue'
import type { UserPermission } from '@/services/api-schema'

export interface StaffDashboardTab {
  value: string
  labelKey: string
  labelPlural?: boolean
  // the tab is shown if the user has at least one of these permissions
  permissions: UserPermission[]
  component: Component
  props?: Record<string, unknown>
}

// Single source of truth for the staff dashboard: the menu button is shown
// to anyone who can see at least one of these tabs.
export const staffDashboardTabs: StaffDashboardTab[] = [
  {
    value: 'userApplications',
    labelKey: 'staff.user_application.user_application',
    labelPlural: true,
    permissions: ['get_user_application'],
    component: defineAsyncComponent(() => import('@/components/staff/UserApplications.vue')),
  },
  {
    value: 'staffPms',
    labelKey: 'staff_pm.staff_pm',
    labelPlural: true,
    permissions: ['read_staff_pm'],
    component: defineAsyncComponent(() => import('@/components/staff_pm/StaffPmsTable.vue')),
  },
  {
    value: 'cssSheets',
    labelKey: 'css_sheet.css_sheet',
    labelPlural: true,
    permissions: ['edit_css_sheet', 'create_css_sheet'],
    component: defineAsyncComponent(() => import('@/components/CssSheetList.vue')),
    props: { showStaffActions: true },
  },
  {
    value: 'arcadiaSettings',
    labelKey: 'arcadia_settings.arcadia_settings',
    permissions: ['edit_arcadia_settings'],
    component: defineAsyncComponent(() => import('@/components/staff/ArcadiaSettings.vue')),
  },
  {
    value: 'emojiManagement',
    labelKey: 'emoji_management.emoji_management',
    permissions: ['edit_arcadia_settings'],
    component: defineAsyncComponent(() => import('@/components/staff/EmojisManager.vue')),
  },
  {
    value: 'userClasses',
    labelKey: 'user_class.user_class',
    labelPlural: true,
    permissions: ['edit_user_class', 'create_user_class'],
    component: defineAsyncComponent(() => import('@/components/staff/UserClassesTable.vue')),
  },
  {
    value: 'donations',
    labelKey: 'donation.donation',
    labelPlural: true,
    permissions: ['search_donation', 'create_donation', 'edit_donation', 'delete_donation'],
    component: defineAsyncComponent(() => import('@/components/staff/DonationsTable.vue')),
  },
  {
    value: 'unauthorizedAccess',
    labelKey: 'unauthorized_access.unauthorized_access',
    labelPlural: true,
    permissions: ['search_unauthorized_access'],
    component: defineAsyncComponent(() => import('@/components/staff/UnauthorizedAccessTable.vue')),
  },
  {
    value: 'userEditLogs',
    labelKey: 'user_edit_log.user_edit_log',
    labelPlural: true,
    permissions: ['search_user_edit_change_logs'],
    component: defineAsyncComponent(() => import('@/components/staff/UserEditLogsTable.vue')),
  },
  {
    value: 'appliedTags',
    labelKey: 'applied_tag.applied_tag',
    labelPlural: true,
    permissions: ['manage_title_group_tags'],
    component: defineAsyncComponent(() => import('@/components/staff/TitleGroupAppliedTagsTable.vue')),
  },
  {
    value: 'allConversations',
    labelKey: 'conversation.all_conversations',
    permissions: ['read_all_conversations'],
    component: defineAsyncComponent(() => import('@/components/staff/AllConversationsTable.vue')),
  },
  {
    value: 'userBadges',
    labelKey: 'user_badge.user_badge',
    labelPlural: true,
    permissions: [
      'create_user_badge',
      'edit_user_badge',
      'delete_user_badge',
      'create_user_badge_category',
      'edit_user_badge_category',
      'delete_user_badge_category',
    ],
    component: defineAsyncComponent(() => import('@/components/staff/UserBadgesTable.vue')),
  },
  {
    value: 'siteHighlights',
    labelKey: 'site_highlights.site_highlights',
    labelPlural: true,
    permissions: ['manage_site_highlights'],
    component: defineAsyncComponent(() => import('@/components/staff/SiteHighlightsManager.vue')),
  },
  {
    value: 'adventCalendars',
    labelKey: 'advent_calendar.advent_calendar',
    labelPlural: true,
    permissions: ['manage_advent_calendars'],
    component: defineAsyncComponent(() => import('@/components/staff/AdventCalendarsManager.vue')),
  },
  {
    value: 'maintenanceTools',
    labelKey: 'maintenance_tools.maintenance_tools',
    permissions: ['use_maintenance_tools'],
    component: defineAsyncComponent(() => import('@/components/staff/MaintenanceTools.vue')),
  },
]

export const visibleStaffDashboardTabs = (userPermissions: UserPermission[]) =>
  staffDashboardTabs.filter((tab) => tab.permissions.some((p) => userPermissions.includes(p)))
