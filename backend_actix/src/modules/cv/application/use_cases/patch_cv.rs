use crate::cv::application::ports::outgoing::{
    CVRepository, CVRepositoryError, PatchCVData, UpdateCVData,
};
use crate::cv::domain::entities::CVInfo;
use crate::cv::domain::validation::FieldTooLong;
use uuid::Uuid;

/// Why a partial update failed.
#[derive(Debug, Clone)]
pub enum PatchCVError {
    /// A length-bounded field was longer than its column allows.
    TooLong(FieldTooLong),
    /// No CV matched the id.
    CVNotFound,
    /// The store could not be reached, or the write failed.
    RepositoryError(String),
}

/// Applies a partial update to a CV.
#[async_trait::async_trait]
pub trait IPatchCVUseCase: Send + Sync {
    /// Applies the patch and returns the CV as stored.
    async fn execute(
        &self,
        user_id: Uuid,
        cv_id: Uuid,
        data: PatchCVData,
    ) -> Result<CVInfo, PatchCVError>;
}

/// The default implementation, generic over the repository port.
#[derive(Debug, Clone)]
pub struct PatchCVUseCase<R: CVRepository> {
    repository: R,
}

impl<R: CVRepository> PatchCVUseCase<R> {
    /// Builds the use case from its repository port.
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

#[async_trait::async_trait]
impl<R> IPatchCVUseCase for PatchCVUseCase<R>
where
    R: CVRepository + Send + Sync,
{
    /// Applies the patch and returns the CV as stored.
    async fn execute(
        &self,
        user_id: Uuid,
        cv_id: Uuid,
        data: PatchCVData,
    ) -> Result<CVInfo, PatchCVError> {
        // 0️⃣ Only the fields this patch supplies need checking — an omitted
        // one keeps a stored value already within its column's limit. Running
        // it before the fetch keeps a malformed body a 400 here too.
        data.check_lengths().map_err(PatchCVError::TooLong)?;

        // 1️⃣ Fetch CV by ID
        let cv = self
            .repository
            .fetch_cv_by_id(cv_id)
            .await
            .map_err(|err| match err {
                CVRepositoryError::DatabaseError(msg) => PatchCVError::RepositoryError(msg),
                _ => PatchCVError::RepositoryError("Unknown repository error".to_string()),
            })?;

        let existing = match cv {
            Some(cv) => cv,
            None => return Err(PatchCVError::CVNotFound),
        };

        if existing.user_id != user_id {
            return Err(PatchCVError::CVNotFound);
        }

        // 3️⃣ Merge PATCH onto existing state
        let merged = UpdateCVData {
            bio: data.bio.unwrap_or(existing.bio),
            role: data.role.unwrap_or(existing.role),
            display_name: data.display_name.unwrap_or(existing.display_name),
            photo_url: data.photo_url.unwrap_or(existing.photo_url),

            core_skills: data.core_skills.unwrap_or(existing.core_skills),
            educations: data.educations.unwrap_or(existing.educations),
            experiences: data.experiences.unwrap_or(existing.experiences),
            highlighted_projects: data
                .highlighted_projects
                .unwrap_or(existing.highlighted_projects),
            contact_info: data.contact_info.unwrap_or(existing.contact_info),
            // Absent keeps the CV's own language. A patch that omitted it and
            // reset to "en" would re-label an Indonesian CV as English on any
            // edit — including edits made by a client that has never heard of
            // the field.
            language: Some(data.language.unwrap_or(existing.language)),
        };

        // 4️⃣ Delegate to existing update logic
        self.repository
            .update_cv(cv_id, merged)
            .await
            .map_err(|err| match err {
                CVRepositoryError::NotFound => PatchCVError::CVNotFound,
                CVRepositoryError::DatabaseError(msg) => PatchCVError::RepositoryError(msg),
            })
    }
}

#[cfg(test)]
mod patch_tests {
    use std::vec;

    use super::*;
    use crate::cv::application::ports::outgoing::{
        CVRepository, CVRepositoryError, CreateCVData, PatchCVData,
    };
    use crate::cv::domain::entities::CVInfo;
    use async_trait::async_trait;
    use tokio;
    use uuid::Uuid;

    // Reuse the same mock repository pattern
    #[derive(Default)]
    struct MockCVRepository {
        pub existing_cvs: Vec<CVInfo>,
        pub should_fail_update: bool,
    }

    #[async_trait]
    impl CVRepository for MockCVRepository {
        async fn fetch_cv_by_user_id(
            &self,
            user_id: Uuid,
        ) -> Result<Vec<CVInfo>, CVRepositoryError> {
            Ok(self
                .existing_cvs
                .iter()
                .filter(|cv| cv.user_id == user_id)
                .cloned()
                .collect())
        }

