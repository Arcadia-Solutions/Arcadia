import { expect, it, vi } from 'vitest'
import type { UserPermission } from '../api-schema'
import { staffDashboardTabs, visibleStaffDashboardTabs } from '../staffDashboard'

vi.mock('@/main', () => ({}))

it.each<[UserPermission[], string[]]>([
  [[], []],
  [['upload_torrent'], []],
  [['read_staff_pm'], ['staffPms']],
  // any permission of a tab is enough, and one permission can open several tabs
  [['create_css_sheet'], ['cssSheets']],
  [['edit_css_sheet', 'create_css_sheet'], ['cssSheets']],
  [['edit_arcadia_settings'], ['arcadiaSettings', 'emojiManagement']],
  // in the order of the dashboard, not of the permissions
  [
    ['use_maintenance_tools', 'delete_donation', 'get_user_application'],
    ['userApplications', 'donations', 'maintenanceTools'],
  ],
])('the permissions %j show the staff dashboard tabs %j', (permissions, expected) => {
  expect(visibleStaffDashboardTabs(permissions).map(({ value }) => value)).toEqual(expected)
})

it('shows every tab to a user with all the permissions', () => {
  expect(visibleStaffDashboardTabs(staffDashboardTabs.flatMap(({ permissions }) => permissions))).toEqual(staffDashboardTabs)
})
