<template>
  <div class="flex flex-column gap-3">
    <LoadingImage :imageLink="user.avatar" :fallback="defaultUserAvatar" :alt="user.username + '\'s avatar'" class="avatar full-width" />
    <ContentContainer :container-title="t('community.statistics')">
      <template v-for="row in statistics" :key="row.label">
        {{ row.label }}:
        <span v-if="row.tooltip" v-tooltip.top="row.tooltip">{{ row.text }}</span>
        <template v-else>{{ row.text }}</template>
        <RouterLink v-if="row.link" :to="row.link" class="ml-1">
          <i v-tooltip.top="t('general.see_the_list')" class="pi pi-list list-icon" />
        </RouterLink>
        <br />
      </template>
    </ContentContainer>
    <ContentContainer :container-title="t('community.community')">
      <template v-for="row in communityStatistics" :key="row.label">
        {{ row.label }}: {{ row.text }}
        <RouterLink v-if="row.link" :to="row.link">
          <i v-tooltip.top="t('general.see_the_list')" class="pi pi-list list-icon" />
        </RouterLink>
        <br />
      </template>
    </ContentContainer>
  </div>
</template>

<script setup lang="ts">
import defaultUserAvatar from '@/assets/default_user_avatar'
import { computed } from 'vue'
import ContentContainer from '../ContentContainer.vue'
import { useI18n } from 'vue-i18n'
import { bytesToReadable, timeAgo, formatDate, formatBp, formatNumber, secondsToReadable } from '@/services/helpers'
import LoadingImage from '../LoadingImage.vue'
import { DisplayableUserStats, HideableUserList, type PublicUser, type User } from '@/services/api-schema'
import { useUserStatLabel } from '@/composables/useUserStatLabel'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { useUserStore } from '@/stores/user'

const { t } = useI18n()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()
const userStore = useUserStore()
const userStatLabel = useUserStatLabel()

const props = defineProps<{
  user: User | PublicUser
  // not set when they are disabled, or when the requesting user cannot see them
  hitAndRuns?: number | null
}>()

// a displayed line of the sidebar. a statistic hidden site wide, or hidden by the user with their
// paranoia settings, has no line at all
interface UserStatisticRow {
  label: string
  text: string
  tooltip?: string
  // set when the statistic is also displayed as a list, that the amount links to
  link?: string
}

const shouldStatBeDisplayed = (stat: DisplayableUserStats) => publicArcadiaSettings.displayable_user_stats.includes(stat)

const amountRow = (stat: DisplayableUserStats, amount: number | null | undefined, format: (amount: number) => string = formatNumber) =>
  shouldStatBeDisplayed(stat) && amount != null ? { label: userStatLabel(stat), text: format(amount) } : null

const dateRow = (stat: DisplayableUserStats, date: string | null | undefined) =>
  shouldStatBeDisplayed(stat) && date != null ? { label: userStatLabel(stat), text: timeAgo(date), tooltip: formatDate(date) } : null

const ratioRow = () => {
  const { uploaded, downloaded } = props.user
  if (!shouldStatBeDisplayed(DisplayableUserStats.Ratio) || uploaded == null || downloaded == null) {
    return null
  }
  return { label: userStatLabel(DisplayableUserStats.Ratio), text: downloaded > 0 ? (uploaded / downloaded).toFixed(2) : '∞' }
}

// a list is only reachable when the user did not hide it with their paranoia settings, unless it
// is their own profile or the requesting user is allowed to see it anyway
const canSeeList = (list: HideableUserList) =>
  userStore.id === props.user.id ||
  userStore.permissions.includes('see_paranoia_hidden_user_info') ||
  !('paranoia_hidden_lists' in props.user) ||
  !props.user.paranoia_hidden_lists.includes(list)

// a statistic whose amount links to the list of the items it counts
const listRow = (stat: DisplayableUserStats, amount: number | null | undefined, list: HideableUserList, link: string): UserStatisticRow | null => {
  const row = amountRow(stat, amount)
  if (row === null || !canSeeList(list)) {
    return row
  }
  return { ...row, link }
}

