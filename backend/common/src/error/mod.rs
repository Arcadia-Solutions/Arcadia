#[derive(Debug, thiserror::Error, strum::AsRefStr)]
pub enum Error {
    #[error("database error: {0}")]
    GenericDatabaseError(#[from] sqlx::Error),

    #[error("{0}")]
    InvalidPassword(String),

    #[error("passwords do not match")]
    PasswordsDoNotMatch,

    #[error("donation amount must be positive")]
    DonationAmountMustBePositive,

    #[error("{0}")]
    InvalidArcadiaSettings(String),

    #[error("{0}")]
    BonusPointsSnatchCostOutOfRange(String),

    #[error("{0}")]
    InvalidTorrentSearchQuery(String),

    #[error("{0}")]
    InvalidTopQuery(String),

    #[error("invalid bonus points formula: {0}")]
    InvalidBonusPointsFormula(String),

    #[error("{0}")]
    PromotionNotAvailable(String),

    #[error("{0}")]
    InvalidTagExpression(String),

    #[error("tag '{0}' was deleted: {1}")]
    TitleGroupTagDeleted(String, String),

    #[error("the name or one of the synonyms of this tag is already used by the tag '{0}'")]
    TitleGroupTagConflict(String),

    #[error("a tag cannot be merged into itself")]
    TitleGroupTagCannotBeMergedIntoItself,

    #[error("account banned")]
    AccountBanned,

    #[error(
        "confirm your email to log in, a new link is sent if the last one is more than an hour old"
    )]
    EmailNotConfirmed,

    #[error("could not create user application")]
    CouldNotCreateUserApplication(#[source] sqlx::Error),

    #[error("could not get user applications")]
    CouldNotGetUserApplications(#[source] sqlx::Error),

    #[error("user application not found")]
    UserApplicationNotFound,

    #[error("the application must not be empty")]
    UserApplicationEmpty,

    #[error("could not update user application")]
    CouldNotUpdateUserApplication(#[source] sqlx::Error),

    #[error("could not create artist")]
    CouldNotCreateArtist(#[source] sqlx::Error),

    #[error("could not update artist")]
    CouldNotUpdateArtist(#[source] sqlx::Error),

    #[error("could not delete artist")]
    CouldNotDeleteArtist(#[source] sqlx::Error),

    #[error("could not find artist")]
    CouldNotFindArtist(#[source] sqlx::Error),

    #[error("could not create artist affiliation")]
    CouldNotCreateArtistAffiliation(#[source] sqlx::Error),

    #[error("artist is already affiliated to this title group")]
    DuplicateArtistAffiliation,

    #[error("could not search for artists")]
    CouldNotSearchForArtists(#[source] sqlx::Error),

    #[error("could not search for users")]
    CouldNotSearchForUsers(#[source] sqlx::Error),

    #[error("could not create user")]
    CouldNotCreateUser(#[source] sqlx::Error),

    #[error("username already exists")]
    UsernameAlreadyExists,

    #[error("could not deserialize forum posts: {0}")]
    CouldNotDeserializeForumPosts(String),

    #[error("could not create edition group: '{0}'")]
    CouldNotCreateEditionGroup(#[source] sqlx::Error),

    #[error("edition group not found")]
    EditionGroupNotFound,

    #[error("error while updating edition_group: '{0}'")]
    ErrorWhileUpdatingEditionGroup(String),

    #[error("edition group has undeleted torrents and cannot be deleted")]
    EditionGroupHasUndeletedTorrents,

    #[error("you can only delete your own edition groups within 24 hours of creation")]
    EditionGroupDeletionWindowExpired,

    #[error("could not create invitation")]
    CouldNotCreateInvitation(#[source] sqlx::Error),

    #[error("could not create master group")]
    CouldNotCreateMasterGroup(#[source] sqlx::Error),

    #[error("master group not found")]
    MasterGroupNotFound,

    #[error("only software can be in a master group")]
    MasterGroupOnlyForSoftware,

    #[error(
        "the title groups are already in different master groups, remove one from its master group first"
    )]
    TitleGroupsInDifferentMasterGroups,

    #[error("could not create notification")]
    CouldNotCreateNotification(#[source] sqlx::Error),

    #[error("could not get unread notifications")]
    CouldNotGetUnreadNotifications(#[source] sqlx::Error),

    #[error("could not mark notification as read")]
    CouldNotMarkNotificationAsRead(#[source] sqlx::Error),

    #[error("could not create subscription")]
    CouldNotCreateSubscription(#[source] sqlx::Error),

    #[error("could not create title group subscription")]
    CouldNotCreateTitleGroupComment(#[source] sqlx::Error),

    #[error("could not create title group: '{0}'")]
    CouldNotCreateTitleGroup(#[source] sqlx::Error),

    #[error("could not create title group tag")]
    CouldNotCreateTitleGroupTag(#[source] sqlx::Error),

    #[error("title group tag not found")]
    TitleGroupTagNotFound,

    #[error("could not update title group tag")]
    CouldNotUpdateTitleGroupTag(#[source] sqlx::Error),

    #[error("could not delete title group tag")]
    CouldNotDeleteTitleGroupTag(#[source] sqlx::Error),

    #[error("could not create torrent: '{0}'")]
    CouldNotCreateTorrent(#[source] sqlx::Error),

    #[error("this torrent was already uploaded, it may have been deleted since")]
    TorrentAlreadyExists,

    #[error("content released after {0} is not allowed")]
    ContentReleasedAfterCutoff(String),

    #[error("could not create torrent request")]
    CouldNotCreateTorrentRequest(#[source] sqlx::Error),

    #[error("could not search for torrent requests")]
    CouldNotSearchForTorrentRequests(#[source] sqlx::Error),

    #[error("could not find the torrent request")]
    CouldNotFindTheTorrentRequest(#[source] sqlx::Error),

    #[error("this torrent doesn't match the criteria of the request")]
    TorrentNotMatchingRequest,

    #[error("this torrent request is already filled")]
    TorrentRequestAlreadyFilled,

    #[error("this torrent request is not filled")]
    TorrentRequestNotFilled,

    #[error("the reason of a torrent request unfill cannot be empty")]
    TorrentRequestUnfillReasonEmpty,

    #[error(
        "during the first hour after upload, only the torrent uploader can fill requests with this torrent"
    )]
    TorrentRequestFillUploaderOnlyWithinFirstHour,

    #[error("could not create torrent request vote")]
    CouldNotCreateTorrentRequestVote(#[source] sqlx::Error),

    #[error("could not create torrent request comment")]
    CouldNotCreateTorrentRequestComment(#[source] sqlx::Error),

    #[error("could not create torrent report")]
    CouldNotCreateTorrentReport(#[source] sqlx::Error),

    #[error("could not delete torrent report")]
    CouldNotDeleteTorrentReport(#[source] sqlx::Error),

    #[error("could not get torrent report")]
    CouldNotGetTorrentReport(#[source] sqlx::Error),

    #[error("could not create series")]
    CouldNotCreateSeries(#[source] sqlx::Error),

    #[error("could not update series")]
    CouldNotUpdateSeries(#[source] sqlx::Error),

    #[error("could not delete series")]
    CouldNotDeleteSeries(#[source] sqlx::Error),

    #[error("could not create api key")]
    CouldNotCreateAPIKey(#[source] sqlx::Error),

    #[error("api key not found")]
    APIKeyNotFound,

    #[error("you cannot have more than {0} api keys")]
    TooManyAPIKeys(i64),

    #[error("this api key is not allowed to reach this endpoint")]
    APIKeyScopeNotAllowed,

    #[error("series with id '{0}' not found")]
    SeriesWithIdNotFound(i64),

    #[error("invalid invitation key")]
    InvitationKeyInvalid,

    #[error("email configuration error: {0}")]
    EmailConfigurationError(String),

    #[error("failed to send email: {0}")]
    EmailSendError(String),

    #[error("IRC configuration error: {0}")]
    IrcConfigurationError(String),

    #[error("failed to provision IRC account: {0}")]
    IrcAccountProvisioningError(String),

    #[error("IRC integration is not enabled")]
    IrcNotEnabled,

    #[error("IRC account already exists")]
    IrcAccountAlreadyExists,

    #[error("IRC account not found")]
    IrcAccountNotFound,

    #[error("invitation key required")]
    InvitationKeyRequired,

    #[error("invitation key already used")]
    InvitationKeyAlreadyUsed,

    #[error("no invitations available")]
    NoInvitationsAvailable,

    #[error("user '{0}' not found")]
    UserNotFound(String),

    #[error("user with id '{0}' not found")]
    UserWithIdNotFound(i32),

    #[error("wrong username or password")]
    WrongUsernameOrPassword,

    #[error("two factor authentication code required")]
    TwoFactorAuthenticationCodeRequired,

    #[error("invalid two factor authentication code")]
    InvalidTwoFactorAuthenticationCode,

    #[error("two factor authentication is already enabled")]
    TwoFactorAuthenticationAlreadyEnabled,

    #[error("two factor authentication is not enabled")]
    TwoFactorAuthenticationNotEnabled,

    #[error(
        "your own two factor authentication can only be disabled with your password and a code"
    )]
    CannotDisableOwnTwoFactorAuthenticationAsStaff,

    #[error("invalid API key or banned")]
    InvalidAPIKeyOrBanned,

    #[error("invalid or expired refresh token")]
    InvalidOrExpiredRefreshToken,

    #[error("invalid or expired password reset token")]
    InvalidOrExpiredPasswordResetToken,

    #[error("invalid or expired email confirmation link")]
    InvalidOrExpiredEmailConfirmationToken,

    #[error(
        "your email is already confirmed, or a confirmation link was sent less than an hour ago"
    )]
    EmailConfirmationLinkNotAvailable,

    #[error(
        "your email can't be changed yet, a confirmation link was sent less than an hour ago. \
        Saving your profile with your current email cancels any pending change"
    )]
    EmailChangeNotAvailable,

    #[error("this email is already used by another account")]
    EmailAlreadyUsed,

    #[error("JWT error")]
    JwtError(#[source] jsonwebtoken::errors::Error),

    #[error("unsupported notification reason")]
    UnsupportedNotification,

    #[error("unsupported subscription type '{0}'")]
    UnsupportedSubscription(String),

    #[error("not enough bonus points to place this bounty")]
    InsufficientBonusPointsForBounty,

    #[error("not enough upload to place this bounty")]
    InsufficientUploadForBounty,

    #[error("vote bounty must be positive in at least one enabled currency")]
    VoteBountyRequired,

    #[error("vote bounty can not be negative")]
    VoteBountyNegative,

    #[error("torrent file invalid")]
    TorrentFileInvalid,

    #[error("invalid language: {0}")]
    InvalidLanguage(String),

    #[error("invalid feature: {0}")]
    InvalidFeature(String),
    #[error("the rip log is not from a supported ripper (EAC, XLD or whipper)")]
    RipLogUnsupported,

    #[error("the minimum log score must be between 0 and 100")]
    MinimumLogScoreOutOfRange,

    #[error("torrent is too large, the maximum size is {0} bytes")]
    TorrentTooLarge(u64),

    #[error("the {0} is too long, the maximum length is {1} bytes")]
    TorrentTextTooLong(&'static str, usize),

    #[error("dottorrent file not found")]
    DottorrentFileNotFound,

    #[error("torrent not found")]
    TorrentNotFound,

    #[error("torrent request not found")]
    TorrentRequestNotFound,

    #[error("error while updating torrent_request: '{0}'")]
    ErrorWhileUpdatingTorrentRequest(String),

    #[error("error while deleting torrent request: '{0}'")]
    ErrorWhileDeletingTorrentRequest(String),

    #[error("this torrent request has votes from other users and cannot be deleted")]
    TorrentRequestHasVotesFromOtherUsers,

    #[error(
        "the title group of a torrent request cannot change once it is filled or has votes from other users"
    )]
    TorrentRequestTitleGroupLocked,

    #[error("title group not found")]
    TitleGroupNotFound,

    #[error("title group has undeleted torrents and cannot be deleted")]
    TitleGroupHasUndeletedTorrents,

    #[error("title group has unfilled torrent requests and cannot be deleted")]
    TitleGroupHasUnfilledTorrentRequests,

    #[error("cannot merge a title group into itself")]
    CannotMergeTitleGroupIntoItself,

    #[error("cannot merge title groups with different content types")]
    CannotMergeTitleGroupsWithDifferentContentTypes,

    #[error("error while updating title_group: '{0}'")]
    ErrorWhileUpdatingTitleGroup(String),

    #[error("could not find title group comment")]
    CouldNotFindTitleGroupComment(#[source] sqlx::Error),

    #[error("the rating must be between 0 and 100")]
    TitleGroupRatingOutOfRange,

    #[error("the minimum rating must not be greater than the maximum rating")]
    TitleGroupRatingRangeInverted,

    #[error("title group rating not found")]
    TitleGroupRatingNotFound,

    #[error("you already rated this title group")]
    TitleGroupRatingAlreadyExists,

    #[error("you must snatch or seed a torrent of this title group before rating it")]
    TitleGroupRatingRequiresSnatchOrSeeding,

    #[error("error while updating title_group_comment: '{0}'")]
    ErrorWhileUpdatingTitleGroupComment(String),

    #[error("could not delete title group comment")]
    CouldNotDeleteTitleGroupComment(#[source] sqlx::Error),

    #[error("could not search title group comments")]
    CouldNotSearchTitleGroupComments(#[source] sqlx::Error),

    #[error("could not find torrent request comment")]
    CouldNotFindTorrentRequestComment(#[source] sqlx::Error),

    #[error("could not delete torrent request comment")]
    CouldNotDeleteTorrentRequestComment(#[source] sqlx::Error),

    #[error("could not search torrent request comments")]
    CouldNotSearchTorrentRequestComments(#[source] sqlx::Error),

    #[error("edition groups are not in the same title group")]
    EditionGroupsNotInSameTitleGroup,

    #[error("error while updating torrent: '{0}'")]
    ErrorWhileUpdatingTorrent(String),

    #[error("could not save torrent file in path: '{0}'\n'{1}'")]
    CouldNotSaveTorrentFile(String, String),

    #[error("error while searching for torrents: '{0}'")]
    ErrorSearchingForTorrents(String),

    #[error("error while searching for title group: '{0}'")]
    ErrorSearchingForTitleGroup(String),

    #[error("error while deleting torrent: '{0}'")]
    ErrorDeletingTorrent(String),

    #[error("unexpected third party response")]
    UnexpectedThirdPartyResponse(#[from] reqwest::Error),

    #[error("not enough bonus points available")]
    NotEnoughBonusPointsAvailable,

    #[error("not enough freeleech tokens available")]
    NotEnoughFreeleechTokensAvailable,

    #[error("gift amounts can not be negative")]
    GiftAmountNegative,

    #[error("a gift must contain bonus points or freeleech tokens")]
    GiftAmountRequired,

    #[error("could not create gift")]
    CouldNotCreateGift(#[source] sqlx::Error),

    #[error("could not create forum post")]
    CouldNotCreateForumPost(#[source] sqlx::Error),

    #[error("could not update forum post")]
    CouldNotUpdateForumPost(#[source] sqlx::Error),

    #[error("could not update forum thread")]
    CouldNotUpdateForumThread(#[source] sqlx::Error),

    #[error("forum thread locked")]
    ForumThreadLocked,

    #[error("staff PM is resolved")]
    StaffPmResolved,

    #[error("forum thread name cannot be empty")]
    ForumThreadNameEmpty,

    #[error("forum post empty")]
    ForumPostEmpty,

    #[error("forum poll question cannot be empty")]
    ForumPollQuestionEmpty,

    #[error("forum poll must have at least one option")]
    ForumPollOptionsInsufficient,

    #[error("forum thread already has a poll")]
    ForumThreadAlreadyHasPoll,

    #[error("forum poll option not found")]
    ForumPollOptionNotFound,

    #[error("user has already voted on this poll")]
    ForumPollAlreadyVoted,

    #[error("could not create forum poll")]
    CouldNotCreateForumPoll(#[source] sqlx::Error),

    #[error("could not create forum poll vote")]
    CouldNotCreateForumPollVote(#[source] sqlx::Error),

    #[error("could not find forum poll")]
    CouldNotFindForumPoll(#[source] sqlx::Error),

    #[error("could not find forum post")]
    CouldNotFindForumPost(#[source] sqlx::Error),

    #[error("could not create forum thread")]
    CouldNotCreateForumThread(#[source] sqlx::Error),

    #[error("could not find forum sub-category")]
    CouldNotFindForumSubCategory(#[source] sqlx::Error),

    #[error("could not find forum thread")]
    CouldNotFindForumThread(#[source] sqlx::Error),

    #[error("could not find first posts in threads of forum sub category")]
    CouldNotFindForumThreadsFirstPost(#[source] sqlx::Error),

    #[error("could not search forum threads")]
    CouldNotSearchForumThreads(#[source] sqlx::Error),

    #[error("could not search forum posts")]
    CouldNotSearchForumPosts(#[source] sqlx::Error),

    #[error("could not create forum category")]
    CouldNotCreateForumCategory(#[source] sqlx::Error),

    #[error("could not pin/unpin forum thread")]
    CouldNotPinForumThread(#[source] sqlx::Error),

    #[error("could not update forum category")]
    CouldNotUpdateForumCategory(#[source] sqlx::Error),

    #[error("forum category not found")]
    ForumCategoryNotFound,

    #[error("forum category name cannot be empty")]
    ForumCategoryNameEmpty,

    #[error("could not create forum sub-category")]
    CouldNotCreateForumSubCategory(#[source] sqlx::Error),

    #[error("could not update forum sub-category")]
    CouldNotUpdateForumSubCategory(#[source] sqlx::Error),

    #[error("forum sub-category not found")]
    ForumSubCategoryNotFound,

    #[error("forum sub-category name cannot be empty")]
    ForumSubCategoryNameEmpty,

    #[error("could not delete forum category")]
    CouldNotDeleteForumCategory(#[source] sqlx::Error),

    #[error("forum category has sub-categories and cannot be deleted")]
    ForumCategoryHasSubCategories,

    #[error("could not delete forum sub-category")]
    CouldNotDeleteForumSubCategory(#[source] sqlx::Error),

    #[error("forum sub-category has threads and cannot be deleted")]
    ForumSubCategoryHasThreads,

    #[error("forum sub-category thread creation is restricted")]
    ForumSubCategoryNewThreadsRestricted,

    #[error("this change would hide the forum item from you")]
    ForumItemWouldBeHiddenFromEditor,

    #[error("could not reorder forum category")]
    CouldNotReorderForumCategory(#[source] sqlx::Error),

    #[error("could not reorder forum sub-category")]
    CouldNotReorderForumSubCategory(#[source] sqlx::Error),

    #[error("could not delete forum thread")]
    CouldNotDeleteForumThread(#[source] sqlx::Error),

    #[error("could not delete forum post")]
    CouldNotDeleteForumPost(#[source] sqlx::Error),

    #[error("could not upsert forum thread read")]
    CouldNotUpsertForumThreadRead(#[source] sqlx::Error),

    #[error("insufficient permissions: missing {0}")]
    InsufficientPermissions(String),

    #[error("this action is disabled in demo mode")]
    DisabledInDemoMode,

    #[error("you can only delete your own torrents within 24 hours of uploading")]
    TorrentDeletionWindowExpired,

    #[error("reseed request not allowed: {0}")]
    ReseedNotEligible(String),

    #[error("you have already sent a reseed request for this torrent")]
    ReseedAlreadyRequested,

    #[error("you can only move your own torrents within 24 hours of uploading")]
    TorrentMoveWindowExpired,

    #[error("could not warn user: '{0}'")]
    CouldNotWarnUser(String),

    #[error("invalid user id or torrent id")]
    InvalidUserIdOrTorrentId,

    #[error("could not create wiki article")]
    CouldNotCreateWikiArticle(#[source] sqlx::Error),

    #[error("could not find wiki article")]
    CouldNotFindWikiArticle(#[source] sqlx::Error),

    #[error("a wiki article cannot be linked to itself")]
    WikiArticleCannotBeLinkedToItself,

    #[error("could not link similar wiki articles")]
    CouldNotLinkSimilarWikiArticles(#[source] sqlx::Error),

    #[error("could not unlink similar wiki articles")]
    CouldNotUnlinkSimilarWikiArticles(#[source] sqlx::Error),

    #[error("a title group cannot be linked to itself")]
    TitleGroupCannotBeLinkedToItself,

    #[error("could not link similar title groups")]
    CouldNotLinkSimilarTitleGroups(#[source] sqlx::Error),

    #[error("could not unlink similar title groups")]
    CouldNotUnlinkSimilarTitleGroups(#[source] sqlx::Error),

    #[error("could not create bookmark")]
    CouldNotCreateTitleGroupBookmark(#[source] sqlx::Error),

    #[error("could not find bookmark")]
    CouldNotFindTitleGroupBookmark(#[source] sqlx::Error),

    #[error("error while updating bookmark: '{0}'")]
    ErrorWhileUpdatingTitleGroupBookmark(String),

    #[error("could not create conversation")]
    CouldNotCreateConversation(#[source] sqlx::Error),

    #[error("could not create message")]
    CouldNotCreateConversationMessage(#[source] sqlx::Error),

    #[error("could not find conversation")]
    CouldNotFindConversation(#[source] sqlx::Error),

    #[error("could not find conversations")]
    CouldNotFindConversations(#[source] sqlx::Error),

    #[error("could not search conversations")]
    CouldNotSearchConversations(#[source] sqlx::Error),

    #[error("conversation is locked")]
    ConversationLocked,

    #[error("conversation deleted by the other user")]
    ConversationDeletedByOtherUser,

    #[error("could not create collage")]
    CouldNotCreateCollage(#[source] sqlx::Error),

    #[error("could not create collage entry: {0}")]
    CouldNotCreateCollageEntry(String),

    #[error("could not fetch collage")]
    CouldNotFetchCollage(#[source] sqlx::Error),

    #[error("could not update collage")]
    CouldNotUpdateCollage(#[source] sqlx::Error),

    #[error("could not delete collage")]
    CouldNotDeleteCollage(#[source] sqlx::Error),

    #[error("collage has entries and cannot be deleted")]
    CollageHasEntries,

    #[error("could not delete collage entry")]
    CouldNotDeleteCollageEntry(#[source] sqlx::Error),

    #[error("could not create css sheet")]
    CouldNotCreateCssSheet(#[source] sqlx::Error),

    #[error("css sheet not found")]
    CssSheetNotFound(#[source] sqlx::Error),

    #[error("could not update default css sheet")]
    CouldNotUpdateDefaultCssSheet(#[source] sqlx::Error),

    #[error("could not find css sheets")]
    CouldNotFindCssSheets(#[source] sqlx::Error),

    #[error("could not find arcadia settings")]
    CouldNotFindArcadiaSettings(#[source] sqlx::Error),

    #[error("could not update arcadia settings")]
    CouldNotUpdateArcadiaSettings(#[source] sqlx::Error),

    #[error("error getting musicbrainz data")]
    ErrorGettingMusicbrainzData(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("invalid email address")]
    InvalidEmailAddress,

    #[error("invalid username")]
    InvalidUsername,

    #[error("invalid musicbrainz url")]
    InvalidMusicbrainzUrl,

    #[error("invalid comic vine url")]
    InvalidComicVineUrl,

    #[error("invalid isbn")]
    InvalidIsbn,

    #[error("no {0} data found for this url")]
    ExternalResourceNotFound(&'static str),

    #[error("no book found for this isbn")]
    IsbnNotFound,

    #[error("the format of a book is required")]
    BookFormatRequired,

    #[error("comic vine data fetching not available")]
    ComicVineDataFetchingNotAvailable,

    #[error("tmdb data fetching not available")]
    TMDBDataFetchingNotAvailable,

    #[error("error fetching tmdb data")]
    TMDBDataFetchingError,

    #[error("invalid tmdb url")]
    InvalidTMDBUrl,

    #[error("a title is a season and not a whole show, paste the url of a season instead")]
    TMDBSeasonUrlRequired,

    #[error("external source '{0}' not found")]
    ExternalSourceNotFound(String),

    #[error("error getting data from the external source '{0}'")]
    ExternalSourcePluginError(String),

    /// The message an external source plugin answered with, written for the uploader and shown to
    /// them as is.
    #[error("{0}")]
    ExternalSourcePluginMessage(String),

    #[error("serde error")]
    SerdeError(#[from] serde_json::Error),

    #[error("user class '{0}' not found")]
    UserClassNotFound(String),

    #[error("user class already exists")]
    UserClassAlreadyExists,

    #[error("a user class cannot be promoted from itself, directly or through other classes")]
    UserClassPromotedFromItself,

    #[error("user class is locked and cannot be modified")]
    UserClassLocked,

    #[error("invalid user class name")]
    InvalidUserClassName,

    #[error("a user class cannot be replaced by itself")]
    UserClassCannotBeReplacedByItself,

    #[error("the user class given on signup cannot be deleted")]
    UserClassGivenOnSignup,

    #[error("could not create user class")]
    CouldNotCreateUserClass(#[source] sqlx::Error),

    #[error("could not update user class")]
    CouldNotUpdateUserClass(#[source] sqlx::Error),

    #[error("could not delete user class")]
    CouldNotDeleteUserClass(#[source] sqlx::Error),

    #[error("could not fetch donations")]
    CouldNotFetchDonations(#[source] sqlx::Error),

    #[error("could not fetch donation")]
    CouldNotFetchDonation(#[source] sqlx::Error),

    #[error("could not create donation")]
    CouldNotCreateDonation(#[source] sqlx::Error),

    #[error("could not update donation")]
    CouldNotUpdateDonation(#[source] sqlx::Error),

    #[error("could not delete donation")]
    CouldNotDeleteDonation(#[source] sqlx::Error),

    #[error("could not create user edit change log")]
    CouldNotCreateUserEditChangeLog(#[source] sqlx::Error),

    #[error("could not delete user edit change log")]
    CouldNotDeleteUserEditChangeLog(#[source] sqlx::Error),

    #[error("could not delete all user edit change logs")]
    CouldNotDeleteAllUserEditChangeLogs(#[source] sqlx::Error),

    #[error("image host not approved: {url}. Approved hosts: {}", approved_hosts.join(", "))]
    ImageHostNotApproved {
        url: String,
        approved_hosts: Vec<String>,
    },

    #[error("image url not pointing to a public address: {0}")]
    NonPublicImageUrl(String),

    #[error("image host not configured")]
    ImageHostNotConfigured,

    #[error("the {0} is required")]
    RequiredFieldMissing(&'static str),

    #[error("the description must have at least {0} characters")]
    TitleGroupDescriptionTooShort(usize),

    #[error("invalid trailer url: {0}, only http(s) links are allowed")]
    InvalidTrailerUrl(String),

    #[error("invalid external link: '{0}'")]
    InvalidExternalLink(String),

    #[error("image host upload failed: {0}")]
    ImageHostUploadFailed(String),

    #[error("invalid shop purchase amount")]
    InvalidShopPurchaseAmount,

    #[error("shop item not available")]
    ShopItemNotAvailable,

    #[error("uploads are temporarily disabled")]
    UploadsDisabled,

    #[error("this content type is not enabled on this site")]
    ContentTypeNotEnabled,

    #[error("could not create user badge category")]
    CouldNotCreateUserBadgeCategory(#[source] sqlx::Error),

    #[error("could not update user badge category")]
    CouldNotUpdateUserBadgeCategory(#[source] sqlx::Error),

    #[error("could not delete user badge category")]
    CouldNotDeleteUserBadgeCategory(#[source] sqlx::Error),

    #[error("could not find user badge categories")]
    CouldNotFindUserBadgeCategories(#[source] sqlx::Error),

    #[error("user badge category not found")]
    UserBadgeCategoryNotFound,

    #[error("user badge category name cannot be empty")]
    UserBadgeCategoryNameEmpty,

    #[error("user badge category has badges and cannot be deleted")]
    UserBadgeCategoryHasBadges,

    #[error("could not create user badge")]
    CouldNotCreateUserBadge(#[source] sqlx::Error),

    #[error("could not update user badge")]
    CouldNotUpdateUserBadge(#[source] sqlx::Error),

    #[error("could not delete user badge")]
    CouldNotDeleteUserBadge(#[source] sqlx::Error),

    #[error("could not find user badges")]
    CouldNotFindUserBadges(#[source] sqlx::Error),

    #[error("user badge not found")]
    UserBadgeNotFound,

    #[error("user badge name cannot be empty")]
    UserBadgeNameEmpty,

    #[error("a user badge cannot appear more than once in a reorder")]
    DuplicateUserBadgeInReorder,

    #[error("user badge criteria mismatch with badge type")]
    UserBadgeCriteriaMismatch,

    #[error("could not award user badge")]
    CouldNotAwardUserBadge(#[source] sqlx::Error),

    #[error("could not revoke user badge")]
    CouldNotRevokeUserBadge(#[source] sqlx::Error),

    #[error("user already has this badge")]
    UserAlreadyHasBadge,

    #[error("user earned badge not found")]
    UserEarnedBadgeNotFound,

    #[error("could not find user staff notes")]
    CouldNotFindUserStaffNotes(#[source] sqlx::Error),

    #[error("could not create user staff note")]
    CouldNotCreateUserStaffNote(#[source] sqlx::Error),

    #[error("could not edit user staff note")]
    CouldNotEditUserStaffNote(#[source] sqlx::Error),

    #[error("could not delete user staff note")]
    CouldNotDeleteUserStaffNote(#[source] sqlx::Error),

    #[error("user staff note not found")]
    UserStaffNoteNotFound,

    #[error("no ip check provider could check the ip address")]
    IpCheckFailed,

    #[error("could not find the ip address of the client")]
    ClientIpNotFound,

    #[error("only public ip addresses can be checked")]
    IpNotPublic,

    #[error("no provider collects the rating of '{0}'")]
    NoPublicRatingProvider(String),

    #[error("could not create site highlight")]
    CouldNotCreateSiteHighlight(#[source] sqlx::Error),

    #[error("could not edit site highlight")]
    CouldNotEditSiteHighlight(#[source] sqlx::Error),

    #[error("could not delete site highlight")]
    CouldNotDeleteSiteHighlight(#[source] sqlx::Error),

    #[error("could not get site highlights")]
    CouldNotGetSiteHighlights(#[source] sqlx::Error),

    #[error("could not get related threads")]
    CouldNotGetRelatedThreads(#[source] sqlx::Error),

    #[error("could not delete related thread")]
    CouldNotDeleteRelatedThread(#[source] sqlx::Error),

    #[error("could not create related thread")]
    CouldNotCreateRelatedThread(#[source] sqlx::Error),

    #[error("site highlight not found")]
    SiteHighlightNotFound,

    #[error("related forum thread not found")]
    RelatedForumThreadNotFound,

    #[error("position already taken by another site highlight")]
    SiteHighlightPositionTaken,

    #[error("{0}")]
    InvalidSiteHighlight(String),

    #[error("{0}")]
    InvalidAdventCalendar(String),

    #[error("advent calendar not found")]
    AdventCalendarNotFound,

    #[error("advent calendar door not found")]
    AdventCalendarDoorNotFound,

    #[error("another advent calendar is already published")]
    AdventCalendarAlreadyPublished,

    #[error("this door cannot be opened right now")]
    AdventCalendarDoorNotOpenable,

    #[error("wrong passphrase")]
    WrongAdventCalendarDoorPassphrase,

    #[error("this door was already opened")]
    AdventCalendarDoorAlreadyOpened,

    #[error("the emoji image is larger than 32 KiB")]
    EmojiImageTooLarge,
    #[error("the emoji image must be a png, a webp, a gif or an svg")]
    InvalidEmojiImageMimeType,
    #[error("an emoji must have either a unicode character or an image, and not both")]
    EmojiMustHaveExactlyOneRepresentation,
    #[error("emoji not found")]
    EmojiNotFound,
    #[error("the emoji or the forum post does not exist")]
    EmojiOrForumPostNotFound,
    #[error("an emoji with this name already exists")]
    EmojiNameAlreadyExists,
    #[error("the emoji name must not be blank")]
    InvalidEmojiName,
    #[error("could not reorder emojis")]
    CouldNotReorderEmojis(#[source] sqlx::Error),
    #[error("this emoji is disabled")]
    EmojiDisabled,
    #[error("could not get the uploaded torrents")]
    CouldNotGetUploadedTorrents(#[source] sqlx::Error),
    #[error("could not get the snatched torrents")]
    CouldNotGetSnatchedTorrents(#[source] sqlx::Error),

    #[error("page and page_size must be greater than 0")]
    InvalidPagination,

    #[error("too many requests, retry in {retry_after_seconds} seconds")]
    RateLimitExceeded { retry_after_seconds: u64 },
}

pub type Result<T> = std::result::Result<T, Error>;

impl actix_web::ResponseError for Error {
    #[inline]
    fn status_code(&self) -> actix_web::http::StatusCode {
        use actix_web::http::StatusCode;

        match self {
            // 400 Bad Request
            Error::UsernameAlreadyExists
            | Error::InvalidUsername
            | Error::InvalidShopPurchaseAmount
            | Error::InvitationKeyInvalid
            | Error::InvitationKeyRequired
            | Error::InvitationKeyAlreadyUsed
            | Error::WrongUsernameOrPassword
            | Error::InvalidTwoFactorAuthenticationCode
            | Error::TwoFactorAuthenticationAlreadyEnabled
            | Error::TwoFactorAuthenticationNotEnabled
            | Error::CannotDisableOwnTwoFactorAuthenticationAsStaff
            | Error::InvalidOrExpiredPasswordResetToken
            | Error::InvalidOrExpiredEmailConfirmationToken
            | Error::EmailConfirmationLinkNotAvailable
            | Error::EmailChangeNotAvailable
            | Error::TorrentFileInvalid
            | Error::InvalidLanguage(_)
            | Error::InvalidFeature(_)
            | Error::RipLogUnsupported
            | Error::MinimumLogScoreOutOfRange
            | Error::TorrentTooLarge(_)
            | Error::TorrentTextTooLong(..)
            | Error::InvalidUserIdOrTorrentId
            | Error::ForumThreadNameEmpty
            | Error::ForumPollQuestionEmpty
            | Error::ForumPollOptionsInsufficient
            | Error::ForumPostEmpty
            | Error::TorrentRequestUnfillReasonEmpty
            | Error::ForumCategoryNameEmpty
            | Error::ForumSubCategoryNameEmpty
            | Error::ForumCategoryHasSubCategories
            | Error::ForumSubCategoryHasThreads
            | Error::CollageHasEntries
            | Error::TitleGroupHasUndeletedTorrents
            | Error::TitleGroupHasUnfilledTorrentRequests
            | Error::EditionGroupHasUndeletedTorrents
            | Error::CannotMergeTitleGroupIntoItself
            | Error::CannotMergeTitleGroupsWithDifferentContentTypes
            | Error::ContentTypeNotEnabled
            | Error::InvalidUserClassName
            | Error::UserClassCannotBeReplacedByItself
            | Error::UserClassPromotedFromItself
            | Error::UserClassGivenOnSignup
            | Error::InvalidEmailAddress
            | Error::UserApplicationEmpty
            | Error::InvalidPagination
            | Error::ImageHostNotApproved { .. }
            | Error::ImageHostNotConfigured
            | Error::InvalidTrailerUrl(_)
            | Error::InvalidExternalLink(_)
            | Error::MasterGroupOnlyForSoftware
            | Error::RequiredFieldMissing(_)
            | Error::TitleGroupDescriptionTooShort(_)
            | Error::NonPublicImageUrl(_)
            | Error::ContentReleasedAfterCutoff(_)
            | Error::VoteBountyRequired
            | Error::VoteBountyNegative
            | Error::GiftAmountNegative
            | Error::GiftAmountRequired
            | Error::InvalidPassword(_)
            | Error::PasswordsDoNotMatch
            | Error::DonationAmountMustBePositive
            | Error::InvalidArcadiaSettings(_)
            | Error::BonusPointsSnatchCostOutOfRange(_)
            | Error::InvalidTorrentSearchQuery(_)
            | Error::InvalidTopQuery(_)
            | Error::InvalidBonusPointsFormula(_)
            | Error::PromotionNotAvailable(_)
            | Error::InvalidTagExpression(_)
            | Error::TitleGroupTagDeleted(..)
            | Error::TitleGroupTagCannotBeMergedIntoItself
            | Error::EditionGroupsNotInSameTitleGroup
            | Error::UserBadgeCategoryNameEmpty
            | Error::UserBadgeCategoryHasBadges
            | Error::UserBadgeNameEmpty
            | Error::DuplicateUserBadgeInReorder
            | Error::UserBadgeCriteriaMismatch
            | Error::WikiArticleCannotBeLinkedToItself
            | Error::TitleGroupCannotBeLinkedToItself
            | Error::InvalidSiteHighlight(_)
            | Error::InvalidAdventCalendar(_)
            | Error::TooManyAPIKeys(_)
            | Error::EmojiImageTooLarge
            | Error::InvalidEmojiImageMimeType
            | Error::EmojiMustHaveExactlyOneRepresentation
            | Error::EmojiNameAlreadyExists
            | Error::InvalidEmojiName
            | Error::EmojiDisabled
            | Error::TitleGroupRatingOutOfRange
            | Error::TitleGroupRatingRangeInverted
            | Error::IpNotPublic
            | Error::InvalidIsbn
            | Error::InvalidTMDBUrl
            | Error::TMDBSeasonUrlRequired
            | Error::InvalidMusicbrainzUrl
            | Error::InvalidComicVineUrl
            | Error::BookFormatRequired
            | Error::NoPublicRatingProvider(_) => StatusCode::BAD_REQUEST,

            // 401 Unauthorized
            Error::InvalidOrExpiredRefreshToken | Error::InvalidAPIKeyOrBanned => {
                StatusCode::UNAUTHORIZED
            }

            // 403 Forbidden
            Error::AccountBanned
            | Error::EmailNotConfirmed
            | Error::InsufficientPermissions(_)
            | Error::DisabledInDemoMode
            | Error::TorrentDeletionWindowExpired
            | Error::TorrentRequestHasVotesFromOtherUsers
            | Error::TorrentRequestTitleGroupLocked
            | Error::TorrentMoveWindowExpired
            | Error::EditionGroupDeletionWindowExpired
            | Error::ForumThreadLocked
            | Error::ForumSubCategoryNewThreadsRestricted
            | Error::ForumItemWouldBeHiddenFromEditor
            | Error::ConversationLocked
            | Error::ConversationDeletedByOtherUser
            | Error::StaffPmResolved
            | Error::UserClassLocked
            | Error::ShopItemNotAvailable
            | Error::UploadsDisabled
            | Error::AdventCalendarDoorNotOpenable
            | Error::WrongAdventCalendarDoorPassphrase
            | Error::TitleGroupRatingRequiresSnatchOrSeeding
            | Error::APIKeyScopeNotAllowed => StatusCode::FORBIDDEN,

            // 404 Not Found
            Error::IrcAccountNotFound
            | Error::APIKeyNotFound
            | Error::UserNotFound(_)
            | Error::UserWithIdNotFound(_)
            | Error::SeriesWithIdNotFound(_)
            | Error::DottorrentFileNotFound
            | Error::TorrentNotFound
            | Error::TorrentRequestNotFound
            | Error::CouldNotFindArtist(_)
            | Error::TitleGroupTagNotFound
            | Error::TitleGroupNotFound
            | Error::MasterGroupNotFound
            | Error::CouldNotFindTitleGroupBookmark(_)
            | Error::UserApplicationNotFound
            | Error::CouldNotFindTitleGroupComment(_)
            | Error::CouldNotFindTorrentRequestComment(_)
            | Error::CouldNotFindConversation(sqlx::Error::RowNotFound)
            | Error::CouldNotFindForumThread(_)
            | Error::CouldNotFindForumSubCategory(_)
            | Error::CouldNotFindForumPost(_)
            | Error::CouldNotFindForumPoll(_)
            | Error::ForumPollOptionNotFound
            | Error::CssSheetNotFound(_)
            | Error::ForumCategoryNotFound
            | Error::ForumSubCategoryNotFound
            | Error::UserClassNotFound(_)
            | Error::UserBadgeCategoryNotFound
            | Error::UserBadgeNotFound
            | Error::UserEarnedBadgeNotFound
            | Error::UserStaffNoteNotFound
            | Error::EditionGroupNotFound
            | Error::SiteHighlightNotFound
            | Error::AdventCalendarNotFound
            | Error::AdventCalendarDoorNotFound
            | Error::RelatedForumThreadNotFound
            | Error::ExternalSourceNotFound(_)
            | Error::IsbnNotFound
            | Error::ExternalResourceNotFound(_)
            | Error::EmojiNotFound
            | Error::TitleGroupRatingNotFound
            | Error::EmojiOrForumPostNotFound => StatusCode::NOT_FOUND,

            // 409 Conflict
            Error::IrcAccountAlreadyExists
            | Error::NoInvitationsAvailable
            | Error::NotEnoughBonusPointsAvailable
            | Error::NotEnoughFreeleechTokensAvailable
            | Error::TorrentRequestAlreadyFilled
            | Error::TorrentRequestNotFilled
            | Error::TorrentNotMatchingRequest
            | Error::TorrentRequestFillUploaderOnlyWithinFirstHour
            | Error::InsufficientBonusPointsForBounty
            | Error::InsufficientUploadForBounty
            | Error::UserClassAlreadyExists
            | Error::EmailAlreadyUsed
            | Error::TorrentAlreadyExists
            | Error::TitleGroupTagConflict(_)
            | Error::TitleGroupsInDifferentMasterGroups
            | Error::UserAlreadyHasBadge
            | Error::DuplicateArtistAffiliation
            | Error::ForumThreadAlreadyHasPoll
            | Error::ForumPollAlreadyVoted
            | Error::SiteHighlightPositionTaken
            | Error::AdventCalendarAlreadyPublished
            | Error::AdventCalendarDoorAlreadyOpened
            | Error::ReseedNotEligible(_)
            | Error::TitleGroupRatingAlreadyExists
            | Error::ReseedAlreadyRequested => StatusCode::CONFLICT,

            // 502 Bad Gateway
            Error::ExternalSourcePluginError(_) | Error::ExternalSourcePluginMessage(_) => {
                StatusCode::BAD_GATEWAY
            }

            // 503 Service Unavailable
            Error::IrcNotEnabled | Error::IpCheckFailed => StatusCode::SERVICE_UNAVAILABLE,

            // 428 Precondition Required, distinct from the 400 of a wrong code so the client
            // knows it must ask for the code
            Error::TwoFactorAuthenticationCodeRequired => StatusCode::PRECONDITION_REQUIRED,

            // 429 Too Many Requests
            Error::RateLimitExceeded { .. } => StatusCode::TOO_MANY_REQUESTS,

            // 500 Internal Server Error
            Error::GenericDatabaseError(_)
            | Error::CouldNotCreateUserApplication(_)
            | Error::CouldNotGetUserApplications(_)
            | Error::CouldNotUpdateUserApplication(_)
            | Error::CouldNotCreateArtist(_)
            | Error::CouldNotUpdateArtist(_)
            | Error::CouldNotDeleteArtist(_)
            | Error::CouldNotCreateArtistAffiliation(_)
            | Error::CouldNotSearchForArtists(_)
            | Error::CouldNotSearchForUsers(_)
            | Error::CouldNotCreateUser(_)
            | Error::CouldNotDeserializeForumPosts(_)
            | Error::CouldNotCreateEditionGroup(_)
            | Error::ErrorWhileUpdatingEditionGroup(_)
            | Error::CouldNotCreateInvitation(_)
            | Error::CouldNotCreateMasterGroup(_)
            | Error::CouldNotCreateNotification(_)
            | Error::CouldNotGetUnreadNotifications(_)
            | Error::CouldNotMarkNotificationAsRead(_)
            | Error::CouldNotCreateSubscription(_)
            | Error::CouldNotCreateTitleGroupComment(_)
            | Error::CouldNotCreateTitleGroup(_)
            | Error::CouldNotCreateTitleGroupTag(_)
            | Error::CouldNotUpdateTitleGroupTag(_)
            | Error::CouldNotDeleteTitleGroupTag(_)
            | Error::CouldNotCreateTorrent(_)
            | Error::CouldNotCreateTorrentRequest(_)
            | Error::CouldNotSearchForTorrentRequests(_)
            | Error::CouldNotFindTheTorrentRequest(_)
            | Error::CouldNotCreateTorrentRequestVote(_)
            | Error::CouldNotCreateTorrentRequestComment(_)
            | Error::CouldNotCreateTorrentReport(_)
            | Error::CouldNotDeleteTorrentReport(_)
            | Error::CouldNotGetTorrentReport(_)
            | Error::CouldNotCreateSeries(_)
            | Error::CouldNotUpdateSeries(_)
            | Error::CouldNotDeleteSeries(_)
            | Error::CouldNotCreateAPIKey(_)
            | Error::EmailConfigurationError(_)
            | Error::EmailSendError(_)
            | Error::IrcConfigurationError(_)
            | Error::IrcAccountProvisioningError(_)
            | Error::JwtError(_)
            | Error::UnsupportedNotification
            | Error::UnsupportedSubscription(_)
            | Error::ErrorWhileUpdatingTorrentRequest(_)
            | Error::ErrorWhileDeletingTorrentRequest(_)
            | Error::ErrorWhileUpdatingTitleGroup(_)
            | Error::ErrorWhileUpdatingTitleGroupComment(_)
            | Error::CouldNotDeleteTitleGroupComment(_)
            | Error::CouldNotSearchTitleGroupComments(_)
            | Error::CouldNotDeleteTorrentRequestComment(_)
            | Error::CouldNotSearchTorrentRequestComments(_)
            | Error::ErrorWhileUpdatingTorrent(_)
            | Error::CouldNotSaveTorrentFile(..)
            | Error::ErrorSearchingForTorrents(_)
            | Error::ErrorSearchingForTitleGroup(_)
            | Error::ErrorDeletingTorrent(_)
            | Error::UnexpectedThirdPartyResponse(_)
            | Error::CouldNotCreateGift(_)
            | Error::CouldNotCreateForumPost(_)
            | Error::CouldNotUpdateForumPost(_)
            | Error::CouldNotUpdateForumThread(_)
            | Error::CouldNotCreateForumPoll(_)
            | Error::CouldNotCreateForumPollVote(_)
            | Error::CouldNotCreateForumThread(_)
            | Error::CouldNotFindForumThreadsFirstPost(_)
            | Error::CouldNotSearchForumThreads(_)
            | Error::CouldNotSearchForumPosts(_)
            | Error::CouldNotCreateForumCategory(_)
            | Error::CouldNotPinForumThread(_)
            | Error::CouldNotUpdateForumCategory(_)
            | Error::CouldNotCreateForumSubCategory(_)
            | Error::CouldNotUpdateForumSubCategory(_)
            | Error::CouldNotDeleteForumCategory(_)
            | Error::CouldNotDeleteForumSubCategory(_)
            | Error::CouldNotReorderForumCategory(_)
            | Error::CouldNotReorderForumSubCategory(_)
            | Error::CouldNotDeleteForumThread(_)
            | Error::CouldNotDeleteForumPost(_)
            | Error::CouldNotUpsertForumThreadRead(_)
            | Error::CouldNotWarnUser(_)
            | Error::CouldNotCreateWikiArticle(_)
            | Error::CouldNotFindWikiArticle(_)
            | Error::CouldNotLinkSimilarWikiArticles(_)
            | Error::CouldNotUnlinkSimilarWikiArticles(_)
            | Error::CouldNotLinkSimilarTitleGroups(_)
            | Error::CouldNotUnlinkSimilarTitleGroups(_)
            | Error::CouldNotCreateTitleGroupBookmark(_)
            | Error::ErrorWhileUpdatingTitleGroupBookmark(_)
            | Error::CouldNotCreateConversation(_)
            | Error::CouldNotCreateConversationMessage(_)
            | Error::CouldNotFindConversation(_)
            | Error::CouldNotFindConversations(_)
            | Error::CouldNotSearchConversations(_)
            | Error::CouldNotCreateCollage(_)
            | Error::CouldNotCreateCollageEntry(_)
            | Error::CouldNotFetchCollage(_)
            | Error::CouldNotUpdateCollage(_)
            | Error::CouldNotDeleteCollage(_)
            | Error::CouldNotDeleteCollageEntry(_)
            | Error::CouldNotCreateCssSheet(_)
            | Error::CouldNotUpdateDefaultCssSheet(_)
            | Error::CouldNotFindCssSheets(_)
            | Error::CouldNotFindArcadiaSettings(_)
            | Error::CouldNotUpdateArcadiaSettings(_)
            | Error::ErrorGettingMusicbrainzData(_)
            | Error::ComicVineDataFetchingNotAvailable
            | Error::TMDBDataFetchingNotAvailable
            | Error::TMDBDataFetchingError
            | Error::SerdeError(_)
            | Error::CouldNotCreateUserClass(_)
            | Error::CouldNotUpdateUserClass(_)
            | Error::CouldNotDeleteUserClass(_)
            | Error::CouldNotFetchDonations(_)
            | Error::CouldNotFetchDonation(_)
            | Error::CouldNotCreateDonation(_)
            | Error::CouldNotUpdateDonation(_)
            | Error::CouldNotDeleteDonation(_)
            | Error::CouldNotCreateUserEditChangeLog(_)
            | Error::CouldNotDeleteUserEditChangeLog(_)
            | Error::CouldNotDeleteAllUserEditChangeLogs(_)
            | Error::ImageHostUploadFailed(_)
            | Error::CouldNotCreateUserBadgeCategory(_)
            | Error::CouldNotUpdateUserBadgeCategory(_)
            | Error::CouldNotDeleteUserBadgeCategory(_)
            | Error::CouldNotFindUserBadgeCategories(_)
            | Error::CouldNotCreateUserBadge(_)
            | Error::CouldNotUpdateUserBadge(_)
            | Error::CouldNotDeleteUserBadge(_)
            | Error::CouldNotFindUserBadges(_)
            | Error::CouldNotAwardUserBadge(_)
            | Error::CouldNotRevokeUserBadge(_)
            | Error::CouldNotFindUserStaffNotes(_)
            | Error::CouldNotCreateUserStaffNote(_)
            | Error::CouldNotEditUserStaffNote(_)
            | Error::CouldNotDeleteUserStaffNote(_)
            | Error::ClientIpNotFound
            | Error::CouldNotCreateSiteHighlight(_)
            | Error::CouldNotEditSiteHighlight(_)
            | Error::CouldNotDeleteSiteHighlight(_)
            | Error::CouldNotGetSiteHighlights(_)
            | Error::CouldNotGetRelatedThreads(_)
            | Error::CouldNotDeleteRelatedThread(_)
            | Error::CouldNotCreateRelatedThread(_)
            | Error::CouldNotReorderEmojis(_)
            | Error::CouldNotGetUploadedTorrents(_)
            | Error::CouldNotGetSnatchedTorrents(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> actix_web::HttpResponse {
        let status_code = self.status_code();
        let log_level = if status_code.is_server_error() {
            log::Level::Error
        } else {
            log::Level::Warn
        };
        log::log!(log_level, "The request generated this error: {self}");
        crate::metrics::record_error(self.as_ref(), status_code.as_u16());

        let mut response = actix_web::HttpResponse::build(status_code);

        if let Error::RateLimitExceeded {
            retry_after_seconds,
        } = self
        {
            response.insert_header(("Retry-After", retry_after_seconds.to_string()));
        }

        response.json(serde_json::json!({
            "error": format!("{self}"),
        }))
    }
}
