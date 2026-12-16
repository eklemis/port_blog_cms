//! How a too-long CV field is reported to a client.

use crate::cv::domain::text_limits::CVTextTooLong;
use crate::shared::api::{ApiResponse, ErrorCode};
use actix_web::HttpResponse;

/// 400 with a code that names the field, so a form can mark the right input.
pub(crate) fn text_too_long_response(err: CVTextTooLong) -> HttpResponse {
    let code = match err {
        CVTextTooLong::Role => ErrorCode::InvalidRole,
        CVTextTooLong::DisplayName => ErrorCode::InvalidDisplayName,
        CVTextTooLong::PhotoUrl => ErrorCode::InvalidPhotoUrl,
    };
    ApiResponse::bad_request(code, &err.to_string())
}

#[cfg(test)]
mod tests {
    use crate::auth::application::ports::outgoing::token_provider::TokenProvider;
    use crate::cv::adapter::incoming::web::routes::{
        create_cv_handler, patch_cv_handler, update_cv_handler, CreateCVRequest, PatchCVRequest,
        UpdateCVRequest,
    };
    use crate::cv::adapter::outgoing::cv_repo_postgres::CVRepoPostgres;
    use crate::cv::adapter::outgoing::sea_orm_entity::Model;
    use crate::cv::application::ports::outgoing::CreateCVData;
    use crate::cv::application::use_cases::create_cv::CreateCVUseCase;
    use crate::cv::application::use_cases::patch_cv::PatchCVUseCase;
    use crate::cv::application::use_cases::update_cv::UpdateCVUseCase;
    use crate::cv::domain::text_limits::{
        MAX_DISPLAY_NAME_CHARS, MAX_PHOTO_URL_CHARS, MAX_ROLE_CHARS,
    };
    use crate::tests::support::app_state_builder::TestAppStateBuilder;
    use crate::tests::support::auth_helper::test_helpers::create_test_jwt_service;
    use actix_web::http::{Method, StatusCode};
    use actix_web::{test, web, App};
    use sea_orm::{DatabaseBackend, MockDatabase};
    use serde_json::{json, Value};
    use std::sync::Arc;
    use utoipa::PartialSchema;
    use uuid::Uuid;

    fn stored_cv(user_id: Uuid) -> Model {
        Model::from_create_data(
            user_id,
            &CreateCVData {
                language: None,
                role: String::new(),
                bio: String::new(),
                display_name: String::new(),
                photo_url: String::new(),
                core_skills: vec![],
                educations: vec![],
                experiences: vec![],
                highlighted_projects: vec![],
                contact_info: vec![],
            },
        )
    }

    fn empty_body() -> Value {
        json!({
            "role": "", "bio": "", "display_name": "", "photo_url": "",
            "core_skills": [], "educations": [], "experiences": [],
            "highlighted_projects": [], "contact_info": []
        })
    }

    /// Sends one request through the real use cases and repository. The
    /// database answers only the ownership lookup, so a value that gets as far
    /// as the write comes back as the 500 this check exists to prevent.
    async fn send(method: Method, body: Value, owned: bool) -> (StatusCode, Value) {
        let user_id = Uuid::new_v4();
        let row = stored_cv(if owned { user_id } else { Uuid::new_v4() });
        let uri = if method == Method::POST {
            "/api/cvs".to_string()
        } else {
            format!("/api/cvs/{}", row.id)
        };

        let mut db = MockDatabase::new(DatabaseBackend::Postgres);
        if method != Method::POST {
            db = db.append_query_results(vec![vec![row]]);
        }
        let repo = CVRepoPostgres::new(Arc::new(db.into_connection()));

        let state = TestAppStateBuilder::default()
            .with_create_cv(CreateCVUseCase::new(repo.clone()))
            .with_patch_cv(PatchCVUseCase::new(repo.clone()))
            .with_update_cv(Arc::new(UpdateCVUseCase::new(repo)))
            .build();
        let jwt = create_test_jwt_service();
        let token = jwt.generate_access_token(user_id, true).unwrap();
        let provider: Arc<dyn TokenProvider + Send + Sync> = Arc::new(jwt);

        let app = test::init_service(
            App::new()
                .app_data(state)
                .app_data(web::Data::new(provider))
                .service(create_cv_handler)
                .service(patch_cv_handler)
                .service(update_cv_handler),
        )
        .await;
        let req = test::TestRequest::default()
            .method(method)
            .uri(&uri)
            .insert_header(("Authorization", format!("Bearer {token}")))
            .set_json(body)
            .to_request();
        let resp = test::call_service(&app, req).await;
        (resp.status(), test::read_body_json(resp).await)
    }

    #[actix_web::test]
    async fn every_write_names_the_field_that_is_too_long() {
        for (field, max, code) in [
            ("role", 100, "INVALID_ROLE"),
            ("display_name", 100, "INVALID_DISPLAY_NAME"),
            ("photo_url", 500, "INVALID_PHOTO_URL"),
        ] {
            for method in [Method::POST, Method::PUT, Method::PATCH] {
                let mut body = if method == Method::PATCH {
                    json!({})
                } else {
                    empty_body()
                };
                body[field] = json!("x".repeat(max + 1));

                let (status, body) = send(method.clone(), body, true).await;

                assert_eq!(status, StatusCode::BAD_REQUEST, "{method} {field}");
                assert_eq!(body["error"]["code"], code, "{method} {field}");
            }
        }
    }

    /// Answering 400 here would confirm that somebody else's CV exists.
    #[actix_web::test]
    async fn an_overlong_write_to_anothers_cv_is_still_not_found() {
        for method in [Method::PUT, Method::PATCH] {
            let mut body = empty_body();
            if method == Method::PATCH {
                body = json!({});
            }
            body["role"] = json!("x".repeat(101));

            let (status, body) = send(method.clone(), body, false).await;

            assert_eq!(status, StatusCode::NOT_FOUND, "{method}");
            assert_eq!(body["error"]["code"], "CV_NOT_FOUND", "{method}");
        }
    }

    /// The spec's limits are literals, so nothing but this ties them to the
    /// ones the server enforces.
    #[actix_web::test]
    async fn the_spec_declares_the_limits_the_server_enforces() {
        for (name, schema) in [
            ("create", CreateCVRequest::schema()),
            ("update", UpdateCVRequest::schema()),
            ("patch", PatchCVRequest::schema()),
        ] {
            let schema = serde_json::to_value(schema).unwrap();
            for (field, max) in [
                ("role", MAX_ROLE_CHARS),
                ("display_name", MAX_DISPLAY_NAME_CHARS),
                ("photo_url", MAX_PHOTO_URL_CHARS),
            ] {
                assert_eq!(
                    schema["properties"][field]["maxLength"], max,
                    "{name}.{field}"
                );
            }
        }
    }
}
