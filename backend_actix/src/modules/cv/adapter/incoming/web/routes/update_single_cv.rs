use crate::api::schemas::{ErrorResponse, SuccessResponse};
use crate::auth::adapter::incoming::web::extractors::auth::VerifiedUser;
use crate::cv::adapter::incoming::web::dto::{
    ContactDetailDto, CoreSkillDto, CvResponse, EducationDto, ExperienceDto, HighlightedProjectDto,
};
use crate::cv::application::ports::outgoing::UpdateCVData;
use crate::cv::application::use_cases::update_cv::UpdateCVError;
use crate::shared::api::{ApiResponse, ErrorCode};
use crate::AppState;
use actix_web::{put, web, Responder};
use serde::{Deserialize, Serialize};
use tracing::error;
use utoipa::ToSchema;
use uuid::Uuid;

/// Full replacement body for a CV.
#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct UpdateCVRequest {
    /// Free-form introduction.
    pub bio: String,
    /// Job title shown under the display name.
    pub role: String,
    /// Portrait image. Empty when unset.
    pub photo_url: String,
    /// Name shown on the CV.
    pub display_name: String,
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
    /// Omitted on a full update leaves the language alone rather than resetting
    /// it: a client written before this field existed sends every other field,
    /// and would otherwise silently re-label an Indonesian CV as English.
    #[schema(example = "en")]
    pub language: Option<String>,
}