        async fn fetch_cv_by_id(&self, cv_id: Uuid) -> Result<Option<CVInfo>, CVRepositoryError> {
            Ok(self.existing_cvs.iter().find(|cv| cv.id == cv_id).cloned())
        }

        async fn update_cv(
            &self,
            cv_id: Uuid,
            cv_data: UpdateCVData,
        ) -> Result<CVInfo, CVRepositoryError> {
            if self.should_fail_update {
                return Err(CVRepositoryError::DatabaseError(
                    "Update failed".to_string(),
                ));
            }

            let existing = self
                .existing_cvs
                .iter()
                .find(|cv| cv.id == cv_id)
                .cloned()
                .ok_or(CVRepositoryError::NotFound)?;

            Ok(CVInfo {
                updated_at: chrono::Utc::now(),
                // Echoes what the merge handed over. Hardcoding "en" here
                // would hide exactly the bug these tests exist to catch.
                language: cv_data
                    .language
                    .clone()
                    .unwrap_or_else(|| existing.language.clone()),
                id: existing.id,
                user_id: existing.user_id,
                display_name: cv_data.display_name,
                role: cv_data.role,
                bio: cv_data.bio,
                photo_url: cv_data.photo_url,
                core_skills: cv_data.core_skills,
                educations: cv_data.educations,
                experiences: cv_data.experiences,
                highlighted_projects: cv_data.highlighted_projects,
                contact_info: cv_data.contact_info,
            })
        }

        async fn create_cv(
            &self,
            _user_id: Uuid,
            _cv_data: CreateCVData,
        ) -> Result<CVInfo, CVRepositoryError> {
            unimplemented!("Create is not used in PatchCV tests")
        }
    }

    // ===========================
    // PATCH SUCCESS
    // ===========================
    #[tokio::test]
    async fn test_patch_cv_success_partial_update() {
        let cv_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let existing_cv = CVInfo {
            updated_at: chrono::Utc::now(),
            language: "en".to_string(),
            id: cv_id,
            user_id,
            display_name: "Robin Hood".to_string(),
            role: "Software Engineer".to_string(),
            bio: "Old bio".to_string(),
            photo_url: "https://example.com/old.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        let mock_repo = MockCVRepository {
            existing_cvs: vec![existing_cv.clone()],
            should_fail_update: false,
        };

        let use_case = PatchCVUseCase::new(mock_repo);

        let patch_data = PatchCVData {
            language: None,
            bio: Some("Patched bio".to_string()),
            display_name: Some("Gandalf in The Wood".to_string()),
            role: None,
            photo_url: None,
            core_skills: None,
            educations: None,
            experiences: None,
            highlighted_projects: None,
            contact_info: None,
        };

        let result = use_case.execute(user_id, cv_id, patch_data).await;

        assert!(result.is_ok());
        let updated = result.unwrap();

        // Changed field
        assert_eq!(updated.bio, "Patched bio");
        assert_eq!(updated.display_name, "Gandalf in The Wood");

        // Unchanged fields
        assert_eq!(updated.role, "Software Engineer");
        assert_eq!(updated.photo_url, "https://example.com/old.jpg");
    }

    // ===========================
    // PATCH NOT FOUND
    // ===========================
    #[tokio::test]
    async fn test_patch_cv_not_found() {
        let user_id = Uuid::new_v4();
        let cv_id = Uuid::new_v4();

        let mock_repo = MockCVRepository {
            existing_cvs: vec![],
            should_fail_update: false,
        };

        let use_case = PatchCVUseCase::new(mock_repo);

        let patch_data = PatchCVData {
            language: None,
            bio: Some("Patched bio".to_string()),
            display_name: None,
            role: None,
            photo_url: None,
            core_skills: None,
            educations: None,
            experiences: None,
            highlighted_projects: None,
            contact_info: None,
        };

        let result = use_case.execute(user_id, cv_id, patch_data).await;

        match result {
            Err(PatchCVError::CVNotFound) => (),
            other => panic!("Expected CVNotFound, got {:?}", other),
        }
    }

