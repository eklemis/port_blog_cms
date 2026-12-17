use crate::api::schemas::{ErrorResponse, SuccessResponse};
use crate::auth::adapter::incoming::web::extractors::auth::VerifiedUser;
use crate::cv::adapter::incoming::web::dto::{
    ContactDetailDto, CoreSkillDto, CvResponse, EducationDto, ExperienceDto, HighlightedProjectDto,
};
use crate::cv::application::ports::outgoing::CreateCVData;
use crate::cv::application::use_cases::create_cv::CreateCVError;
use crate::shared::api::{ApiResponse, ErrorCode};
use crate::AppState;
use actix_web::{post, web, Responder};
use serde::{Deserialize, Serialize};
use tracing::error;
use utoipa::ToSchema;

/// Request body accepted by this endpoint.
#[derive(Deserialize, Serialize, ToSchema)]
pub struct CreateCVRequest {
    /// Professional role or job title
    #[schema(example = "Senior Software Engineer")]
    pub role: String,

    /// Professional biography
    #[schema(example = "Passionate software engineer with 10+ years of experience...")]
    pub bio: String,

    /// Display name for the CV
    #[schema(example = "John Doe")]
    pub display_name: String,

    /// URL to profile photo
    #[schema(example = "https://example.com/photos/profile.jpg")]
    pub photo_url: String,

    /// Headline skills, in display order.
    pub core_skills: Vec<CoreSkillDto>,
    /// Education entries, in display order.
    pub educations: Vec<EducationDto>,
    /// Work history, in display order.
    pub experiences: Vec<ExperienceDto>,
    /// Projects featured on the CV, in display order.
    pub highlighted_projects: Vec<HighlightedProjectDto>,
    /// Contact rows. Public on a published CV.
    pub contact_info: Vec<ContactDetailDto>,

    /// The language this CV is written in, as a short code — `en`, `id`.
    ///
    /// The document's language, not the interface's. Omit it and the CV is
    /// `en`, which is what every existing row already holds.
    #[schema(example = "en")]
    pub language: Option<String>,
}