/// Replace a CV
///
/// Full replacement: every field in the body overwrites the stored CV, and
/// collections are replaced wholesale rather than merged. Use PATCH to change
/// a subset of fields.
#[utoipa::path(
    put,
    path = "/api/cvs/{cv_id}",
    tag = "cvs",
    params(
        ("cv_id" = Uuid, Path, description = "Identifier of the CV to replace")
    ),
    request_body = UpdateCVRequest,
    responses(
        (
            status = 200,
            description = "CV replaced successfully",
            body = inline(SuccessResponse<CvResponse>)
        ),
        (
            status = 400,
            description = "Malformed request body, or a length-bounded field longer than its column accepts (`role` and `display_name` at 100 characters, `photo_url` at 500)",
            body = ErrorResponse
        ),
        (status = 401, description = "Not authenticated", body = ErrorResponse),
        (status = 403, description = "Email not verified", body = ErrorResponse),
        (
            status = 404,
            description = "CV not found",
            body = ErrorResponse,
            example = json!({
                "success": false,
                "error": { "code": "CV_NOT_FOUND", "message": "CV not found" }
            })
        ),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    security(("BearerAuth" = []))
)]
#[put("/api/cvs/{cv_id}")]
pub async fn update_cv_handler(
    user: VerifiedUser,
    path: web::Path<Uuid>,
    req: web::Json<UpdateCVRequest>,
    data: web::Data<AppState>,
) -> impl Responder {
    let cv_id = path.into_inner();

    let cv_data = UpdateCVData {
        language: req.language.clone(),
        bio: req.bio.clone(),
        role: req.role.clone(),
        display_name: req.display_name.clone(),
        photo_url: req.photo_url.clone(),
        core_skills: req.core_skills.iter().cloned().map(Into::into).collect(),
        educations: req.educations.iter().cloned().map(Into::into).collect(),
        experiences: req.experiences.iter().cloned().map(Into::into).collect(),
        highlighted_projects: req
            .highlighted_projects
            .iter()
            .cloned()
            .map(Into::into)
            .collect(),
        contact_info: req.contact_info.iter().cloned().map(Into::into).collect(),
    };

    match data
        .update_cv_use_case
        .execute(user.user_id, cv_id, cv_data)
        .await
    {
        Ok(updated) => ApiResponse::success(CvResponse::from(updated)),
        Err(UpdateCVError::TooLong(e)) => {
            ApiResponse::bad_request(ErrorCode::FieldTooLong, &e.to_string())
        }
        Err(UpdateCVError::CVNotFound) => {
            ApiResponse::not_found(ErrorCode::CvNotFound, "CV not found")
        }
        Err(UpdateCVError::RepositoryError(e)) => {
            error!("Repository error updating CV: {}", e);
            ApiResponse::internal_error()
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::cv::domain::validation::FieldTooLong;
    use crate::{
        auth::application::ports::outgoing::token_provider::TokenProvider,
        cv::{
            application::use_cases::update_cv::IUpdateCVUseCase,
            // The handler itself no longer touches domain entities; only these
            // tests do, to build the CVInfo the mocked use case returns.
            domain::entities::{
                ContactDetail, ContactType, CoreSkill, Education, Experience, HighlightedProject,
            },
            domain::CVInfo,
        },
        tests::support::{
            app_state_builder::TestAppStateBuilder,
            auth_helper::test_helpers::create_test_jwt_service,
        },
    };

    use super::*;
    // Only the tests build wire-side contact values.
    use crate::cv::adapter::incoming::web::dto::ContactTypeDto;
    use actix_web::{test, web, App};
    use async_trait::async_trait;
    use std::sync::Arc;
    use tokio::sync::Mutex;
    use uuid::Uuid;

    /* --------------------------------------------------
     * Helpers
     * -------------------------------------------------- */

    fn base_update_request() -> UpdateCVRequest {
        UpdateCVRequest {
            language: None,
            display_name: "Jonathan Verguso".to_string(),
            role: "New role".to_string(),
            bio: "Updated bio".to_string(),
            photo_url: "https://example.com/updated.jpg".to_string(),
            core_skills: vec![],
            educations: vec![],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        }
    }

    impl CVInfo {
        fn from_update(cv_id: Uuid, user_id: Uuid, data: UpdateCVData) -> Self {
            Self {
                updated_at: chrono::Utc::now(),
                language: data.language.clone().unwrap_or_else(|| "en".to_string()),
                id: cv_id,
                user_id,
                display_name: data.display_name,
                role: data.role,
                bio: data.bio,
                photo_url: data.photo_url,
                core_skills: data.core_skills,
                educations: data.educations,
                experiences: data.experiences,
                highlighted_projects: data.highlighted_projects,
                contact_info: data.contact_info,
            }
        }
    }

    /* --------------------------------------------------
     * Mock Update CV Use Case
     * -------------------------------------------------- */

    #[derive(Clone)]
    struct MockUpdateCVUseCase {
        should_fail: Arc<Mutex<Option<UpdateCVError>>>,
        updated_cv: Arc<Mutex<Option<CVInfo>>>,
    }

    impl MockUpdateCVUseCase {
        fn new() -> Self {
            Self {
                should_fail: Arc::new(Mutex::new(None)),
                updated_cv: Arc::new(Mutex::new(None)),
            }
        }

        async fn set_error(&self, error: UpdateCVError) {
            *self.should_fail.lock().await = Some(error);
        }

        async fn set_success(&self, cv: CVInfo) {
            *self.updated_cv.lock().await = Some(cv);
            *self.should_fail.lock().await = None;
        }
    }

    #[async_trait]
    impl IUpdateCVUseCase for MockUpdateCVUseCase {
        async fn execute(
            &self,
            user_id: Uuid,
            cv_id: Uuid,
            cv_data: UpdateCVData,
        ) -> Result<CVInfo, UpdateCVError> {
            if let Some(err) = self.should_fail.lock().await.clone() {
                return Err(err);
            }

            if let Some(cv) = self.updated_cv.lock().await.clone() {
                return Ok(cv);
            }

            Ok(CVInfo::from_update(cv_id, user_id, cv_data))
        }
    }

    /* --------------------------------------------------
     * Tests
     * -------------------------------------------------- */

    #[actix_web::test]
    async fn test_update_cv_handler_success() {
        let user_id = Uuid::new_v4();
        let cv_id = Uuid::new_v4();

        let updated_cv = CVInfo {
            updated_at: chrono::Utc::now(),
            language: "en".to_string(),
            id: cv_id,
            user_id,
            display_name: "Berto Fang".to_string(),
            bio: "Software Engineer with 5 years of experience".to_string(),
            role: "Software Engineer".to_string(),
            photo_url: "https://example.com/photo.jpg".to_string(),
            core_skills: vec![],
            educations: vec![Education {
                degree: "Bachelor of Computer Science".to_string(),
                institution: "MIT".to_string(),
                graduation_year: 2018,
            }],
            experiences: vec![],
            highlighted_projects: vec![],
            contact_info: vec![],
        };

        let update_uc = Arc::new(MockUpdateCVUseCase::new());
        update_uc.set_success(updated_cv.clone()).await;

        let app_state = TestAppStateBuilder::default()
            .with_update_cv(update_uc.clone())
            .build();

        let jwt_service = create_test_jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service.clone());
        let token = jwt_service.generate_access_token(user_id, true).unwrap();

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(update_cv_handler),
        )
        .await;

        let req = test::TestRequest::put()
            .uri(&format!("/api/cvs/{}", cv_id))
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .set_json(UpdateCVRequest {
                language: None,
                display_name: "Berto Fang".to_string(),
                bio: "Software Engineer with 5 years of experience".to_string(),
                role: "Software Engineer".to_string(),
                photo_url: "https://example.com/photo.jpg".to_string(),
                educations: vec![EducationDto {
                    degree: "Bachelor of Computer Science".to_string(),
                    institution: "MIT".to_string(),
                    graduation_year: 2018,
                }],
                ..base_update_request()
            })
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), 200);

        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["success"], true);
        assert_eq!(body["data"]["bio"], updated_cv.bio);
        assert_eq!(body["data"]["role"], updated_cv.role);
        assert_eq!(body["data"]["photo_url"], updated_cv.photo_url);
        assert!(body.get("error").is_none());
    }

    #[actix_web::test]
    async fn test_update_cv_handler_with_full_data() {
        let user_id = Uuid::new_v4();
        let cv_id = Uuid::new_v4();

        let updated_cv = CVInfo {
            updated_at: chrono::Utc::now(),
            language: "en".to_string(),
            id: cv_id,
            user_id,
            display_name: "Mapping Test".to_string(),
            role: "QA Engineer".to_string(),
            bio: "Testing specialist".to_string(),
            photo_url: "https://example.com/qa.jpg".to_string(),
            core_skills: vec![CoreSkill {
                title: "Testing".to_string(),
                description: "Quality assurance".to_string(),
            }],
            educations: vec![Education {
                degree: "B.A.".to_string(),
                institution: "Test University".to_string(),
                graduation_year: 2019,
            }],
            experiences: vec![Experience {
                company: "TestCo".to_string(),
                position: "QA Lead".to_string(),
                location: "Boston, MA".to_string(),
                start_date: "2019-06-01".to_string(),
                end_date: Some("2022-05-31".to_string()),
                description: "Led QA team".to_string(),
                tasks: vec!["Test planning".to_string(), "Automation".to_string()],
                achievements: vec!["Zero critical bugs in production".to_string()],
            }],
            highlighted_projects: vec![HighlightedProject {
                id: "test-proj".to_string(),
                title: "Test Automation Framework".to_string(),
                slug: "test-automation".to_string(),
                short_description: "Automated testing solution".to_string(),
            }],
            contact_info: vec![ContactDetail {
                contact_type: ContactType::WebPage,
                title: "Portfolio".to_string(),
                content: "https://qa-portfolio.com".to_string(),
            }],
        };

        let update_uc = Arc::new(MockUpdateCVUseCase::new());
        update_uc.set_success(updated_cv.clone()).await;

        let app_state = TestAppStateBuilder::default()
            .with_update_cv(update_uc.clone())
            .build();

        let jwt_service = create_test_jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service.clone());
        let token = jwt_service.generate_access_token(user_id, true).unwrap();

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(update_cv_handler),
        )
        .await;

        let req = test::TestRequest::put()
            .uri(&format!("/api/cvs/{}", cv_id))
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .set_json(UpdateCVRequest {
                language: None,
                display_name: "Mapping Test".to_string(),
                role: "QA Engineer".to_string(),
                bio: "Testing specialist".to_string(),
                photo_url: "https://example.com/qa.jpg".to_string(),
                core_skills: vec![CoreSkillDto {
                    title: "Testing".to_string(),
                    description: "Quality assurance".to_string(),
                }],
                educations: vec![EducationDto {
                    degree: "B.A.".to_string(),
                    institution: "Test University".to_string(),
                    graduation_year: 2019,
                }],
                experiences: vec![ExperienceDto {
                    company: "TestCo".to_string(),
                    position: "QA Lead".to_string(),
                    location: "Boston, MA".to_string(),
                    start_date: "2019-06-01".to_string(),
                    end_date: Some("2022-05-31".to_string()),
                    description: "Led QA team".to_string(),
                    tasks: vec!["Test planning".to_string(), "Automation".to_string()],
                    achievements: vec!["Zero critical bugs in production".to_string()],
                }],
                highlighted_projects: vec![HighlightedProjectDto {
                    id: "test-proj".to_string(),
                    title: "Test Automation Framework".to_string(),
                    slug: "test-automation".to_string(),
                    short_description: "Automated testing solution".to_string(),
                }],
                contact_info: vec![ContactDetailDto {
                    contact_type: ContactTypeDto::WebPage,
                    title: "Portfolio".to_string(),
                    content: "https://qa-portfolio.com".to_string(),
                }],
            })
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), 200);

        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["success"], true);
        assert_eq!(body["data"]["core_skills"].as_array().unwrap().len(), 1);
        assert_eq!(body["data"]["educations"].as_array().unwrap().len(), 1);
        assert_eq!(body["data"]["experiences"].as_array().unwrap().len(), 1);
        assert_eq!(
            body["data"]["highlighted_projects"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(body["data"]["contact_info"].as_array().unwrap().len(), 1);
        assert!(body.get("error").is_none());
    }

    #[actix_web::test]
    async fn test_update_cv_handler_not_found() {
        let user_id = Uuid::new_v4();
        let cv_id = Uuid::new_v4();

        let update_uc = Arc::new(MockUpdateCVUseCase::new());
        update_uc.set_error(UpdateCVError::CVNotFound).await;

        let app_state = TestAppStateBuilder::default()
            .with_update_cv(update_uc.clone())
            .build();

        let jwt_service = create_test_jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service.clone());
        let token = jwt_service.generate_access_token(user_id, true).unwrap();

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(update_cv_handler),
        )
        .await;

        let req = test::TestRequest::put()
            .uri(&format!("/api/cvs/{}", cv_id))
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .set_json(base_update_request())
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), 404);

        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["success"], false);
        assert_eq!(body["error"]["code"], "CV_NOT_FOUND");
        assert_eq!(body["error"]["message"], "CV not found");
        assert!(body.get("data").is_none());
    }

    #[actix_web::test]
    async fn test_update_cv_handler_repository_error() {
        let user_id = Uuid::new_v4();
        let cv_id = Uuid::new_v4();

        let update_uc = Arc::new(MockUpdateCVUseCase::new());
        update_uc
            .set_error(UpdateCVError::RepositoryError(
                "DB update failed".to_string(),
            ))
            .await;

        let app_state = TestAppStateBuilder::default()
            .with_update_cv(update_uc.clone())
            .build();

        let jwt_service = create_test_jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service.clone());
        let token = jwt_service.generate_access_token(user_id, true).unwrap();

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(update_cv_handler),
        )
        .await;

        let req = test::TestRequest::put()
            .uri(&format!("/api/cvs/{}", cv_id))
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .set_json(base_update_request())
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), 500);

        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["success"], false);
        assert_eq!(body["error"]["code"], "INTERNAL_ERROR");
        assert_eq!(body["error"]["message"], "An unexpected error occurred");
        assert!(body.get("data").is_none());
    }

    #[actix_web::test]
    async fn test_update_cv_handler_missing_authorization() {
        let cv_id = Uuid::new_v4();

        let update_uc = Arc::new(MockUpdateCVUseCase::new());

        let app_state = TestAppStateBuilder::default()
            .with_update_cv(update_uc.clone())
            .build();

        let jwt_service = create_test_jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service.clone());

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(update_cv_handler),
        )
        .await;

        let req = test::TestRequest::put()
            .uri(&format!("/api/cvs/{}", cv_id))
            .set_json(base_update_request())
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), 401);
    }

    #[actix_web::test]
    async fn test_update_cv_handler_invalid_token() {
        let cv_id = Uuid::new_v4();

        let update_uc = Arc::new(MockUpdateCVUseCase::new());

        let app_state = TestAppStateBuilder::default()
            .with_update_cv(update_uc.clone())
            .build();

        let jwt_service = create_test_jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service.clone());

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(update_cv_handler),
        )
        .await;

        let req = test::TestRequest::put()
            .uri(&format!("/api/cvs/{}", cv_id))
            .insert_header(("Authorization", "Bearer invalid_token_here"))
            .set_json(base_update_request())
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), 401);
    }

    #[actix_web::test]
    async fn test_update_cv_handler_unverified_user() {
        let user_id = Uuid::new_v4();
        let cv_id = Uuid::new_v4();

        let update_uc = Arc::new(MockUpdateCVUseCase::new());

        let app_state = TestAppStateBuilder::default()
            .with_update_cv(update_uc.clone())
            .build();

        let jwt_service = create_test_jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service.clone());
        let token = jwt_service.generate_access_token(user_id, false).unwrap();

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(update_cv_handler),
        )
        .await;

        let req = test::TestRequest::put()
            .uri(&format!("/api/cvs/{}", cv_id))
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .set_json(base_update_request())
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), 403);
    }

    /// The bug this guards: an over-long field used to reach Postgres, whose
    /// `value too long for type character varying(100)` came back as a 500
    /// with the generic "An unexpected error occurred" and no field name. A
    /// client could not tell a bad field from a broken server.
    #[actix_web::test]
    async fn test_update_cv_handler_field_too_long_is_a_400() {
        let user_id = Uuid::new_v4();
        let cv_id = Uuid::new_v4();

        let update_uc = Arc::new(MockUpdateCVUseCase::new());
        update_uc
            .set_error(UpdateCVError::TooLong(FieldTooLong {
                field: "role",
                max: 100,
                actual: 150,
            }))
            .await;

        let app_state = TestAppStateBuilder::default()
            .with_update_cv(update_uc.clone())
            .build();

        let jwt_service = create_test_jwt_service();
        let token_provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt_service.clone());
        let token = jwt_service.generate_access_token(user_id, true).unwrap();

        let app = test::init_service(
            App::new()
                .app_data(app_state)
                .app_data(web::Data::new(token_provider))
                .service(update_cv_handler),
        )
        .await;

        let req = test::TestRequest::put()
            .uri(&format!("/api/cvs/{}", cv_id))
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .set_json(base_update_request())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 400);

        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["success"], false);
        assert_eq!(body["error"]["code"], "FIELD_TOO_LONG");
        // The message has to name the field, or the client is back to guessing.
        assert_eq!(
            body["error"]["message"],
            "role must be at most 100 characters, got 150"
        );
    }
}
