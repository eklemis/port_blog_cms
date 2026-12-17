use crate::cv::application::ports::outgoing::{CVRepository, CVRepositoryError, UpdateCVData};
use crate::cv::domain::entities::CVInfo;
use crate::cv::domain::validation::FieldTooLong;
use async_trait::async_trait;
use uuid::Uuid;

/// Why a full replacement failed.
#[derive(Debug, Clone)]
pub enum UpdateCVError {
    /// A length-bounded field was longer than its column allows.
    TooLong(FieldTooLong),
    /// No CV matched the id.
    CVNotFound,
    /// The store could not be reached, or the write failed.
    RepositoryError(String),
}

/// Replaces a CV's contents wholesale. Contrast
/// [`IPatchCVUseCase`](super::patch_cv::IPatchCVUseCase), which is partial.
#[async_trait]
pub trait IUpdateCVUseCase: Send + Sync {
    /// Replaces the CV and returns it as stored.
    async fn execute(
        &self,
        user_id: Uuid,
        cv_id: Uuid,
        data: UpdateCVData,
    ) -> Result<CVInfo, UpdateCVError>;
}

/// The default implementation, generic over the repository port.
#[derive(Debug, Clone)]
pub struct UpdateCVUseCase<R: CVRepository> {
    repository: R,
}