#[utoipa::path(
    post,
    path = "/api/cvs",
    tag = "cvs",
    request_body = CreateCVRequest,
    responses(
        (
            status = 201,
            description = "CV created successfully",
            body = inline(SuccessResponse<CvResponse>),
            example = json!({
                "success": true,
                "data": {
                    "id": "123e4567-e89b-12d3-a456-426614174000",
                    "user_id": "987e6543-e21b-12d3-a456-426614174000",
                    "role": "Senior Software Engineer",
                    "display_name": "John Doe",
                    "bio": "Passionate software engineer...",
                    "photo_url": "https://example.com/photos/profile.jpg",
                    "core_skills": [
                        {
                            "title": "Backend Development",
                            "description": "Expert in Rust, Python, and Node.js"
                        }
                    ],
                    "educations": [],
                    "experiences": [],
                    "highlighted_projects": [],
                    "contact_info": []
                }
            })
        ),
        (
            status = 400,
            description = "A length-bounded field is longer than its column accepts (`role` and `display_name` at 100 characters, `photo_url` at 500)",
            body = ErrorResponse
        ),
        (
            status = 401,
            description = "Not authenticated or not verified",
            body = ErrorResponse
        ),
        (
            status = 500,
            description = "Internal server error",
            body = ErrorResponse
        ),
    ),
    security(
        ("BearerAuth" = [])
    )
)]
#[post("/api/cvs")]
pub async fn create_cv_handler(
    user: VerifiedUser,
    req: web::Json<CreateCVRequest>,
    data: web::Data<AppState>,
) -> impl Responder {
    let req = req.into_inner();

    let cv_data = CreateCVData {
        language: req.language.clone(),
        role: req.role,
        bio: req.bio,
        display_name: req.display_name,
        photo_url: req.photo_url,
        core_skills: req.core_skills.into_iter().map(Into::into).collect(),
        educations: req.educations.into_iter().map(Into::into).collect(),
        experiences: req.experiences.into_iter().map(Into::into).collect(),
        highlighted_projects: req
            .highlighted_projects
            .into_iter()
            .map(Into::into)
            .collect(),
        contact_info: req.contact_info.into_iter().map(Into::into).collect(),
    };

    match data.create_cv_use_case.execute(user.user_id, cv_data).await {
        Ok(created) => ApiResponse::created(CvResponse::from(created)),

        Err(CreateCVError::TooLong(e)) => {
            ApiResponse::bad_request(ErrorCode::FieldTooLong, &e.to_string())
        }

        Err(CreateCVError::RepositoryError(e)) => {
            error!("Repository error creating CV: {}", e);
            ApiResponse::internal_error()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::adapter::outgoing::jwt::{JwtConfig, JwtTokenService};
    use crate::auth::application::ports::outgoing::token_provider::TokenProvider;
    use crate::cv::application::ports::outgoing::CreateCVData;
    use crate::cv::application::use_cases::create_cv::{CreateCVError, ICreateCVUseCase};
    use crate::cv::domain::entities::{CVInfo, Education, Experience, HighlightedProject};
    // Only the tests build wire-side contact values, so this import lives here
    // rather than at file scope.
    use crate::cv::adapter::incoming::web::dto::ContactTypeDto;
    use crate::cv::domain::validation::FieldTooLong;
    use crate::tests::support::app_state_builder::TestAppStateBuilder;
    use actix_web::{http::StatusCode, test, web, App};
    use async_trait::async_trait;
    use serde_json::Value;
    use std::sync::Arc;
    use uuid::Uuid;

    /* --------------------------------------------------
     * Mock Create CV Use Case
     * -------------------------------------------------- */

    #[derive(Clone)]
    struct MockCreateCVUseCase {
        result: Result<CVInfo, CreateCVError>,
    }

    impl MockCreateCVUseCase {
        fn success(cv: CVInfo) -> Self {
            Self { result: Ok(cv) }
        }

        fn error(err: CreateCVError) -> Self {
            Self { result: Err(err) }
        }
    }

    #[async_trait]
    impl ICreateCVUseCase for MockCreateCVUseCase {
        async fn execute(
            &self,
            _user_id: Uuid,
            _cv_data: CreateCVData,
        ) -> Result<CVInfo, CreateCVError> {
            self.result.clone()
        }
    }

    /* --------------------------------------------------
     * Helpers
     * -------------------------------------------------- */

    fn jwt_service() -> JwtTokenService {
        JwtTokenService::new(JwtConfig {
            issuer: "Lotion".to_string(),
            secret_key: "test_secret_key_for_testing_purposes_only".to_string(),
            access_token_expiry: 3600,
            refresh_token_expiry: 86400,
            verification_token_expiry: 86400,
            password_reset_expiry: 3600,
        })
    }

    fn token(user_id: Uuid, verified: bool) -> String {
        jwt_service()
            .generate_access_token(user_id, verified)
            .unwrap()
    }

    fn base_create_request() -> CreateCVRequest {
        CreateCVRequest {
            language: None,
            display_name: "John Doe".to_string(),
            role: "Software Engineer".to_string(),
            bio: "Experienced developer passionate about clean code".to_string(),
            photo_url: "https://example.com/photo.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        }
    }

    fn full_request() -> CreateCVRequest {
        CreateCVRequest {
            language: None,
            core_skills: vec![
                CoreSkillDto {
                    title: "Rust".to_string(),
                    description: "Systems programming".to_string(),
                },
                CoreSkillDto {
                    title: "Python".to_string(),
                    description: "Backend development".to_string(),
                },
            ],
            educations: vec![EducationDto {
                degree: "B.Sc. Computer Science".to_string(),
                institution: "MIT".to_string(),
                graduation_year: 2020,
            }],
            experiences: vec![ExperienceDto {
                company: "TechCorp".to_string(),
                position: "Senior Developer".to_string(),
                location: "San Francisco, CA".to_string(),
                start_date: "2020-01-01".to_string(),
                end_date: Some("2023-12-31".to_string()),
                description: "Led backend development".to_string(),
                tasks: vec!["Designed APIs".to_string(), "Mentored juniors".to_string()],
                achievements: vec!["Increased performance by 50%".to_string()],
            }],
            highlighted_projects: vec![HighlightedProjectDto {
                id: "proj-1".to_string(),
                title: "E-commerce Platform".to_string(),
                slug: "ecommerce-platform".to_string(),
                short_description: "Full-stack e-commerce solution".to_string(),
            }],
            contact_info: vec![
                ContactDetailDto {
                    contact_type: ContactTypeDto::PhoneNumber,
                    title: "Mobile".to_string(),
                    content: "+1234567890".to_string(),
                },
                ContactDetailDto {
                    contact_type: ContactTypeDto::WebPage,
                    title: "LinkedIn".to_string(),
                    content: "https://linkedin.com/in/johndoe".to_string(),
                },
            ],
            ..base_create_request()
        }
    }

    fn full_cv(user_id: Uuid) -> CVInfo {
        CVInfo {
            updated_at: chrono::Utc::now(),
            language: "en".to_string(),
            id: Uuid::new_v4(),
            user_id,
            display_name: "John Doe".to_string(),
            role: "Software Engineer".to_string(),
            bio: "Experienced developer passionate about clean code".to_string(),
            photo_url: "https://example.com/photo.jpg".to_string(),
            core_skills: full_request()
                .core_skills
                .into_iter()
                .map(Into::into)
                .collect(),
            educations: vec![Education {
                degree: "B.Sc. Computer Science".to_string(),
                institution: "MIT".to_string(),
                graduation_year: 2020,
            }],
            experiences: vec![Experience {
                company: "TechCorp".to_string(),
                position: "Senior Developer".to_string(),
                location: "San Francisco, CA".to_string(),
                start_date: "2020-01-01".to_string(),
                end_date: Some("2023-12-31".to_string()),
                description: "Led backend development".to_string(),
                tasks: vec!["Designed APIs".to_string(), "Mentored juniors".to_string()],
                achievements: vec!["Increased performance by 50%".to_string()],
            }],
            highlighted_projects: vec![HighlightedProject {
                id: "proj-1".to_string(),
                title: "E-commerce Platform".to_string(),
                slug: "ecommerce-platform".to_string(),
                short_description: "Full-stack e-commerce solution".to_string(),
            }],
            contact_info: full_request()
                .contact_info
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }

    /* --------------------------------------------------
     * Success Cases
     * -------------------------------------------------- */

    #[actix_web::test]
    async fn test_create_cv_success() {
        let user_id = Uuid::new_v4();

        let app_state = TestAppStateBuilder::default()
            .with_create_cv(MockCreateCVUseCase::success(full_cv(user_id)))
            .build();

        let jwt_service = jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service);

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(create_cv_handler),
        )
        .await;

        let req = test::TestRequest::post()
            .uri("/api/cvs")
            .insert_header(("Authorization", format!("Bearer {}", token(user_id, true))))
            .set_json(full_request())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::CREATED);

        let body: Value = test::read_body_json(resp).await;

        // Read back as the response DTO, not the domain type. The two spell
        // `contact_type` differently on purpose — the wire is snake_case, the
        // stored document keeps the PascalCase the database already holds —
        // and deserialising a response into the domain type only ever worked
        // because those spellings used to coincide.
        let cv: CvResponse = serde_json::from_value(body["data"].clone()).unwrap();

        assert_eq!(cv.user_id, user_id);
        assert_eq!(cv.core_skills.len(), 2);
        assert_eq!(cv.contact_info.len(), 2);
        assert_eq!(
            body["data"]["contact_info"][0]["contact_type"],
            "phone_number"
        );
    }

    /* --------------------------------------------------
     * Error & Auth Cases (unchanged behavior)
     * -------------------------------------------------- */

    #[actix_web::test]
    async fn test_create_cv_repository_error() {
        let user_id = Uuid::new_v4();

        let app_state = TestAppStateBuilder::default()
            .with_create_cv(MockCreateCVUseCase::error(CreateCVError::RepositoryError(
                "Database connection failed".to_string(),
            )))
            .build();

        let jwt_service = jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service);

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(create_cv_handler),
        )
        .await;

        let req = test::TestRequest::post()
            .uri("/api/cvs")
            .insert_header(("Authorization", format!("Bearer {}", token(user_id, true))))
            .set_json(base_create_request())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[actix_web::test]
    async fn test_create_cv_unverified_user() {
        let user_id = Uuid::new_v4();

        let app_state = TestAppStateBuilder::default()
            .with_create_cv(MockCreateCVUseCase::success(full_cv(user_id)))
            .build();

        let jwt_service = jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service);

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(create_cv_handler),
        )
        .await;

        let req = test::TestRequest::post()
            .uri("/api/cvs")
            .insert_header(("Authorization", format!("Bearer {}", token(user_id, false))))
            .set_json(base_create_request())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }

    /// Same guard as on PUT and PATCH: a length violation is a 400 naming the
    /// field, not the 500 Postgres's column error used to produce.
    #[actix_web::test]
    async fn test_create_cv_field_too_long_is_a_400() {
        let user_id = Uuid::new_v4();

        let app_state = TestAppStateBuilder::default()
            .with_create_cv(MockCreateCVUseCase::error(CreateCVError::TooLong(
                FieldTooLong {
                    field: "display_name",
                    max: 100,
                    actual: 240,
                },
            )))
            .build();

        let jwt_service = jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service);

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(create_cv_handler),
        )
        .await;

        let req = test::TestRequest::post()
            .uri("/api/cvs")
            .insert_header(("Authorization", format!("Bearer {}", token(user_id, true))))
            .set_json(base_create_request())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

        let body: Value = test::read_body_json(resp).await;
        assert_eq!(body["success"], false);
        assert_eq!(body["error"]["code"], "FIELD_TOO_LONG");
        assert_eq!(
            body["error"]["message"],
            "display_name must be at most 100 characters, got 240"
        );
    }
}
