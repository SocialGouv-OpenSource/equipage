//! The closed vocabularies of the first slice, each from one list: the
//! [`vocab!`] invocation that defines a type is the only place its words are
//! written, and [`Vocabulary`] names every vocabulary once, with its rules
//! and its status. Every word is spelled by an accepted record or confirmed
//! by the owner (answer B2 of record 0007, "What stays open"); a vocabulary
//! whose names waited for an owner's answer would hold no word until it
//! came: no spelling is guessed.

use serde::{Deserialize, Serialize};

use crate::Status;

/// Defines one closed vocabulary: a unit enum whose serde names are its
/// words, its words in order, and the conversions. An unknown word fails to
/// deserialise and parses to `None`.
macro_rules! vocab {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $word:literal),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $word)] $variant,)*
        }

        impl $name {
            /// Every value, in the order of the vocabulary.
            pub const ALL: &'static [$name] = &[$($name::$variant,)*];
            /// Every word, in the order of the vocabulary.
            pub const WORDS: &'static [&'static str] = &[$($word,)*];

            /// The word of the value.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $word,)*
                }
            }

            /// The value of a word, compared byte for byte.
            pub fn parse(word: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|value| value.as_str() == word)
            }
        }
    };
}

vocab! {
    /// The kind of a root document (record 0002, rule 3.1; record 0001,
    /// section 3, rule 2).
    RootKind { Test = "test", Pilot = "pilot", Production = "production" }
}

vocab! {
    /// The effort vocabulary, closed and ordered (record 0003, rule 26).
    Effort {
        None = "none",
        Minimal = "minimal",
        Low = "low",
        Medium = "medium",
        High = "high",
        Xhigh = "xhigh",
        Max = "max",
    }
}

vocab! {
    /// Where a resource's endpoint answers (record 0003, rules 2 and 3).
    Network { Public = "public", Private = "private" }
}

vocab! {
    /// The capability identifiers the first slice knows (record 0003, rule
    /// 2; record 0001, section 7), each at the versions of
    /// [`crate::limits`].
    Capability { LlmGateway = "llm.gateway" }
}

vocab! {
    /// The authentication kinds the first slice knows (record 0003, rule 4;
    /// record 0004, rule 11).
    AuthKind { TypedKey = "typed-key" }
}

vocab! {
    /// The feature tokens of `must_understand` the first slice defines:
    /// none (record 0003, rules 2 and 12).
    MustUnderstandToken {}
}

vocab! {
    /// The keys of `policy.enforced` the first slice knows: none (record
    /// 0003, rules 2 and 12).
    EnforcedKey {}
}

vocab! {
    /// The keys of a role's `limits` the first slice defines: none (record
    /// 0003, rule 27).
    LimitKey {}
}

vocab! {
    /// The detail of `header_member_forbidden`: the forbidden member's name
    /// when it is on the list of record 0002, rule 1.6, else `other`. The
    /// record spells each word; answer B2 confirms them (0002-D08).
    HeaderMember {
        Crit = "crit",
        Jwk = "jwk",
        Jku = "jku",
        X5c = "x5c",
        X5u = "x5u",
        X5t = "x5t",
        X5tS256 = "x5t#S256",
        Cty = "cty",
        Other = "other",
    }
}

vocab! {
    /// The detail of `header_member_invalid`: the member of record 0002,
    /// rule 1.6, that is missing or not a string (answer B1), spelled as
    /// that rule spells it (answer B2).
    HeaderRequiredMember { Alg = "alg", Kid = "kid", Typ = "typ" }
}

vocab! {
    /// The detail of `state_conflict` (record 0006, section 13).
    ConflictReason { Missing = "missing", Behind = "behind", Diverged = "diverged" }
}

vocab! {
    /// The detail of `envelope_invalid`: the name of the rule broken
    /// (record 0002, rules 1.2 and 1.3, and its section 11 as answer B2
    /// amends it).
    EnvelopeRule {
        EnvelopeMembers = "envelope-members",
        SignaturesEmpty = "signatures-empty",
        EntryMembers = "entry-members",
        Base64url = "base64url",
    }
}