const displayedRows = (rows: (UserStatisticRow | null)[]) => rows.filter((row) => row !== null)

const hitAndRunsRow = (): UserStatisticRow | null =>
  props.hitAndRuns == null
    ? null
    : { label: t('hit_and_run.hit_and_run', 2), text: formatNumber(props.hitAndRuns), link: `/torrents?torrent_hit_and_run_by_id=${props.user.id}` }

const statistics = computed(() => {
  const user = props.user
  return displayedRows([
    dateRow(DisplayableUserStats.JoinedAt, user.created_at),
    dateRow(DisplayableUserStats.LastSeen, user.last_seen),
    { label: t('user.class'), text: user.class_name },
    amountRow(DisplayableUserStats.BonusPoints, user.bonus_points, (amount) => formatBp(amount, publicArcadiaSettings.bonus_points_decimal_places)),
    amountRow(DisplayableUserStats.Uploaded, user.uploaded, bytesToReadable),
    amountRow(DisplayableUserStats.RealUploaded, user.real_uploaded, bytesToReadable),
    amountRow(DisplayableUserStats.Downloaded, user.downloaded, bytesToReadable),
    amountRow(DisplayableUserStats.RealDownloaded, user.real_downloaded, bytesToReadable),
    ratioRow(),
    amountRow(DisplayableUserStats.Seeding, user.seeding),
    amountRow(DisplayableUserStats.Leeching, user.leeching),
    amountRow(DisplayableUserStats.Snatched, user.snatched),
    hitAndRunsRow(),
    amountRow(DisplayableUserStats.SeedingSize, user.seeding_size, bytesToReadable),
    amountRow(DisplayableUserStats.AverageSeedingTime, user.average_seeding_time, secondsToReadable),
    // those statistics only exist on the profile of the logged in user
    amountRow(DisplayableUserStats.FreeleechTokens, 'freeleech_tokens' in user ? user.freeleech_tokens : null),
    amountRow(DisplayableUserStats.CurrentStreak, 'current_streak' in user ? user.current_streak : null),
    amountRow(DisplayableUserStats.HighestStreak, 'highest_streak' in user ? user.highest_streak : null),
  ])
})

const communityStatistics = computed(() => {
  const user = props.user
  return displayedRows([
    amountRow(DisplayableUserStats.TitleGroups, user.title_groups),
    amountRow(DisplayableUserStats.EditionGroups, user.edition_groups),
    amountRow(DisplayableUserStats.Torrents, user.torrents),
    amountRow(DisplayableUserStats.ForumThreads, user.forum_threads),
    listRow(DisplayableUserStats.ForumPosts, user.forum_posts, HideableUserList.ForumPosts, `/forum/posts?created_by_id=${user.id}`),
    amountRow(DisplayableUserStats.CollagesStarted, user.collages_started),
    listRow(
      DisplayableUserStats.TitleGroupComments,
      user.title_group_comments,
      HideableUserList.TitleGroupComments,
      `/title-group-comments?created_by_id=${user.id}`,
    ),
    listRow(DisplayableUserStats.TitleGroupRatings, user.title_group_ratings, HideableUserList.TitleGroupRatings, `/user/${user.id}/title-group-ratings`),
    listRow(DisplayableUserStats.RequestComments, user.request_comments, HideableUserList.RequestComments, `/request-comments?created_by_id=${user.id}`),
    amountRow(DisplayableUserStats.RequestsVoted, user.requests_voted),
    amountRow(DisplayableUserStats.RequestsFilled, user.requests_filled),
    amountRow(DisplayableUserStats.ArtistComments, user.artist_comments),
    amountRow(DisplayableUserStats.Invited, user.invited),
    amountRow(DisplayableUserStats.Invitations, user.invitations),
  ])
})
</script>

<style scoped>
.avatar {
  width: 100%;
  aspect-ratio: 1;
}
.list-icon {
  font-size: 0.8em;
  cursor: pointer;
}
</style>
