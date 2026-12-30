import { i18n } from '@/main'
import router from '@/router'
import { logout, type UserPermission } from '@/services/api-schema'
import { setLoggedInCookie } from '@/services/helpers'
import { visibleStaffDashboardTabs } from '@/services/staffDashboard'
import { useUserStore } from '@/stores/user'

// the menus are shown on desktop (menu bar, profile popover) and in the drawer on mobile

export const mainNavItems = (permissions: UserPermission[]) => {
  const { t } = i18n.global
  return [
    { label: t('nav.torrents'), icon: 'pi pi-list', route: '/torrents' },
    { label: t('nav.top'), icon: 'pi pi-trophy', route: '/top' },
    { label: t('nav.artists'), icon: 'pi pi-users', route: '/artists' },
    { label: t('nav.series'), icon: 'pi pi-th-large', route: '/series' },
    { label: t('nav.collages'), icon: 'pi pi-images', route: '/collages' },
    { label: t('nav.requests'), icon: 'pi pi-shopping-cart', route: '/torrent-requests' },
    { label: t('nav.forum'), icon: 'pi pi-comments', route: '/forum' },
    ...(permissions.includes('search_users') ? [{ label: t('nav.users'), icon: 'pi pi-id-card', route: '/users' }] : []),
    { label: t('nav.rules'), icon: 'pi pi-book', route: '/wiki/article/1' },
    { label: t('nav.wiki'), icon: 'pi pi-info-circle', route: '/wiki/article/2' },
    { label: t('nav.tags'), icon: 'pi pi-tags', route: '/title-group-tags' },
    ...(visibleStaffDashboardTabs(permissions).length > 0 ? [{ label: t('nav.staff_dashboard'), icon: 'pi pi-shield', route: '/staff-dashboard' }] : []),
  ]
}

export const profileNavItems = (userId: number) => {
  const { t } = i18n.global
  return [
    { label: t('conversation.conversation', 2), icon: 'pi pi-envelope', route: '/conversations' },
    { label: t('notification.notification', 2), icon: 'pi pi-bullseye', route: '/notifications' },
    { label: t('subscription.subscription', 2), icon: 'pi pi-bell', route: '/subscriptions' },
    { label: t('staff_pm.staff_pm', 2), icon: 'pi pi-info-circle', route: '/staff-pms' },
    { label: t('invitation.invitation', 2), icon: 'pi pi-user-plus', route: '/invitations' },
    { label: t('general.bookmarks'), icon: 'pi pi-bookmark', route: `/torrents?user_id_bookmarks=${userId}` },
    { label: t('user_settings.settings'), icon: 'pi pi-cog', route: '/user-settings' },
  ]
}

export const logOut = () =>
  logout()
    .catch(() => {
      // Ignore errors (token may already be expired)
    })
    .then(() => {
      localStorage.removeItem('arcadia_token')
      localStorage.removeItem('arcadia_refreshToken')
      localStorage.removeItem('arcadia_user')
      return setLoggedInCookie(false)
    })
    .then(() => router.push('/login'))
    // only once the page left is gone, as it still displays the user until then
    .finally(() => useUserStore().removeUser())