vocab! {
    /// The detail of `profile_invalid`: the name of the rule broken, one per
    /// guard (record 0003, rules 9 and 40, as answer B2 amends rule 40).
    ProfileRule {
        MemberMissing = "member-missing",
        MemberType = "member-type",
        IntegerRange = "integer-range",
        ControlCharacter = "control-character",
        OrgIdGrammar = "org-id-grammar",
        ResourceIdGrammar = "resource-id-grammar",
        NoticeIdGrammar = "notice-id-grammar",
        ModelIdGrammar = "model-id-grammar",
        RoleNameGrammar = "role-name-grammar",
        CapabilityIdGrammar = "capability-id-grammar",
        FeatureTokenGrammar = "feature-token-grammar",
        ExtensionKeyGrammar = "extension-key-grammar",
        ResourceIdDuplicate = "resource-id-duplicate",
        LabelLength = "label-length",
        HostsNotEndpointHost = "hosts-not-endpoint-host",
        NetworkUnknown = "network-unknown",
        EffortUnknown = "effort-unknown",
        AuthEmpty = "auth-empty",
        NoticeUnknown = "notice-unknown",
        ModelResourceUnknown = "model-resource-unknown",
        ModelIdDuplicate = "model-id-duplicate",
        EffortsWithoutReasoning = "efforts-without-reasoning",
        EffortsDuplicate = "efforts-duplicate",
        RoleModelUnknown = "role-model-unknown",
        RoleEffortNotOffered = "role-effort-not-offered",
        AliasToUnknown = "alias-to-unknown",
        AliasFromListed = "alias-from-listed",
        AliasChain = "alias-chain",
        AliasDuplicate = "alias-duplicate",
        NoticeDefaultMissing = "notice-default-missing",
        NoticeTextLength = "notice-text-length",
        NoticeLanguageGrammar = "notice-language-grammar",
        NoticeIdDuplicate = "notice-id-duplicate",
        DatesOrder = "dates-order",
    }
}

vocab! {
    /// The detail of `signer_table_invalid`: the bound broken, in the order
    /// of the table of record 0002, rule 2.2 (its section 11, as answer B2
    /// amends it).
    SignerTableBound {
        ThresholdRange = "threshold-range",
        RootRoleShape = "root-role-shape",
        SignerIdDuplicate = "signer-id-duplicate",
        KidDuplicate = "kid-duplicate",
        KeysShape = "keys-shape",
    }
}

vocab! {
    /// The kind of document a refusal names (record 0002, rule 7.5, as
    /// answer B2 amends it).
    DocumentKind {
        Root = "root",
        Delegation = "delegation",
        Profile = "profile",
        Snapshot = "snapshot",
        Release = "release",
        Bundle = "bundle",
    }
}

vocab! {
    /// The `kind` of an entry of `reports` in the resolved view (record
    /// 0003, rule 34, as answer B2 amends it).
    ReportKind { Resource = "resource", Model = "model", Role = "role", Alias = "alias" }
}

vocab! {
    /// The `state` of a verdict (record 0002, rules 6.1 and 6.2), in the
    /// order of its table of states.
    ValidityState {
        Valid = "valid",
        Expired = "expired",
        Superseded = "superseded",
        Revoked = "revoked",
    }
}

vocab! {
    /// The `cause` of a verdict that is not null: the kind of the document
    /// that made it `expired` or `revoked`, one of the four documents whose
    /// dates and pair the verdict judges (record 0002, rules 6.1 and 6.2).
    VerdictCause {
        Root = "root",
        Delegation = "delegation",
        Profile = "profile",
        Snapshot = "snapshot",
    }
}

vocab! {
    /// The `kind` of the identity input a host hands the core: the two
    /// anchors of `bind` and the stated absence (record 0002, section 4,
    /// rule 1).
    IdentityKind {
        MatrixServer = "matrix_server",
        EmailDomain = "email_domain",
        Absent = "absent",
    }
}

vocab! {
    /// The `answer` of `bind`: the identity is anchored in the delegation,
    /// or the organisation is declared only (record 0002, section 4 and
    /// rule 5.7). The `kind` of a verified answer's anchor is a word of
    /// [`IdentityKind`] less `absent`.
    BindAnswer { Verified = "verified", Declared = "declared" }
}

vocab! {
    /// The `outcome` of a publication that is not refused: the bundle
    /// became the trust state, or its position is the stored one and
    /// nothing was written (record 0002, rule 5.4; record 0006, section 7).
    PublicationOutcome { Published = "published", Unchanged = "unchanged" }
}