impl<R: CVRepository> UpdateCVUseCase<R> {
    /// Builds the use case from its repository port.
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

#[async_trait::async_trait]
impl<R> IUpdateCVUseCase for UpdateCVUseCase<R>
where
    R: CVRepository + Send + Sync,
{
    /// Replaces the CV and returns it as stored.
    async fn execute(
        &self,
        user_id: Uuid,
        cv_id: Uuid,
        cv_data: UpdateCVData,
    ) -> Result<CVInfo, UpdateCVError> {
        // 0️⃣ Reject an over-long field before anything else, so a malformed
        // body answers the same way whether or not the id exists — and so the
        // write never reaches Postgres to be refused by the column.
        cv_data.check_lengths().map_err(UpdateCVError::TooLong)?;

        // 1️⃣ Fetch CV by ID
        let cv = self
            .repository
            .fetch_cv_by_id(cv_id)
            .await
            .map_err(|err| match err {
                CVRepositoryError::DatabaseError(msg) => UpdateCVError::RepositoryError(msg),
                _ => UpdateCVError::RepositoryError("Unknown repository error".to_string()),
            })?;

        let cv = match cv {
            Some(cv) => cv,
            None => return Err(UpdateCVError::CVNotFound),
        };

        // 2️⃣ Enforce ownership
        if cv.user_id != user_id {
            // Do NOT leak existence of CVs belonging to other users
            return Err(UpdateCVError::CVNotFound);
        }

        // 3️⃣ Perform update
        self.repository
            .update_cv(cv_id, cv_data)
            .await
            .map_err(|err| match err {
                CVRepositoryError::NotFound => UpdateCVError::CVNotFound,
                CVRepositoryError::DatabaseError(msg) => UpdateCVError::RepositoryError(msg),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cv::application::ports::outgoing::{CVRepository, CVRepositoryError, CreateCVData};
    use crate::cv::domain::entities::CVInfo;
    use async_trait::async_trait;
    use tokio;
    use uuid::Uuid;

    // Define a simple mock repository for update tests.
    #[derive(Default)]
    struct MockCVRepository {
        pub existing_cvs: Vec<CVInfo>,
        pub should_fail_update: bool,
        pub should_fail_create: bool,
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
                // As the repository does: set only when supplied, so a full
                // update that omits it keeps the CV's own language.
                language: cv_data
                    .language
                    .clone()
                    .unwrap_or_else(|| existing.language.clone()),
                id: existing.id,
                user_id: existing.user_id,
                // As `cv_repo_postgres::update_cv` does: a full replacement
                // writes the supplied display name. The mock used to keep the
                // stored one, which made any assertion about it vacuous.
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
            if self.should_fail_create {
                return Err(CVRepositoryError::DatabaseError(
                    "Create failed".to_string(),
                ));
            }

            unimplemented!("Create is not used in UpdateCV tests")
        }
    }

    #[tokio::test]
    async fn test_update_cv_success() {
        // Arrange: an existing CV is present with a known ID
        let cv_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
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
            existing_cvs: vec![existing_cv.clone()],
            should_fail_update: false,
            should_fail_create: false,
        };
        let use_case = UpdateCVUseCase::new(mock_repo);

        // Create UpdateCVData (no id field)
        let update_data = UpdateCVData {
            language: Some("en".to_string()),
            role: "Senior Software Engineer".to_string(), // Can also update role
            display_name: "Robinson Bright".to_string(),
            bio: "Updated bio".to_string(),
            photo_url: "https://example.com/new.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        // Act - pass the CV ID (not user ID) and UpdateCVData
        let result = use_case.execute(user_id, cv_id, update_data).await;

        // Assert
        assert!(result.is_ok());
        let updated_cv = result.unwrap();
        assert_eq!(updated_cv.id, cv_id); // ID should remain the same
        assert_eq!(updated_cv.bio, "Updated bio");
        assert_eq!(updated_cv.role, "Senior Software Engineer");
        assert_eq!(updated_cv.photo_url, "https://example.com/new.jpg");
    }

    #[tokio::test]
    async fn test_update_cv_not_found() {
        // Arrange
        let user_id = Uuid::new_v4();
        let cv_id = Uuid::new_v4();

        // No existing CVs in repository
        let mock_repo = MockCVRepository {
            existing_cvs: vec![],
            should_fail_update: false,
            should_fail_create: false,
        };

        let use_case = UpdateCVUseCase::new(mock_repo);

        let update_data = UpdateCVData {
            language: Some("en".to_string()),
            role: "Senior Software Engineer".to_string(), // Can also update role
            display_name: "Robinson Bright".to_string(),
            bio: "Updated bio".to_string(),
            photo_url: "https://example.com/new.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        // Act
        let result = use_case.execute(user_id, cv_id, update_data).await;

        // Assert
        match result {
            Err(UpdateCVError::CVNotFound) => (),
            other => panic!("Expected CVNotFound error, got {:?}", other),
        }
    }

    #[tokio::test]
    async fn test_update_cv_db_error() {
        // Arrange
        let user_id = Uuid::new_v4();
        let cv_id = Uuid::new_v4();

        // Existing CV belongs to the user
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
            should_fail_update: true, // force DB error
            should_fail_create: false,
        };

        let use_case = UpdateCVUseCase::new(mock_repo);

        let update_data = UpdateCVData {
            language: Some("en".to_string()),
            role: "Senior Software Engineer".to_string(), // Can also update role
            display_name: "Robinson Bright".to_string(),
            bio: "Updated bio".to_string(),
            photo_url: "https://example.com/new.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        // Act
        let result = use_case.execute(user_id, cv_id, update_data).await;

        // Assert
        match result {
            Err(UpdateCVError::RepositoryError(msg)) => {
                assert_eq!(msg, "Update failed");
            }
            other => panic!("Expected RepositoryError, got {:?}", other),
        }
    }

    // ========================================================================
    // Length validation
    // ========================================================================

    /// A repository that fails the test if it is read from or written to.
    /// Validation runs before the fetch, so neither should be reached.
    #[derive(Default)]
    struct RefusingRepository;

    #[async_trait]
    impl CVRepository for RefusingRepository {
        async fn fetch_cv_by_user_id(
            &self,
            _user_id: Uuid,
        ) -> Result<Vec<CVInfo>, CVRepositoryError> {
            unreachable!("validation should have rejected the body before any read")
        }

        async fn fetch_cv_by_id(&self, _cv_id: Uuid) -> Result<Option<CVInfo>, CVRepositoryError> {
            unreachable!("validation should have rejected the body before any read")
        }

        async fn update_cv(
            &self,
            _cv_id: Uuid,
            _cv_data: UpdateCVData,
        ) -> Result<CVInfo, CVRepositoryError> {
            unreachable!("validation should have rejected the body before the write")
        }

        async fn create_cv(
            &self,
            _user_id: Uuid,
            _cv_data: CreateCVData,
        ) -> Result<CVInfo, CVRepositoryError> {
            unreachable!("create is not used in UpdateCV tests")
        }
    }

    fn valid_update_data() -> UpdateCVData {
        UpdateCVData {
            language: Some("en".to_string()),
            bio: "A bio".to_string(),
            role: "Engineer".to_string(),
            display_name: "Jane Doe".to_string(),
            photo_url: "https://example.com/p.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        }
    }

    /// Checked before the CV is even fetched, so a malformed body answers the
    /// same way whether or not the id exists. Previously this reached Postgres
    /// and came back as a 500.
    #[tokio::test]
    async fn an_over_long_role_is_rejected_before_the_cv_is_read() {
        let use_case = UpdateCVUseCase::new(RefusingRepository);

        let data = UpdateCVData {
            role: "a".repeat(101),
            ..valid_update_data()
        };

        let err = use_case
            .execute(Uuid::new_v4(), Uuid::new_v4(), data)
            .await
            .expect_err("a 101-character role must be refused");

        let UpdateCVError::TooLong(detail) = err else {
            panic!("expected TooLong, got {err:?}")
        };
        assert_eq!(detail.field, "role");
    }

    #[tokio::test]
    async fn an_over_long_photo_url_is_rejected_before_the_cv_is_read() {
        let use_case = UpdateCVUseCase::new(RefusingRepository);

        let data = UpdateCVData {
            photo_url: "a".repeat(501),
            ..valid_update_data()
        };

        let err = use_case
            .execute(Uuid::new_v4(), Uuid::new_v4(), data)
            .await
            .expect_err("a 501-character photo_url must be refused");

        let UpdateCVError::TooLong(detail) = err else {
            panic!("expected TooLong, got {err:?}")
        };
        assert_eq!(detail.field, "photo_url");
        assert_eq!(detail.max, 500);
    }

    /// Validation must not have swallowed the ownership rule: a valid body
    /// against somebody else's CV is still a 404, not a 400.
    #[tokio::test]
    async fn a_valid_body_still_goes_through_to_the_ownership_check() {
        let cv_id = Uuid::new_v4();
        let owner = Uuid::new_v4();
        let stranger = Uuid::new_v4();

        let mock_repo = MockCVRepository {
            existing_cvs: vec![CVInfo {
                updated_at: chrono::Utc::now(),
                language: "en".to_string(),
                id: cv_id,
                user_id: owner,
                display_name: "Owner".to_string(),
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
            should_fail_create: false,
        };

        let err = UpdateCVUseCase::new(mock_repo)
            .execute(stranger, cv_id, valid_update_data())
            .await
            .expect_err("a stranger may not replace this CV");

        assert!(
            matches!(err, UpdateCVError::CVNotFound),
            "expected CVNotFound, got {err:?}"
        );
    }
}
