use crate::cv::application::ports::outgoing::{CVRepository, CVRepositoryError, CreateCVData};
use crate::cv::domain::entities::CVInfo;
use crate::cv::domain::validation::FieldTooLong;
use async_trait::async_trait;
use std::fmt;
use uuid::Uuid;

/// Why creating a CV failed.
#[derive(Debug, Clone)]
pub enum CreateCVError {
    /// A length-bounded field was longer than its column allows.
    TooLong(FieldTooLong),
    /// The store could not be reached, or the write failed.
    RepositoryError(String),
}

impl fmt::Display for CreateCVError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CreateCVError::TooLong(e) => write!(f, "{}", e),
            CreateCVError::RepositoryError(msg) => {
                write!(f, "repository error: {}", msg)
            }
        }
    }
}

/// An interface for the create CV use case
#[async_trait]
pub trait ICreateCVUseCase: Send + Sync {
    /// Creates the CV and returns it as stored.
    async fn execute(&self, user_id: Uuid, cv_data: CreateCVData) -> Result<CVInfo, CreateCVError>;
}

/// Concrete implementation of the create CV use case
pub struct CreateCVUseCase<R>
where
    R: CVRepository,
{
    cv_repository: R,
}

impl<R> CreateCVUseCase<R>
where
    R: CVRepository,
{
    /// Builds the use case from its repository port.
    pub fn new(cv_repository: R) -> Self {
        Self { cv_repository }
    }
}