vocab! {
    /// The `read` of an answer that reads the shared state: no generation
    /// is stored, or one is (record 0006, sections 6 and 10).
    ReadOutcome { Absent = "absent", Present = "present" }
}

vocab! {
    /// The class of continuity between the shared generation and the
    /// tool's applied record (record 0006, section 10). A conflict is never
    /// a class: it is the refusal `state_conflict` with its reason.
    ContinuityClass {
        None = "none",
        Available = "available",
        InSync = "in-sync",
        Ahead = "ahead",
    }
}

vocab! {
    /// The `outcome` of a document of the command surface
    /// `equipage.cli/1` (record 0001, section 3, rule 2): the publication's
    /// own two words for `org import -`, then one word per verb that
    /// answers (`org list`, `org status`, `org admit`, `org apply`,
    /// `version --json`), and the refusal. `resolve` prints the view, which
    /// has none.
    CliOutcome {
        Published = "published",
        Unchanged = "unchanged",
        List = "list",
        Status = "status",
        Checked = "checked",
        Applied = "applied",
        Version = "version",
        Refused = "refused",
    }
}

/// Every vocabulary of the registry, once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Vocabulary {
    RootKind,
    Effort,
    Network,
    Capability,
    AuthKind,
    MustUnderstandToken,
    EnforcedKey,
    LimitKey,
    HeaderMember,
    HeaderRequiredMember,
    ConflictReason,
    EnvelopeRule,
    ProfileRule,
    SignerTableBound,
    DocumentKind,
    ReportKind,
    ValidityState,
    VerdictCause,
    IdentityKind,
    BindAnswer,
    PublicationOutcome,
    ReadOutcome,
    ContinuityClass,
    CliOutcome,
}

/// One vocabulary as the registry publishes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VocabularyEntry {
    pub vocabulary: Vocabulary,
    /// Its name in the published registry.
    pub name: &'static str,
    /// Its words, from the one list of its type.
    pub words: &'static [&'static str],
    /// Whether the order of the words is part of the contract.
    pub ordered: bool,
    pub rules: &'static [&'static str],
    pub status: Status,
}