    // ===========================
    // PATCH OWNERSHIP VIOLATION
    // ===========================
    #[tokio::test]
    async fn test_patch_cv_wrong_user() {
        let cv_id = Uuid::new_v4();

        let existing_cv = CVInfo {
            updated_at: chrono::Utc::now(),
            language: "en".to_string(),
            id: cv_id,
            display_name: "Rob Stark".to_string(),
            user_id: Uuid::new_v4(), // different owner
            role: "Software Engineer".to_string(),
            bio: "Old bio".to_string(),
            photo_url: "https://example.com/old.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        let mock_repo = MockCVRepository {
            existing_cvs: vec![existing_cv],
            should_fail_update: false,
        };

        let use_case = PatchCVUseCase::new(mock_repo);

        let patch_data = PatchCVData {
            language: None,
            bio: Some("Hacked bio".to_string()),
            display_name: None,
            role: None,
            photo_url: None,
            core_skills: None,
            educations: None,
            experiences: None,
            highlighted_projects: None,
            contact_info: None,
        };

        let result = use_case.execute(Uuid::new_v4(), cv_id, patch_data).await;

        // IMPORTANT: do not leak existence
        match result {
            Err(PatchCVError::CVNotFound) => (),
            other => panic!("Expected CVNotFound, got {:?}", other),
        }
    }

    // ===========================
    // PATCH DB ERROR
    // ===========================
    #[tokio::test]
    async fn test_patch_cv_db_error() {
        let user_id = Uuid::new_v4();
        let cv_id = Uuid::new_v4();

        let existing_cv = CVInfo {
            updated_at: chrono::Utc::now(),
            language: "en".to_string(),
            id: cv_id,
            display_name: "Rob Stark".to_string(),
            user_id,
            role: "Software Engineer".to_string(),
            bio: "Old bio".to_string(),
            photo_url: "https://example.com/old.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        let mock_repo = MockCVRepository {
            existing_cvs: vec![existing_cv],
            should_fail_update: true,
        };

        let use_case = PatchCVUseCase::new(mock_repo);

        let patch_data = PatchCVData {
            language: None,
            bio: Some("Hacked bio".to_string()),
            display_name: None,
            role: None,
            photo_url: None,
            core_skills: None,
            educations: None,
            experiences: None,
            highlighted_projects: None,
            contact_info: None,
        };

        let result = use_case.execute(user_id, cv_id, patch_data).await;

        match result {
            Err(PatchCVError::RepositoryError(msg)) => {
                assert_eq!(msg, "Update failed");
            }
            other => panic!("Expected RepositoryError, got {:?}", other),
        }
    }

