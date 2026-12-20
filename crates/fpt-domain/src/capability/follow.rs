use fpt_core::{CommandSpec, RiskLevel};

const FOLLOWERS_EXAMPLES: &[&str] = &[
    "fpt followers list Shot 123 --site ... --auth-mode script --script-name ... --script-key ...",
];

const FOLLOW_EXAMPLES: &[&str] =
    &["fpt followers follow Shot 123 --input '{\"type\":\"HumanUser\",\"id\":456}' --site ..."];

const UNFOLLOW_EXAMPLES: &[&str] =
    &["fpt followers unfollow Shot 123 --input '{\"type\":\"HumanUser\",\"id\":456}' --site ..."];

const FOLLOW_NOTES: &[&str] = &[
    "Followers endpoints manage which users are following a given entity record",
    "The user payload must be a JSON object with `type` and `id` fields",
];

pub const ENTITY_FOLLOWERS_SPEC: CommandSpec = CommandSpec {
    name: "followers.list",
    summary: "List all followers of an entity record",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id",
    output: "json",
    examples: FOLLOWERS_EXAMPLES,
    notes: FOLLOW_NOTES,
};

pub const ENTITY_FOLLOW_SPEC: CommandSpec = CommandSpec {
    name: "followers.follow",
    summary: "Add a user as a follower of an entity record",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + user JSON",
    output: "json",
    examples: FOLLOW_EXAMPLES,
    notes: FOLLOW_NOTES,
};

pub const ENTITY_UNFOLLOW_SPEC: CommandSpec = CommandSpec {
    name: "followers.unfollow",
    summary: "Remove a user from the followers of an entity record",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + user JSON",
    output: "json",
    examples: UNFOLLOW_EXAMPLES,
    notes: FOLLOW_NOTES,
};

const FOLLOWING_EXAMPLES: &[&str] = &[
    "fpt followers following 456 --site ... --auth-mode script --script-name ... --script-key ...",
    "fpt followers following 456 --input '{\"fields\":\"code,id\",\"page\":{\"size\":50}}' --site ...",
];

const FOLLOWING_NOTES: &[&str] = &[
    "Lists all entities a user is currently following via GET /api/{ver}/entity/human_users/{user_id}/following",
    "Optional --input accepts query parameters like fields, page, and sort",
];

pub const USER_FOLLOWING_SPEC: CommandSpec = CommandSpec {
    name: "followers.following",
    summary: "List all entities a user is following",
    risk: RiskLevel::Read,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "user_id + optional query params",
    output: "json",
    examples: FOLLOWING_EXAMPLES,
    notes: FOLLOWING_NOTES,
};

const FOLLOW_ENTITIES_EXAMPLES: &[&str] = &[
    "fpt followers follow-entities 456 --input '{\"entities\":[{\"type\":\"Shots\",\"id\":123}]}' --site ...",
];

const FOLLOW_ENTITIES_NOTES: &[&str] = &[
    "Follows multiple entities as a HumanUser via POST /api/{ver}/entity/human_users/{user_id}/follow",
    "The input body must contain an `entities` array of entity identifiers",
    "This is distinct from `followers.follow`, which manages the followers list of a single record",
];

pub const USER_FOLLOW_ENTITIES_SPEC: CommandSpec = CommandSpec {
    name: "followers.follow-entities",
    summary: "Follow several entities as a HumanUser",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "user_id + entities JSON",
    output: "json",
    examples: FOLLOW_ENTITIES_EXAMPLES,
    notes: FOLLOW_ENTITIES_NOTES,
};

const UNFOLLOW_USER_EXAMPLES: &[&str] =
    &["fpt followers unfollow-user Shots 123 --input '{\"user_id\":456}' --site ..."];

const UNFOLLOW_USER_NOTES: &[&str] = &[
    "Unfollows an entity as a HumanUser via PUT /api/{ver}/entity/{entity}/{record_id}/unfollow",
    "The input body must contain a numeric `user_id`",
    "This is distinct from `followers.unfollow`, which removes a follower from a record's followers list",
];

pub const ENTITY_UNFOLLOW_USER_SPEC: CommandSpec = CommandSpec {
    name: "followers.unfollow-user",
    summary: "Unfollow an entity as a HumanUser",
    risk: RiskLevel::Write,
    implemented: true,
    supports_dry_run: false,
    preferred_transport: "rest",
    fallback_transport: None,
    input: "entity + id + user_id JSON",
    output: "json",
    examples: UNFOLLOW_USER_EXAMPLES,
    notes: UNFOLLOW_USER_NOTES,
};