impl Vocabulary {
    /// Every vocabulary, in the order of the published registry.
    pub const ALL: &'static [Vocabulary] = &[
        Vocabulary::RootKind,
        Vocabulary::Effort,
        Vocabulary::Network,
        Vocabulary::Capability,
        Vocabulary::AuthKind,
        Vocabulary::MustUnderstandToken,
        Vocabulary::EnforcedKey,
        Vocabulary::LimitKey,
        Vocabulary::HeaderMember,
        Vocabulary::HeaderRequiredMember,
        Vocabulary::ConflictReason,
        Vocabulary::EnvelopeRule,
        Vocabulary::ProfileRule,
        Vocabulary::SignerTableBound,
        Vocabulary::DocumentKind,
        Vocabulary::ReportKind,
        Vocabulary::ValidityState,
        Vocabulary::VerdictCause,
        Vocabulary::IdentityKind,
        Vocabulary::BindAnswer,
        Vocabulary::PublicationOutcome,
        Vocabulary::ReadOutcome,
        Vocabulary::ContinuityClass,
        Vocabulary::CliOutcome,
    ];

    /// The vocabulary's entry of the registry.
    pub const fn entry(self) -> VocabularyEntry {
        let (name, words, ordered, rules, status): (_, _, _, &'static [&'static str], _) =
            match self {
                Vocabulary::RootKind => (
                    "root_kind",
                    RootKind::WORDS,
                    false,
                    &["0001#3.2", "0002#3.1"],
                    Status::Confirmed,
                ),
                Vocabulary::Effort => (
                    "effort",
                    Effort::WORDS,
                    true,
                    &["0003#24", "0003#26"],
                    Status::Confirmed,
                ),
                Vocabulary::Network => (
                    "network",
                    Network::WORDS,
                    false,
                    &["0003#2", "0003#3"],
                    Status::Confirmed,
                ),
                Vocabulary::Capability => (
                    "capability",
                    Capability::WORDS,
                    false,
                    &["0001#7", "0003#2"],
                    Status::Confirmed,
                ),
                Vocabulary::AuthKind => (
                    "auth_kind",
                    AuthKind::WORDS,
                    false,
                    &["0003#2", "0003#4", "0004#11"],
                    Status::Confirmed,
                ),
                Vocabulary::MustUnderstandToken => (
                    "must_understand_token",
                    MustUnderstandToken::WORDS,
                    false,
                    &["0003#2", "0003#12"],
                    Status::Confirmed,
                ),
                Vocabulary::EnforcedKey => (
                    "enforced_key",
                    EnforcedKey::WORDS,
                    false,
                    &["0003#2", "0003#12"],
                    Status::Confirmed,
                ),
                Vocabulary::LimitKey => (
                    "limit_key",
                    LimitKey::WORDS,
                    false,
                    &["0003#27"],
                    Status::Confirmed,
                ),
                Vocabulary::HeaderMember => (
                    "header_member",
                    HeaderMember::WORDS,
                    false,
                    &["0002#1.6", "0002#7.5", "0002#11"],
                    Status::Confirmed,
                ),
                Vocabulary::HeaderRequiredMember => (
                    "header_required_member",
                    HeaderRequiredMember::WORDS,
                    false,
                    &["0002#1.6", "0002#11"],
                    Status::Confirmed,
                ),
                Vocabulary::ConflictReason => (
                    "conflict_reason",
                    ConflictReason::WORDS,
                    false,
                    &["0006#10", "0006#13"],
                    Status::Confirmed,
                ),
                Vocabulary::EnvelopeRule => (
                    "envelope_rule",
                    EnvelopeRule::WORDS,
                    false,
                    &["0002#1.2", "0002#1.3", "0002#11"],
                    Status::Confirmed,
                ),
                Vocabulary::ProfileRule => (
                    "profile_rule",
                    ProfileRule::WORDS,
                    false,
                    &["0003#9", "0003#40"],
                    Status::Confirmed,
                ),
                Vocabulary::SignerTableBound => (
                    "signer_table_bound",
                    SignerTableBound::WORDS,
                    false,
                    &["0002#2.2", "0002#11"],
                    Status::Confirmed,
                ),
                Vocabulary::DocumentKind => (
                    "document_kind",
                    DocumentKind::WORDS,
                    false,
                    &["0002#7.5"],
                    Status::Confirmed,
                ),
                Vocabulary::ReportKind => (
                    "report_kind",
                    ReportKind::WORDS,
                    false,
                    &["0003#34"],
                    Status::Confirmed,
                ),
                Vocabulary::ValidityState => (
                    "validity_state",
                    ValidityState::WORDS,
                    false,
                    &["0002#6.1", "0002#6.2"],
                    Status::Confirmed,
                ),
                Vocabulary::VerdictCause => (
                    "verdict_cause",
                    VerdictCause::WORDS,
                    false,
                    &["0002#6.1", "0002#6.2"],
                    Status::Confirmed,
                ),
                Vocabulary::IdentityKind => (
                    "identity_kind",
                    IdentityKind::WORDS,
                    false,
                    &["0002#4", "0002#4.1"],
                    Status::Confirmed,
                ),
                Vocabulary::BindAnswer => (
                    "bind_answer",
                    BindAnswer::WORDS,
                    false,
                    &["0002#4", "0002#5.7"],
                    Status::Confirmed,
                ),
                Vocabulary::PublicationOutcome => (
                    "publication_outcome",
                    PublicationOutcome::WORDS,
                    false,
                    &["0002#5.4", "0006#7"],
                    Status::Confirmed,
                ),
                Vocabulary::ReadOutcome => (
                    "read_outcome",
                    ReadOutcome::WORDS,
                    false,
                    &["0006#10"],
                    Status::Confirmed,
                ),
                Vocabulary::ContinuityClass => (
                    "continuity_class",
                    ContinuityClass::WORDS,
                    false,
                    &["0006#10"],
                    Status::Confirmed,
                ),
                Vocabulary::CliOutcome => (
                    "cli_outcome",
                    CliOutcome::WORDS,
                    false,
                    &["0001#3.2"],
                    Status::Confirmed,
                ),
            };
        VocabularyEntry {
            vocabulary: self,
            name,
            words,
            ordered,
            rules,
            status,
        }
    }

    /// The vocabulary of a published name.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|vocabulary| vocabulary.entry().name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::IntoDeserializer;
    use serde::de::value::{Error, StrDeserializer};

    fn from_word<'de, T: Deserialize<'de>>(word: &'de str) -> Result<T, Error> {
        let deserializer: StrDeserializer<'de, Error> = word.into_deserializer();
        T::deserialize(deserializer)
    }

    #[test]
    fn every_word_deserialises_to_its_value_and_an_unknown_word_fails() {
        for effort in Effort::ALL {
            assert_eq!(from_word::<Effort>(effort.as_str()), Ok(*effort));
        }
        assert!(from_word::<Effort>("ultra").is_err());
        assert!(from_word::<Effort>("High").is_err());
        assert_eq!(Effort::parse("xhigh"), Some(Effort::Xhigh));
        assert_eq!(Effort::parse("x-high"), None);
    }

    #[test]
    fn the_names_of_answer_b2_are_confirmed_and_an_unknown_word_fails() {
        assert_eq!(
            EnvelopeRule::WORDS,
            [
                "envelope-members",
                "signatures-empty",
                "entry-members",
                "base64url"
            ]
        );
        assert_eq!(
            SignerTableBound::WORDS,
            [
                "threshold-range",
                "root-role-shape",
                "signer-id-duplicate",
                "kid-duplicate",
                "keys-shape"
            ]
        );
        assert_eq!(
            DocumentKind::WORDS,
            [
                "root",
                "delegation",
                "profile",
                "snapshot",
                "release",
                "bundle"
            ]
        );
        assert_eq!(ReportKind::WORDS, ["resource", "model", "role", "alias"]);
        assert_eq!(
            ValidityState::WORDS,
            ["valid", "expired", "superseded", "revoked"]
        );
        assert_eq!(
            VerdictCause::WORDS,
            ["root", "delegation", "profile", "snapshot"]
        );
        assert_eq!(
            IdentityKind::WORDS,
            ["matrix_server", "email_domain", "absent"]
        );
        assert_eq!(BindAnswer::WORDS, ["verified", "declared"]);
        assert_eq!(PublicationOutcome::WORDS, ["published", "unchanged"]);
        assert_eq!(ReadOutcome::WORDS, ["absent", "present"]);
        assert_eq!(
            ContinuityClass::WORDS,
            ["none", "available", "in-sync", "ahead"]
        );
        assert_eq!(
            CliOutcome::WORDS,
            [
                "published",
                "unchanged",
                "list",
                "status",
                "checked",
                "applied",
                "version",
                "refused"
            ]
        );
        // The outcome of `org import -` is the publication's own.
        for word in PublicationOutcome::WORDS {
            assert!(CliOutcome::parse(word).is_some(), "{word}");
        }
        // A conflict is a refusal with its reason, never a class.
        for reason in ConflictReason::WORDS {
            assert!(ContinuityClass::parse(reason).is_none(), "{reason}");
        }
        assert!(ContinuityClass::parse("conflict").is_none());
        // A cause is a kind of document the verdict judges.
        for word in VerdictCause::WORDS {
            assert!(DocumentKind::parse(word).is_some(), "{word}");
        }
        assert_eq!(HeaderRequiredMember::WORDS, ["alg", "kid", "typ"]);
        assert_eq!(ProfileRule::WORDS.len(), 34);
        assert_eq!(ProfileRule::WORDS.first(), Some(&"member-missing"));
        assert_eq!(ProfileRule::WORDS.last(), Some(&"dates-order"));
        assert_eq!(
            from_word::<ProfileRule>("hosts-not-endpoint-host"),
            Ok(ProfileRule::HostsNotEndpointHost)
        );
        assert!(from_word::<ProfileRule>("rule-9").is_err());
        assert_eq!(ProfileRule::parse(""), None);
        for vocabulary in Vocabulary::ALL {
            let entry = vocabulary.entry();
            assert_eq!(entry.status, Status::Confirmed, "{}", entry.name);
            for (position, word) in entry.words.iter().enumerate() {
                assert!(
                    !entry.words[..position].contains(word),
                    "{}: `{word}` twice",
                    entry.name
                );
            }
        }
    }

    #[test]
    fn each_vocabulary_is_listed_once_and_found_by_its_name() {
        for (position, vocabulary) in Vocabulary::ALL.iter().enumerate() {
            let entry = vocabulary.entry();
            assert_eq!(entry.vocabulary, *vocabulary);
            assert_eq!(Vocabulary::parse(entry.name), Some(*vocabulary));
            assert!(
                Vocabulary::ALL[..position]
                    .iter()
                    .all(|other| other.entry().name != entry.name),
                "{}",
                entry.name
            );
        }
    }
}