    fn cv_written_in(language: &str) -> CVInfo {
        CVInfo {
            updated_at: chrono::Utc::now(),
            language: language.to_string(),
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            role: String::new(),
            display_name: String::new(),
            bio: String::new(),
            photo_url: String::new(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        }
    }

    fn patch_saying_nothing_but(language: Option<String>) -> PatchCVData {
        PatchCVData {
            language,
            bio: None,
            role: None,
            photo_url: None,
            display_name: None,
            core_skills: None,
            educations: None,
            experiences: None,
            highlighted_projects: None,
            contact_info: None,
        }
    }

    /// A patch that says nothing about language must not change it.
    ///
    /// Every other field here means "absent leaves it alone", and the console
    /// has been sending patches since before this field existed. If absent
    /// meant `en`, the first edit to an Indonesian CV would re-label it, with
    /// nothing on screen to say so.
    #[tokio::test]
    async fn an_absent_language_leaves_the_cv_as_it_was() {
        let existing = cv_written_in("id");
        let (cv_id, user_id) = (existing.id, existing.user_id);

        let use_case = PatchCVUseCase::new(MockCVRepository {
            existing_cvs: vec![existing],
            should_fail_update: false,
        });

        let updated = use_case
            .execute(user_id, cv_id, patch_saying_nothing_but(None))
            .await
            .expect("the patch applies");

        assert_eq!(updated.language, "id", "an unmentioned language is kept");
    }

    /// And one that does say is honoured.
    #[tokio::test]
    async fn a_supplied_language_is_written() {
        let existing = cv_written_in("id");
        let (cv_id, user_id) = (existing.id, existing.user_id);

        let use_case = PatchCVUseCase::new(MockCVRepository {
            existing_cvs: vec![existing],
            should_fail_update: false,
        });

        let updated = use_case
            .execute(
                user_id,
                cv_id,
                patch_saying_nothing_but(Some("en".to_string())),
            )
            .await
            .expect("the patch applies");

        assert_eq!(updated.language, "en");
    }

    // ========================================================================
    // Length validation
    // ========================================================================

    /// A repository that fails the test if it is touched. A patch is checked
    /// before the fetch, so nothing here should be reached.
    #[derive(Default)]
    struct RefusingRepository;

    #[async_trait]
    impl CVRepository for RefusingRepository {
        async fn fetch_cv_by_user_id(
            &self,
            _user_id: Uuid,
        ) -> Result<Vec<CVInfo>, CVRepositoryError> {
            unreachable!("validation should have rejected the patch before any read")
        }

        async fn fetch_cv_by_id(&self, _cv_id: Uuid) -> Result<Option<CVInfo>, CVRepositoryError> {
            unreachable!("validation should have rejected the patch before any read")
        }

        async fn update_cv(
            &self,
            _cv_id: Uuid,
            _cv_data: UpdateCVData,
        ) -> Result<CVInfo, CVRepositoryError> {
            unreachable!("validation should have rejected the patch before the write")
        }

        async fn create_cv(
            &self,
            _user_id: Uuid,
            _cv_data: CreateCVData,
        ) -> Result<CVInfo, CVRepositoryError> {
            unreachable!("create is not used in PatchCV tests")
        }
    }

    fn empty_patch() -> PatchCVData {
        PatchCVData {
            bio: None,
            role: None,
            photo_url: None,
            display_name: None,
            core_skills: None,
            educations: None,
            experiences: None,
            highlighted_projects: None,
            language: None,
            contact_info: None,
        }
    }

    #[tokio::test]
    async fn an_over_long_role_in_a_patch_is_rejected() {
        let err = PatchCVUseCase::new(RefusingRepository)
            .execute(
                Uuid::new_v4(),
                Uuid::new_v4(),
                PatchCVData {
                    role: Some("a".repeat(101)),
                    ..empty_patch()
                },
            )
            .await
            .expect_err("a 101-character role must be refused");

        let PatchCVError::TooLong(detail) = err else {
            panic!("expected TooLong, got {err:?}")
        };
        assert_eq!(detail.field, "role");
        assert_eq!(detail.actual, 101);
    }

    #[tokio::test]
    async fn an_over_long_display_name_in_a_patch_is_rejected() {
        let err = PatchCVUseCase::new(RefusingRepository)
            .execute(
                Uuid::new_v4(),
                Uuid::new_v4(),
                PatchCVData {
                    display_name: Some("a".repeat(101)),
                    ..empty_patch()
                },
            )
            .await
            .expect_err("a 101-character display_name must be refused");

        let PatchCVError::TooLong(detail) = err else {
            panic!("expected TooLong, got {err:?}")
        };
        assert_eq!(detail.field, "display_name");
    }

    /// Only the fields the patch carries are checked. A patch that omits
    /// `role` must not be judged on the stored one — and must not be refused
    /// for a field the caller never sent.
    #[tokio::test]
    async fn a_patch_that_omits_a_field_is_not_judged_on_it() {
        let cv_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let mock_repo = MockCVRepository {
            existing_cvs: vec![CVInfo {
                updated_at: chrono::Utc::now(),
                language: "en".to_string(),
                id: cv_id,
                user_id,
                display_name: "Jane".to_string(),
                role: "Engineer".to_string(),
                bio: "Old bio".to_string(),
                photo_url: "https://example.com/p.jpg".to_string(),
                core_skills: vec![],
                educations: vec![],
                experiences: vec![],
                highlighted_projects: vec![],
                contact_info: vec![],
            }],
            should_fail_update: false,
        };

        // A long bio is legal — `bio` is a `text` column. The patch names no
        // bounded field at all, so validation has nothing to say about it.
        let patched = PatchCVUseCase::new(mock_repo)
            .execute(
                user_id,
                cv_id,
                PatchCVData {
                    bio: Some("a".repeat(10_000)),
                    ..empty_patch()
                },
            )
            .await
            .expect("a bio-only patch is valid");

        assert_eq!(patched.bio.chars().count(), 10_000);
        assert_eq!(patched.role, "Engineer");
    }

    /// 100 characters is 100 characters whatever they weigh, so a patch
    /// setting a multi-byte display name of exactly the limit goes through.
    #[tokio::test]
    async fn a_patch_with_multi_byte_characters_at_the_limit_is_accepted() {
        let cv_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let name = "é".repeat(100);
        assert_eq!(name.len(), 200, "precondition: 2 bytes per character");

        let mock_repo = MockCVRepository {
            existing_cvs: vec![CVInfo {
                updated_at: chrono::Utc::now(),
                language: "id".to_string(),
                id: cv_id,
                user_id,
                display_name: "Jane".to_string(),
                role: "Engineer".to_string(),
                bio: String::new(),
                photo_url: String::new(),
                core_skills: vec![],
                educations: vec![],
                experiences: vec![],
                highlighted_projects: vec![],
                contact_info: vec![],
            }],
            should_fail_update: false,
        };

        let patched = PatchCVUseCase::new(mock_repo)
            .execute(
                user_id,
                cv_id,
                PatchCVData {
                    display_name: Some(name.clone()),
                    ..empty_patch()
                },
            )
            .await
            .expect("100 multi-byte characters fit in varchar(100)");

        assert_eq!(patched.display_name, name);
    }
}