#[async_trait]
impl<R> ICreateCVUseCase for CreateCVUseCase<R>
where
    R: CVRepository + Sync + Send,
{
    async fn execute(&self, user_id: Uuid, cv_data: CreateCVData) -> Result<CVInfo, CreateCVError> {
        // Before the repository, so an over-long field is a 400 the caller can
        // act on rather than a constraint violation surfacing as a 500.
        cv_data.check_lengths().map_err(CreateCVError::TooLong)?;

        self.cv_repository
            .create_cv(user_id, cv_data)
            .await
            .map_err(|e| match e {
                CVRepositoryError::DatabaseError(msg) => CreateCVError::RepositoryError(msg),
                _ => CreateCVError::RepositoryError("Unknown repo error".to_string()),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cv::application::ports::outgoing::{CVRepository, CVRepositoryError, UpdateCVData};
    use crate::cv::domain::entities::{CVInfo, CoreSkill};
    use async_trait::async_trait;
    use uuid::Uuid;

    // ========================================================================
    // Mock Implementations
    // ========================================================================

    #[derive(Clone)]
    struct MockCVRepository {
        create_result: Result<CVInfo, CVRepositoryError>,
        fetch_by_user_result: Result<Vec<CVInfo>, CVRepositoryError>,
    }

    impl MockCVRepository {
        fn new() -> Self {
            Self {
                create_result: Ok(Self::default_cv_info()),
                fetch_by_user_result: Ok(vec![]),
            }
        }

        fn with_create_error(mut self, error: CVRepositoryError) -> Self {
            self.create_result = Err(error);
            self
        }

        fn default_cv_info() -> CVInfo {
            CVInfo {
                updated_at: chrono::Utc::now(),
                language: "en".to_string(),
                id: Uuid::new_v4(),
                user_id: Uuid::new_v4(),
                display_name: "Test User".to_string(),
                role: "Software Engineer".to_string(),
                bio: "Test bio".to_string(),
                photo_url: "https://example.com/photo.jpg".to_string(),
                core_skills: vec![],
                educations: vec![],
                experiences: vec![],
                highlighted_projects: vec![],
                contact_info: vec![],
            }
        }
    }

    #[async_trait]
    impl CVRepository for MockCVRepository {
        async fn fetch_cv_by_user_id(
            &self,
            _user_id: Uuid,
        ) -> Result<Vec<CVInfo>, CVRepositoryError> {
            self.fetch_by_user_result.clone()
        }

        async fn fetch_cv_by_id(&self, _cv_id: Uuid) -> Result<Option<CVInfo>, CVRepositoryError> {
            Ok(None)
        }

        async fn create_cv(
            &self,
            user_id: Uuid,
            cv_data: CreateCVData,
        ) -> Result<CVInfo, CVRepositoryError> {
            match &self.create_result {
                Ok(_) => Ok(CVInfo {
                    updated_at: chrono::Utc::now(),
                    language: "en".to_string(),
                    id: Uuid::new_v4(),
                    user_id,
                    display_name: cv_data.display_name,
                    role: cv_data.role,
                    bio: cv_data.bio,
                    photo_url: cv_data.photo_url,
                    core_skills: cv_data.core_skills,
                    educations: cv_data.educations,
                    experiences: cv_data.experiences,
                    highlighted_projects: cv_data.highlighted_projects,
                    contact_info: cv_data.contact_info,
                }),
                Err(e) => Err(e.clone()),
            }
        }

        async fn update_cv(
            &self,
            _user_id: Uuid,
            _cv_data: UpdateCVData,
        ) -> Result<CVInfo, CVRepositoryError> {
            unimplemented!()
        }
    }

    // ========================================================================
    // Helper Functions
    // ========================================================================

    fn create_valid_cv_data() -> CreateCVData {
        CreateCVData {
            language: Some("en".to_string()),
            display_name: "John Doe".to_string(),
            role: "Software Engineer".to_string(),
            bio: "Experienced software engineer with passion for clean code".to_string(),
            photo_url: "https://example.com/photo.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        }
    }

    fn create_use_case() -> CreateCVUseCase<MockCVRepository> {
        CreateCVUseCase::new(MockCVRepository::new())
    }

    // ========================================================================
    // Success Cases
    // ========================================================================

    #[tokio::test]
    async fn test_create_cv_success() {
        let use_case = create_use_case();
        let user_id = Uuid::new_v4();
        let cv_data = create_valid_cv_data();

        let result = use_case.execute(user_id, cv_data.clone()).await;

        assert!(result.is_ok());
        let created_cv = result.unwrap();
        assert_eq!(created_cv.display_name, cv_data.display_name);
        assert_eq!(created_cv.role, cv_data.role);
        assert_eq!(created_cv.bio, cv_data.bio);
        assert_eq!(created_cv.photo_url, cv_data.photo_url);
        assert_eq!(created_cv.user_id, user_id);
    }

    #[tokio::test]
    async fn test_create_cv_with_all_fields_populated() {
        let use_case = create_use_case();
        let user_id = Uuid::new_v4();

        let core_skills = vec![
            CoreSkill {
                title: "Rust".to_string(),
                description: "Systems programming language with focus on safety and performance"
                    .to_string(),
            },
            CoreSkill {
                title: "Python".to_string(),
                description: "High-level programming language for rapid development".to_string(),
            },
        ];

        let cv_data = CreateCVData {
            language: Some("en".to_string()),
            display_name: "Jane Smith".to_string(),
            role: "Senior Developer".to_string(),
            bio: "10 years of experience in web development".to_string(),
            photo_url: "https://example.com/jane.jpg".to_string(),
            core_skills: core_skills.clone(),
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        let result = use_case.execute(user_id, cv_data.clone()).await;

        assert!(result.is_ok());
        let created_cv = result.unwrap();
        assert_eq!(created_cv.core_skills.len(), 2);
        assert_eq!(created_cv.core_skills[0].title, "Rust");
        assert_eq!(
            created_cv.core_skills[0].description,
            "Systems programming language with focus on safety and performance"
        );
        assert_eq!(created_cv.core_skills[1].title, "Python");
    }

    #[tokio::test]
    async fn test_create_cv_with_minimal_data() {
        let use_case = create_use_case();
        let user_id = Uuid::new_v4();

        let cv_data = CreateCVData {
            language: Some("en".to_string()),
            display_name: "Min User".to_string(),
            role: "Developer".to_string(),
            bio: "".to_string(),
            photo_url: "".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        let result = use_case.execute(user_id, cv_data).await;

        assert!(result.is_ok());
        let created_cv = result.unwrap();
        assert_eq!(created_cv.display_name, "Min User");
        assert_eq!(created_cv.bio, "");
    }

    // ========================================================================
    // Repository Error Cases
    // ========================================================================

    #[tokio::test]
    async fn test_create_cv_database_error() {
        let repository = MockCVRepository::new().with_create_error(
            CVRepositoryError::DatabaseError("DB insert failed".to_string()),
        );

        let use_case = CreateCVUseCase::new(repository);
        let user_id = Uuid::new_v4();
        let cv_data = create_valid_cv_data();

        let result = use_case.execute(user_id, cv_data).await;

        let CreateCVError::RepositoryError(msg) = result.expect_err("Expected error, got Ok")
        else {
            panic!("expected a repository error")
        };

        assert_eq!(msg, "DB insert failed");
    }

    #[tokio::test]
    async fn test_create_cv_not_found_error() {
        let repository = MockCVRepository::new().with_create_error(CVRepositoryError::NotFound);

        let use_case = CreateCVUseCase::new(repository);
        let user_id = Uuid::new_v4();
        let cv_data = create_valid_cv_data();

        let result = use_case.execute(user_id, cv_data).await;

        let CreateCVError::RepositoryError(msg) = result.expect_err("Expected error, got Ok")
        else {
            panic!("expected a repository error")
        };

        assert_eq!(msg, "Unknown repo error");
    }

    #[tokio::test]
    async fn test_create_cv_connection_error() {
        let repository = MockCVRepository::new().with_create_error(
            CVRepositoryError::DatabaseError("Connection timeout".to_string()),
        );

        let use_case = CreateCVUseCase::new(repository);
        let user_id = Uuid::new_v4();
        let cv_data = create_valid_cv_data();

        let result = use_case.execute(user_id, cv_data).await;

        let CreateCVError::RepositoryError(msg) = result.expect_err("Expected error, got Ok")
        else {
            panic!("expected a repository error")
        };

        assert_eq!(msg, "Connection timeout");
    }

    // ========================================================================
    // Edge Cases
    // ========================================================================

    #[tokio::test]
    async fn test_create_cv_preserves_user_id() {
        let use_case = create_use_case();
        let user_id = Uuid::new_v4();
        let cv_data = create_valid_cv_data();

        let result = use_case.execute(user_id, cv_data).await;

        assert!(result.is_ok());
        let created_cv = result.unwrap();
        assert_eq!(created_cv.user_id, user_id);
    }

    #[tokio::test]
    async fn test_create_cv_generates_unique_id() {
        let use_case = create_use_case();
        let user_id = Uuid::new_v4();
        let cv_data = create_valid_cv_data();

        let result1 = use_case.execute(user_id, cv_data.clone()).await;
        let result2 = use_case.execute(user_id, cv_data).await;

        assert!(result1.is_ok());
        assert!(result2.is_ok());

        let cv1 = result1.unwrap();
        let cv2 = result2.unwrap();

        // Each CV should have a unique ID
        assert_ne!(cv1.id, cv2.id);
    }

    #[tokio::test]
    async fn test_create_cv_with_long_bio() {
        let use_case = create_use_case();
        let user_id = Uuid::new_v4();

        let long_bio = "a".repeat(5000);
        let cv_data = CreateCVData {
            language: Some("en".to_string()),
            display_name: "Test User".to_string(),
            role: "Developer".to_string(),
            bio: long_bio.clone(),
            photo_url: "https://example.com/photo.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        let result = use_case.execute(user_id, cv_data).await;

        assert!(result.is_ok());
        let created_cv = result.unwrap();
        assert_eq!(created_cv.bio, long_bio);
    }

    #[tokio::test]
    async fn test_create_cv_with_special_characters_in_name() {
        let use_case = create_use_case();
        let user_id = Uuid::new_v4();

        let cv_data = CreateCVData {
            language: Some("en".to_string()),
            display_name: "José María O'Brien-Smith".to_string(),
            role: "Software Engineer".to_string(),
            bio: "Developer with international experience".to_string(),
            photo_url: "https://example.com/photo.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        let result = use_case.execute(user_id, cv_data.clone()).await;

        assert!(result.is_ok());
        let created_cv = result.unwrap();
        assert_eq!(created_cv.display_name, cv_data.display_name);
    }

    // ========================================================================
    // Error Type Tests
    // ========================================================================

    #[test]
    fn test_error_display() {
        let error = CreateCVError::RepositoryError("Test error".to_string());
        let display = format!("{}", error);
        assert!(!display.is_empty());
        assert!(display.contains("Test error"));
    }

    #[test]
    fn test_error_debug() {
        let error = CreateCVError::RepositoryError("Debug test".to_string());
        let debug = format!("{:?}", error);
        assert!(!debug.is_empty());
    }

    // ========================================================================
    // Integration Tests
    // ========================================================================

    #[tokio::test]
    async fn test_multiple_cv_creation_for_same_user() {
        let use_case = create_use_case();
        let user_id = Uuid::new_v4();

        let cv_data1 = CreateCVData {
            language: Some("en".to_string()),
            display_name: "First CV".to_string(),
            role: "Junior Developer".to_string(),
            bio: "First version".to_string(),
            photo_url: "https://example.com/photo1.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        let cv_data2 = CreateCVData {
            language: Some("en".to_string()),
            display_name: "Second CV".to_string(),
            role: "Senior Developer".to_string(),
            bio: "Second version".to_string(),
            photo_url: "https://example.com/photo2.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        let result1 = use_case.execute(user_id, cv_data1).await;
        let result2 = use_case.execute(user_id, cv_data2).await;

        assert!(result1.is_ok());
        assert!(result2.is_ok());

        let cv1 = result1.unwrap();
        let cv2 = result2.unwrap();

        assert_eq!(cv1.user_id, user_id);
        assert_eq!(cv2.user_id, user_id);
        assert_ne!(cv1.id, cv2.id);
        assert_eq!(cv1.role, "Junior Developer");
        assert_eq!(cv2.role, "Senior Developer");
    }

    #[tokio::test]
    async fn test_create_cv_different_users() {
        let use_case = create_use_case();
        let user_id1 = Uuid::new_v4();
        let user_id2 = Uuid::new_v4();
        let cv_data = create_valid_cv_data();

        let result1 = use_case.execute(user_id1, cv_data.clone()).await;
        let result2 = use_case.execute(user_id2, cv_data).await;

        assert!(result1.is_ok());
        assert!(result2.is_ok());

        let cv1 = result1.unwrap();
        let cv2 = result2.unwrap();

        assert_eq!(cv1.user_id, user_id1);
        assert_eq!(cv2.user_id, user_id2);
        assert_ne!(cv1.user_id, cv2.user_id);
    }

    // ========================================================================
    // Length validation
    //
    // `resumes` bounds `role` and `display_name` at varchar(100) and
    // `photo_url` at varchar(500). Before these checks existed, an over-long
    // value reached Postgres, which refused it with `value too long for type
    // character varying(100)` — logged as a repository error and returned to
    // the caller as a 500 naming no field at all.
    // ========================================================================

    /// A repository that fails the test if it is written to. The point of
    /// validating in the use case is that the write never happens, so the
    /// strongest assertion available is that this is never reached.
    struct RefusingRepository;

    #[async_trait]
    impl CVRepository for RefusingRepository {
        async fn fetch_cv_by_user_id(
            &self,
            _user_id: Uuid,
        ) -> Result<Vec<CVInfo>, CVRepositoryError> {
            Ok(vec![])
        }

        async fn fetch_cv_by_id(&self, _cv_id: Uuid) -> Result<Option<CVInfo>, CVRepositoryError> {
            Ok(None)
        }

        async fn create_cv(
            &self,
            _user_id: Uuid,
            _cv_data: CreateCVData,
        ) -> Result<CVInfo, CVRepositoryError> {
            unreachable!("validation should have rejected the CV before the repository")
        }

        async fn update_cv(
            &self,
            _user_id: Uuid,
            _cv_data: UpdateCVData,
        ) -> Result<CVInfo, CVRepositoryError> {
            unreachable!("validation should have rejected the CV before the repository")
        }
    }

    #[tokio::test]
    async fn an_over_long_role_is_rejected_without_touching_the_repository() {
        let use_case = CreateCVUseCase::new(RefusingRepository);

        let cv_data = CreateCVData {
            role: "a".repeat(101),
            ..create_valid_cv_data()
        };

        let err = use_case
            .execute(Uuid::new_v4(), cv_data)
            .await
            .expect_err("a 101-character role must be refused");

        let CreateCVError::TooLong(detail) = err else {
            panic!("expected TooLong, got {err:?}")
        };
        assert_eq!(detail.field, "role");
        assert_eq!(detail.max, 100);
        assert_eq!(detail.actual, 101);
    }

    #[tokio::test]
    async fn an_over_long_display_name_is_rejected() {
        let use_case = CreateCVUseCase::new(RefusingRepository);

        let cv_data = CreateCVData {
            display_name: "a".repeat(101),
            ..create_valid_cv_data()
        };

        let err = use_case
            .execute(Uuid::new_v4(), cv_data)
            .await
            .expect_err("a 101-character display_name must be refused");

        let CreateCVError::TooLong(detail) = err else {
            panic!("expected TooLong, got {err:?}")
        };
        assert_eq!(detail.field, "display_name");
    }

    #[tokio::test]
    async fn an_over_long_photo_url_is_rejected() {
        let use_case = CreateCVUseCase::new(RefusingRepository);

        let cv_data = CreateCVData {
            photo_url: format!("https://example.com/{}.jpg", "a".repeat(500)),
            ..create_valid_cv_data()
        };

        let err = use_case
            .execute(Uuid::new_v4(), cv_data)
            .await
            .expect_err("a photo_url over 500 characters must be refused");

        let CreateCVError::TooLong(detail) = err else {
            panic!("expected TooLong, got {err:?}")
        };
        assert_eq!(detail.field, "photo_url");
        assert_eq!(detail.max, 500);
    }

    /// The boundary belongs to the column, so a value of exactly the limit has
    /// to go through. A check that rejected it would refuse input Postgres
    /// stores without complaint.
    #[tokio::test]
    async fn fields_of_exactly_the_limit_are_stored() {
        let use_case = create_use_case();

        let cv_data = CreateCVData {
            role: "a".repeat(100),
            display_name: "b".repeat(100),
            photo_url: "c".repeat(500),
            ..create_valid_cv_data()
        };

        let created = use_case
            .execute(Uuid::new_v4(), cv_data)
            .await
            .expect("exactly-at-the-limit fields are valid");

        assert_eq!(created.role.chars().count(), 100);
        assert_eq!(created.display_name.chars().count(), 100);
        assert_eq!(created.photo_url.chars().count(), 500);
    }

    /// `bio` is a `text` column with no bound, and the long-bio test above
    /// already relies on that. Validation must not have quietly capped it.
    #[tokio::test]
    async fn bio_remains_unbounded() {
        let use_case = create_use_case();

        let cv_data = CreateCVData {
            bio: "a".repeat(50_000),
            ..create_valid_cv_data()
        };

        let created = use_case
            .execute(Uuid::new_v4(), cv_data)
            .await
            .expect("bio has no length limit");

        assert_eq!(created.bio.chars().count(), 50_000);
    }

    /// Postgres counts `varchar(100)` in characters. A byte-length check would
    /// refuse this — 100 characters, 300 bytes — even though the column holds
    /// it, which would break exactly the non-English CVs this product exists
    /// to support.
    #[tokio::test]
    async fn a_hundred_multi_byte_characters_are_accepted() {
        let use_case = create_use_case();

        let name = "本".repeat(100);
        assert_eq!(name.len(), 300, "precondition: 3 bytes per character");

        let cv_data = CreateCVData {
            display_name: name.clone(),
            ..create_valid_cv_data()
        };

        let created = use_case
            .execute(Uuid::new_v4(), cv_data)
            .await
            .expect("100 characters is 100 characters whatever they weigh");

        assert_eq!(created.display_name, name);
    }
}
